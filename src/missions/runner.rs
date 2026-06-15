use super::loader::{Mission, Validator};
use crate::engine::{Editor, EngineEvent};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    Briefing,
    Infiltration,
    Exfil,
    Debrief,
}

#[derive(Debug, PartialEq)]
pub enum RunnerResult {
    Stay,
    ToBoard,
    NextMission,
}

#[derive(Debug)]
pub struct Runner {
    pub mission: Mission,
    pub phase: Phase,
    pub editor: Editor,
    pub elapsed_secs: f64,
    pub hints_used: u32,
    pub hints_revealed: u32,
    pub succeeded: bool,
    pub xp_earned: u32,
    pub xp_base: u32,
    pub exfil_progress: f64,
    pub show_hint: bool,
}

impl Runner {
    pub fn new(mission: Mission) -> Self {
        let starting = mission.editor.starting_buffer.trim_matches('\n').to_string();
        let editor = Editor::new(&starting);
        let xp_base = mission.mission.xp_reward;
        Self {
            mission,
            phase: Phase::Briefing,
            editor,
            elapsed_secs: 0.0,
            hints_used: 0,
            hints_revealed: 0,
            succeeded: false,
            xp_earned: 0,
            xp_base,
            exfil_progress: 0.0,
            show_hint: false,
        }
    }

