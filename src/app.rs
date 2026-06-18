use crossterm::event::{KeyCode, KeyEvent};
use crate::missions::loader::Mission;
use crate::missions::runner::{Phase, Runner, RunnerResult};
use crate::progression::PlayerState;

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    MainMenu,
    MissionBoard,
    SkillTree,
    Achievements,
    Briefing,
    Infiltration,
    Exfil,
    Debrief,
    Irc,
}

#[derive(Debug)]
pub enum Event {
    Key(KeyEvent),
}

#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub should_quit: bool,
    pub menu_selection: usize,
    pub runner: Option<Runner>,
    pub mission_list: Vec<Mission>,
    pub player: PlayerState,
    pub skill_tree_scroll: usize,
    pub achievements_scroll: usize,
    pub last_earned_achievements: Vec<String>,
    pub irc_channel: usize,
    pub irc_scroll: usize,
}

impl App {
    pub fn new() -> Self {
        let mission_list = crate::missions::loader::load_builtin_missions();
        Self {
            screen: Screen::MainMenu,
            should_quit: false,
            menu_selection: 0,
            runner: None,
            mission_list,
            player: PlayerState::load(),
            skill_tree_scroll: 0,
            achievements_scroll: 0,
            last_earned_achievements: Vec::new(),
            irc_channel: 0,
            irc_scroll: 0,
        }
    }

