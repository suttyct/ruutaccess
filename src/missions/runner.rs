use super::loader::Mission;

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

pub struct Runner {
    pub mission: Mission,
    pub phase: Phase,
    pub editor: crate::engine::Editor,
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
        let editor = crate::engine::Editor::new(&starting);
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
}