    /// Advance time. Returns true if a phase transition occurred.
    pub fn tick(&mut self, delta_secs: f64) -> bool {
        match self.phase {
            Phase::Infiltration => {
                self.elapsed_secs += delta_secs;
                false
            }
            Phase::Exfil => {
                self.exfil_progress += delta_secs / 2.0; // 2-second cinematic
                if self.exfil_progress >= 1.0 {
                    self.exfil_progress = 1.0;
                    self.phase = Phase::Debrief;
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    /// Handle a key event during the active mission. Returns what the caller should do.
    pub fn handle_key(&mut self, key: KeyEvent) -> RunnerResult {
        match self.phase {
            Phase::Briefing => self.handle_briefing_key(key),
            Phase::Infiltration => self.handle_infiltration_key(key),
            Phase::Exfil => RunnerResult::Stay, // exfil advances automatically via tick
            Phase::Debrief => self.handle_debrief_key(key),
        }
    }

    fn handle_briefing_key(&mut self, key: KeyEvent) -> RunnerResult {
        match key.code {
            KeyCode::Enter => {
                self.phase = Phase::Infiltration;
                RunnerResult::Stay
            }
            KeyCode::Char('q') | KeyCode::Esc => RunnerResult::ToBoard,
            _ => RunnerResult::Stay,
        }
    }

    fn handle_infiltration_key(&mut self, key: KeyEvent) -> RunnerResult {
        use crate::engine::modes::Mode;

        // ? key in Normal mode toggles the hint panel
        if key.code == KeyCode::Char('?') && self.editor.mode() == &Mode::Normal {
            self.show_hint = !self.show_hint;
            if self.show_hint && (self.hints_revealed as usize) < self.mission.hints.len() {
                self.hints_used += 1;
                self.hints_revealed += 1;
            }
            return RunnerResult::Stay;
        }

        let ev = self.editor.handle_key(key);
        match ev {
            EngineEvent::WriteQuit => {
                let content = self.editor.buffer_content();
                let won = self.check_win(&content);
                self.succeeded = won;
                self.compute_xp();
                self.phase = Phase::Exfil;
                RunnerResult::Stay
            }
            EngineEvent::Quit => {
                self.succeeded = false;
                RunnerResult::ToBoard
            }
            EngineEvent::None => RunnerResult::Stay,
        }
    }

    fn handle_debrief_key(&mut self, key: KeyEvent) -> RunnerResult {
        match key.code {
            KeyCode::Enter => RunnerResult::NextMission,
            KeyCode::Char('q') | KeyCode::Esc => RunnerResult::ToBoard,
            _ => RunnerResult::Stay,
        }
    }

    fn check_win(&self, content: &str) -> bool {
        match self.mission.validator() {
            Validator::Exact { expected } => {
                content.trim_end_matches('\n') == expected.trim_end_matches('\n')
            }
            Validator::Pattern { patterns } => {
                use regex::Regex;
                patterns.iter().all(|p| {
                    Regex::new(p)
                        .map(|re| re.is_match(content))
                        .unwrap_or(false)
                })
            }
        }
    }

    pub(crate) fn compute_xp(&mut self) {
        if !self.succeeded {
            self.xp_earned = 0;
            return;
        }
        let mut xp = self.xp_base as f64;
        if self.elapsed_secs < self.mission.mission.time_par as f64 {
            xp *= 1.2; // +20% speed bonus
        }
        if self.hints_used == 0 {
            xp *= 1.1; // +10% ghost bonus
        }
        let penalty = self.hints_used as f64 * 50.0;
        xp = (xp - penalty).max(0.0);
        self.xp_earned = xp as u32;
    }

    pub fn elapsed_display(&self) -> String {
        let secs = self.elapsed_secs as u64;
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    pub fn current_hint(&self) -> Option<&str> {
        if self.hints_revealed == 0 || !self.show_hint {
            return None;
        }
        self.mission
            .hints
            .get(self.hints_revealed as usize - 1)
            .map(|h| h.text.as_str())
    }

    pub fn next_hint_cost(&self) -> Option<u32> {
        self.mission
            .hints
            .get(self.hints_revealed as usize)
            .map(|h| h.xp_cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::missions::loader::{
        AchievementDef, EditorSection, Mission, MissionHint, MissionMeta, Objective, StorySection,
    };
    use crossterm::event::KeyModifiers;

    fn make_mission(starting: &str, expected: &str) -> Mission {
        Mission {
            mission: MissionMeta {
                id: "test".to_string(),
                title: "Test".to_string(),
                pack: "test".to_string(),
                tier: "script_kiddie".to_string(),
                xp_reward: 100,
                time_par: 60,
            },
            story: StorySection {
                contact: "TEST".to_string(),
                briefing: "do something".to_string(),
                success_msg: "win".to_string(),
                fail_msg: "lose".to_string(),
            },
            editor: EditorSection {
                filename: "test.txt".to_string(),
                starting_buffer: starting.to_string(),
            },
            objective: Objective {
                description: "do it".to_string(),
                validator: "exact".to_string(),
                expected_buffer: expected.to_string(),
                expected_patterns: vec![],
            },
            hints: vec![
                MissionHint { text: "hint 1".to_string(), xp_cost: 0 },
                MissionHint { text: "hint 2".to_string(), xp_cost: 50 },
            ],
            achievements: vec![],
        }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn runner_starts_in_briefing() {
        let r = Runner::new(make_mission("hello", "world"));
        assert_eq!(r.phase, Phase::Briefing);
    }

    #[test]
    fn enter_in_briefing_advances_to_infiltration() {
        let mut r = Runner::new(make_mission("hello", "world"));
        let result = r.handle_key(key(KeyCode::Enter));
        assert_eq!(result, RunnerResult::Stay);
        assert_eq!(r.phase, Phase::Infiltration);
    }

    #[test]
    fn q_in_briefing_returns_to_board() {
        let mut r = Runner::new(make_mission("hello", "world"));
        let result = r.handle_key(key(KeyCode::Char('q')));
        assert_eq!(result, RunnerResult::ToBoard);
    }

    #[test]
    fn tick_advances_elapsed_in_infiltration() {
        let mut r = Runner::new(make_mission("hello", "world"));
        r.phase = Phase::Infiltration;
        r.tick(1.5);
        assert!((r.elapsed_secs - 1.5).abs() < 0.001);
    }

    #[test]
    fn exfil_tick_advances_progress_and_transitions_to_debrief() {
        let mut r = Runner::new(make_mission("hello", "world"));
        r.phase = Phase::Exfil;
        r.tick(1.0);
        assert!((r.exfil_progress - 0.5).abs() < 0.01);
        assert_eq!(r.phase, Phase::Exfil);
        let transitioned = r.tick(1.0);
        assert!(transitioned);
        assert_eq!(r.phase, Phase::Debrief);
    }

    #[test]
    fn compute_xp_with_hint_penalty_and_over_par() {
        let mut r = Runner::new(make_mission("hello", "world"));
        r.succeeded = true;
        r.elapsed_secs = 120.0; // over par=60
        r.hints_used = 1;
        r.compute_xp();
        // base=100, no speed, no ghost, -50 hint = 50
        assert_eq!(r.xp_earned, 50);
    }

    #[test]
    fn compute_xp_speed_and_ghost_bonuses() {
        let mut r = Runner::new(make_mission("hello", "world"));
        r.succeeded = true;
        r.elapsed_secs = 30.0; // under par=60
        r.hints_used = 0;
        r.compute_xp();
        // 100 * 1.2 * 1.1 = 132
        assert_eq!(r.xp_earned, 132);
    }

    #[test]
    fn hint_toggle_increments_hints_used() {
        let mut r = Runner::new(make_mission("hello", "world"));
        r.phase = Phase::Infiltration;
        assert_eq!(r.hints_used, 0);
        r.handle_key(key(KeyCode::Char('?')));
        assert_eq!(r.hints_used, 1);
        assert!(r.show_hint);
        assert_eq!(r.current_hint(), Some("hint 1"));
    }

    #[test]
    fn wq_with_correct_buffer_succeeds() {
        let mut r = Runner::new(make_mission("hello", "hello"));
        r.phase = Phase::Infiltration;
        // :wq — type ':' then 'w' 'q' Enter
        r.handle_key(key(KeyCode::Char(':')));
        r.handle_key(key(KeyCode::Char('w')));
        r.handle_key(key(KeyCode::Char('q')));
        r.handle_key(key(KeyCode::Enter));
        assert_eq!(r.phase, Phase::Exfil);
        assert!(r.succeeded);
    }

    #[test]
    fn wq_with_wrong_buffer_fails() {
        let mut r = Runner::new(make_mission("hello", "world"));
        r.phase = Phase::Infiltration;
        r.handle_key(key(KeyCode::Char(':')));
        r.handle_key(key(KeyCode::Char('w')));
        r.handle_key(key(KeyCode::Char('q')));
        r.handle_key(key(KeyCode::Enter));
        assert_eq!(r.phase, Phase::Exfil);
        assert!(!r.succeeded);
    }
}