    pub fn update(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.handle_key(key),
        }
    }

    pub fn tick(&mut self, delta_secs: f64) {
        if let Some(runner) = &mut self.runner {
            let transitioned = runner.tick(delta_secs);
            if transitioned {
                self.sync_screen_to_runner();
            }
        }
    }

    pub fn start_mission(&mut self, mission: Mission) {
        self.runner = Some(Runner::new(mission));
        self.screen = Screen::Briefing;
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match self.screen {
            Screen::MainMenu => self.handle_main_menu_key(key),
            Screen::MissionBoard => self.handle_mission_board_key(key),
            Screen::SkillTree | Screen::Achievements | Screen::Irc => self.handle_stub_screen_key(key),
            Screen::Briefing | Screen::Infiltration | Screen::Exfil | Screen::Debrief => {
                self.handle_mission_key(key)
            }
        }
    }

    fn handle_main_menu_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('1') => self.screen = Screen::MissionBoard,
            KeyCode::Char('2') => {
                self.skill_tree_scroll = 0;
                self.screen = Screen::SkillTree;
            }
            KeyCode::Char('3') => {
                self.achievements_scroll = 0;
                self.screen = Screen::Achievements;
            }
            KeyCode::Char('4') => {
                self.irc_channel = 0;
                self.irc_scroll = 0;
                self.screen = Screen::Irc;
            }
            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
            KeyCode::Up => {
                self.menu_selection = self.menu_selection.saturating_sub(1);
            }
            KeyCode::Down => {
                self.menu_selection = (self.menu_selection + 1).min(4);
            }
            KeyCode::Enter => match self.menu_selection {
                0 => self.screen = Screen::MissionBoard,
                1 => {
                    self.skill_tree_scroll = 0;
                    self.screen = Screen::SkillTree;
                }
                2 => {
                    self.achievements_scroll = 0;
                    self.screen = Screen::Achievements;
                }
                3 => {
                    self.irc_channel = 0;
                    self.irc_scroll = 0;
                    self.screen = Screen::Irc;
                }
                _ => self.should_quit = true,
            },
            _ => {}
        }
    }

    fn handle_mission_board_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.screen = Screen::MainMenu;
                self.menu_selection = 0;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.menu_selection = (self.menu_selection + 1)
                    .min(self.mission_list.len().saturating_sub(1));
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.menu_selection = self.menu_selection.saturating_sub(1);
            }
            KeyCode::Enter => {
                if let Some(mission) = self.mission_list.get(self.menu_selection).cloned() {
                    self.start_mission(mission);
                }
            }
            _ => {}
        }
    }

    fn handle_stub_screen_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.screen = Screen::MainMenu;
                self.menu_selection = 0;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                match self.screen {
                    Screen::SkillTree => self.skill_tree_scroll += 1,
                    Screen::Achievements => self.achievements_scroll += 1,
                    Screen::Irc => self.irc_scroll += 1,
                    _ => {}
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                match self.screen {
                    Screen::SkillTree => {
                        self.skill_tree_scroll = self.skill_tree_scroll.saturating_sub(1);
                    }
                    Screen::Achievements => {
                        self.achievements_scroll = self.achievements_scroll.saturating_sub(1);
                    }
                    Screen::Irc => {
                        self.irc_scroll = self.irc_scroll.saturating_sub(1);
                    }
                    _ => {}
                }
            }
            KeyCode::Tab => {
                if self.screen == Screen::Irc {
                    self.irc_channel = (self.irc_channel + 1)
                        % crate::ui::screens::irc_data::IRC_CHANNELS.len();
                    self.irc_scroll = 0;
                }
            }
            _ => {}
        }
    }

    fn award_xp_if_succeeded(&mut self) {
        let Some(runner) = &mut self.runner else { return; };
        if !runner.succeeded { return; }

        let xp = runner.xp_earned;
        let mission_id = runner.mission.mission.id.clone();
        let pack = runner.mission.mission.pack.clone();
        let hints_used = runner.hints_used;
        let hints_revealed = runner.hints_revealed;
        let elapsed_secs = runner.elapsed_secs;
        let time_par = runner.mission.mission.time_par as f64;
        let skills: Vec<String> = runner.editor.skills_used.drain(..).collect();
        let used_undo = skills.contains(&"undo".to_string());
        let used_macros = skills.contains(&"macros".to_string());
        let under_par = elapsed_secs < time_par;

        self.player.add_xp(xp);
        self.player.mark_mission_complete(&mission_id);
        for skill in skills {
            self.player.unlock_skill(&skill);
        }
        let mut newly_earned: Vec<String> = Vec::new();

        if hints_used == 0 {
            if self.player.earn_achievement("ghost") {
                newly_earned.push("ghost".to_string());
            }
        }
        if hints_revealed == 0 {
            if self.player.earn_achievement("blind_run") {
                newly_earned.push("blind_run".to_string());
            }
        }
        if !used_undo {
            if self.player.earn_achievement("no_retreat") {
                newly_earned.push("no_retreat".to_string());
            }
        }
        if used_macros {
            if self.player.record_macro_mission() {
                newly_earned.push("macro_lord".to_string());
            }
        }
        if under_par {
            if self.player.record_speed_run() {
                newly_earned.push("speed_daemon".to_string());
            }
        }
        if self.player.update_elite_streak(hints_used == 0 && under_par) {
            newly_earned.push("elite_streak".to_string());
        }

        let pack_complete = self.mission_list
            .iter()
            .filter(|m| m.mission.pack == pack)
            .all(|m| self.player.completed_missions.iter().any(|c| c == &m.mission.id));
        if pack_complete {
            if self.player.earn_achievement("deep_cover") {
                newly_earned.push("deep_cover".to_string());
            }
        }

        self.last_earned_achievements = newly_earned;
        let _ = self.player.save();
    }

    fn handle_mission_key(&mut self, key: KeyEvent) {
        if let Some(runner) = &mut self.runner {
            let result = runner.handle_key(key);
            match result {
                RunnerResult::Stay => {}
                RunnerResult::ToBoard => {
                    self.award_xp_if_succeeded();
                    self.last_earned_achievements.clear();
                    self.runner = None;
                    self.screen = Screen::MissionBoard;
                    self.menu_selection = 0;
                    return;
                }
                RunnerResult::NextMission => {
                    self.award_xp_if_succeeded();
                    self.last_earned_achievements.clear();
                    let next_mission = if let Some(runner) = &self.runner {
                        let current_id = &runner.mission.mission.id;
                        self.mission_list
                            .iter()
                            .position(|m| &m.mission.id == current_id)
                            .and_then(|pos| self.mission_list.get(pos + 1).cloned())
                    } else {
                        None
                    };
                    self.runner = None;
                    if let Some(mission) = next_mission {
                        self.start_mission(mission);
                    } else {
                        self.screen = Screen::MissionBoard;
                        self.menu_selection = 0;
                    }
                    return;
                }
            }
        }
        // Sync screen with runner phase
        self.sync_screen_to_runner();
    }

    fn sync_screen_to_runner(&mut self) {
        if let Some(runner) = &self.runner {
            self.screen = match runner.phase {
                Phase::Briefing => Screen::Briefing,
                Phase::Infiltration => Screen::Infiltration,
                Phase::Exfil => Screen::Exfil,
                Phase::Debrief => Screen::Debrief,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn starts_on_main_menu() {
        let app = App::new();
        assert_eq!(app.screen, Screen::MainMenu);
        assert!(!app.should_quit);
    }

    #[test]
    fn pressing_1_navigates_to_mission_board() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1')));
        assert_eq!(app.screen, Screen::MissionBoard);
    }

    #[test]
    fn pressing_2_navigates_to_skill_tree() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('2')));
        assert_eq!(app.screen, Screen::SkillTree);
    }

    #[test]
    fn pressing_3_navigates_to_achievements() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('3')));
        assert_eq!(app.screen, Screen::Achievements);
    }

    #[test]
    fn pressing_q_on_main_menu_quits() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('q')));
        assert!(app.should_quit);
    }

    #[test]
    fn pressing_q_on_stub_screen_returns_to_main_menu() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1'))); // go to mission board
        app.update(key(KeyCode::Char('q'))); // back
        assert_eq!(app.screen, Screen::MainMenu);
        assert!(!app.should_quit);
    }

    #[test]
    fn esc_on_stub_screen_returns_to_main_menu() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('2'))); // go to skill tree
        app.update(key(KeyCode::Esc));
        assert_eq!(app.screen, Screen::MainMenu);
    }

    #[test]
    fn down_arrow_increments_menu_selection() {
        let mut app = App::new();
        app.update(key(KeyCode::Down));
        assert_eq!(app.menu_selection, 1);
        app.update(key(KeyCode::Down));
        assert_eq!(app.menu_selection, 2);
    }

    #[test]
    fn up_arrow_does_not_go_below_zero() {
        let mut app = App::new();
        app.update(key(KeyCode::Up));
        assert_eq!(app.menu_selection, 0);
    }

    #[test]
    fn enter_navigates_to_selected_menu_item() {
        let mut app = App::new();
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Down)); // selection = 2 → Achievements
        app.update(key(KeyCode::Enter));
        assert_eq!(app.screen, Screen::Achievements);
    }

    #[test]
    fn enter_on_disconnect_quits() {
        let mut app = App::new();
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Down)); // selection = 4 → Disconnect
        app.update(key(KeyCode::Enter));
        assert!(app.should_quit);
    }

    #[test]
    fn uppercase_q_on_main_menu_quits() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('Q')));
        assert!(app.should_quit);
    }

    #[test]
    fn mission_board_enter_starts_mission() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1'))); // go to mission board
        app.update(key(KeyCode::Enter));     // start first mission
        assert_eq!(app.screen, Screen::Briefing);
        assert!(app.runner.is_some());
    }

    #[test]
    fn mission_board_q_returns_to_main_menu() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1'))); // go to mission board
        app.update(key(KeyCode::Char('q'))); // back
        assert_eq!(app.screen, Screen::MainMenu);
    }

    #[test]
    fn briefing_q_returns_to_mission_board() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1'))); // go to mission board
        app.update(key(KeyCode::Enter));     // start first mission -> briefing
        app.update(key(KeyCode::Char('q'))); // abort -> mission board
        assert_eq!(app.screen, Screen::MissionBoard);
        assert!(app.runner.is_none());
    }

    #[test]
    fn briefing_enter_advances_to_infiltration() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1'))); // go to mission board
        app.update(key(KeyCode::Enter));     // start first mission -> briefing
        app.update(key(KeyCode::Enter));     // advance to infiltration
        assert_eq!(app.screen, Screen::Infiltration);
    }

    #[test]
    fn skills_transferred_on_mission_complete() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Enter));
        if let Some(runner) = &mut app.runner {
            runner.editor.track_skill("hjkl");
            runner.editor.track_skill("insert");
            runner.succeeded = true;
            runner.xp_earned = 100;
        }
        app.award_xp_if_succeeded();
        assert!(app.player.unlocked_skills.contains(&"hjkl".to_string()));
        assert!(app.player.unlocked_skills.contains(&"insert".to_string()));
    }

    #[test]
    fn next_mission_from_debrief_starts_next_mission() {
        use crate::missions::runner::Phase;
        let mut app = App::new();
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Enter));
        if let Some(runner) = &mut app.runner {
            runner.succeeded = true;
            runner.xp_earned = 100;
            runner.phase = Phase::Debrief;
        }
        app.update(key(KeyCode::Enter)); // debrief Enter -> NextMission
        assert_eq!(app.screen, Screen::Briefing);
        assert!(app.runner.is_some());
        if let Some(runner) = &app.runner {
            assert_ne!(runner.mission.mission.id, "m001_init");
        }
    }

    #[test]
    fn next_mission_from_last_mission_goes_to_board() {
        use crate::missions::runner::Phase;
        let mut app = App::new();
        app.update(key(KeyCode::Char('1')));
        for _ in 0..29 {
            app.update(key(KeyCode::Down));
        }
        app.update(key(KeyCode::Enter)); // start last mission
        if let Some(runner) = &mut app.runner {
            runner.succeeded = true;
            runner.xp_earned = 100;
            runner.phase = Phase::Debrief;
        }
        app.update(key(KeyCode::Enter)); // debrief Enter on last mission
        assert_eq!(app.screen, Screen::MissionBoard);
        assert!(app.runner.is_none());
    }

    #[test]
    fn no_retreat_awarded_when_no_undo_used() {
        let mut app = App::new();
        app.player = PlayerState::new();
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Enter));
        if let Some(runner) = &mut app.runner {
            runner.editor.track_skill("hjkl");
            runner.succeeded = true;
            runner.xp_earned = 100;
        }
        app.award_xp_if_succeeded();
        assert!(app.player.earned_achievements.contains(&"no_retreat".to_string()));
    }

    #[test]
    fn no_retreat_not_awarded_when_undo_used() {
        let mut app = App::new();
        app.player = PlayerState::new();
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Enter));
        if let Some(runner) = &mut app.runner {
            runner.editor.track_skill("undo");
            runner.succeeded = true;
            runner.xp_earned = 100;
        }
        app.award_xp_if_succeeded();
        assert!(!app.player.earned_achievements.contains(&"no_retreat".to_string()));
    }

    #[test]
    fn speed_daemon_awarded_after_five_under_par_missions() {
        let mut app = App::new();
        app.player = PlayerState::new();
        for _ in 0..5 {
            app.screen = Screen::MissionBoard;
            app.menu_selection = 0;
            app.update(key(KeyCode::Enter));
            if let Some(runner) = &mut app.runner {
                runner.succeeded = true;
                runner.xp_earned = 100;
                runner.elapsed_secs = 1.0;
            }
            app.award_xp_if_succeeded();
            app.runner = None;
        }
        assert!(app.player.earned_achievements.contains(&"speed_daemon".to_string()));
    }

    #[test]
    fn last_earned_achievements_captured_on_ghost_run() {
        let mut app = App::new();
        app.player = PlayerState::new();
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Enter));
        if let Some(runner) = &mut app.runner {
            runner.hints_used = 0;
            runner.hints_revealed = 0;
            runner.succeeded = true;
            runner.xp_earned = 100;
        }
        app.award_xp_if_succeeded();
        assert!(app.last_earned_achievements.contains(&"ghost".to_string()));
        assert!(app.last_earned_achievements.contains(&"blind_run".to_string()));
        assert!(app.last_earned_achievements.contains(&"no_retreat".to_string()));
    }

    #[test]
    fn last_earned_achievements_empty_on_repeat_run() {
        let mut app = App::new();
        app.player = PlayerState::new();
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Enter));
        if let Some(runner) = &mut app.runner {
            runner.hints_used = 0;
            runner.hints_revealed = 0;
            runner.succeeded = true;
            runner.xp_earned = 100;
        }
        app.award_xp_if_succeeded();
        // Achievements already earned — second call should produce empty newly_earned
        app.update(key(KeyCode::Char('1')));
        app.update(key(KeyCode::Enter));
        if let Some(runner) = &mut app.runner {
            runner.hints_used = 0;
            runner.hints_revealed = 0;
            runner.succeeded = true;
            runner.xp_earned = 100;
        }
        app.award_xp_if_succeeded();
        assert!(!app.last_earned_achievements.contains(&"ghost".to_string()));
    }

    #[test]
    fn macro_lord_awarded_after_three_macro_missions() {
        let mut app = App::new();
        app.player = PlayerState::new();
        for _ in 0..3 {
            app.screen = Screen::MissionBoard;
            app.menu_selection = 0;
            app.update(key(KeyCode::Enter));
            if let Some(runner) = &mut app.runner {
                runner.editor.track_skill("macros");
                runner.succeeded = true;
                runner.xp_earned = 100;
            }
            app.award_xp_if_succeeded();
            app.runner = None;
        }
        assert!(app.player.earned_achievements.contains(&"macro_lord".to_string()));
        assert!(app.last_earned_achievements.contains(&"macro_lord".to_string()));
    }
}
