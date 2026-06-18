use serde::{Deserialize, Serialize};
use crate::progression::Rank;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub xp: u32,
    pub total_playtime_secs: u64,
    pub completed_missions: Vec<String>,
    pub unlocked_skills: Vec<String>,
    pub earned_achievements: Vec<String>,
    #[serde(default)]
    pub speed_runs: u32,
    #[serde(default)]
    pub elite_streak: u32,
    #[serde(default)]
    pub macro_missions: u32,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            xp: 0,
            total_playtime_secs: 0,
            completed_missions: Vec::new(),
            unlocked_skills: Vec::new(),
            earned_achievements: Vec::new(),
            speed_runs: 0,
            elite_streak: 0,
            macro_missions: 0,
        }
    }

    pub fn rank(&self) -> Rank {
        Rank::from_xp(self.xp)
    }

    pub fn add_xp(&mut self, amount: u32) {
        self.xp += amount;
    }

    pub fn mark_mission_complete(&mut self, id: &str) {
        if !self.completed_missions.iter().any(|m| m == id) {
            self.completed_missions.push(id.to_string());
        }
    }

    pub fn xp_to_next_rank(&self) -> Option<u32> {
        self.rank().next_threshold().map(|t| t.saturating_sub(self.xp))
    }

    pub fn unlock_skill(&mut self, skill_id: &str) {
        if !self.unlocked_skills.iter().any(|s| s == skill_id) {
            self.unlocked_skills.push(skill_id.to_string());
        }
    }

    pub fn earn_achievement(&mut self, id: &str) -> bool {
        if !self.earned_achievements.iter().any(|a| a == id) {
            self.earned_achievements.push(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn record_speed_run(&mut self) -> bool {
        self.speed_runs += 1;
        if self.speed_runs >= 5 {
            self.earn_achievement("speed_daemon")
        } else {
            false
        }
    }

    pub fn record_macro_mission(&mut self) -> bool {
        self.macro_missions += 1;
        if self.macro_missions >= 3 {
            self.earn_achievement("macro_lord")
        } else {
            false
        }
    }

    pub fn update_elite_streak(&mut self, ghost_and_speed: bool) -> bool {
        if ghost_and_speed {
            self.elite_streak += 1;
            if self.elite_streak >= 5 {
                return self.earn_achievement("elite_streak");
            }
        } else {
            self.elite_streak = 0;
        }
        false
    }

    pub fn save_path() -> Option<std::path::PathBuf> {
        dirs::home_dir().map(|h| h.join(".ruutaccess").join("save.toml"))
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let Some(path) = Self::save_path() else { return Ok(()); };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, toml::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn load() -> Self {
        let Some(path) = Self::save_path() else { return Self::new(); };
        let Ok(content) = std::fs::read_to_string(&path) else { return Self::new(); };
        toml::from_str(&content).unwrap_or_else(|_| Self::new())
    }
}

impl Default for PlayerState {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_player_starts_at_zero() {
        let p = PlayerState::new();
        assert_eq!(p.xp, 0);
        assert!(p.completed_missions.is_empty());
        assert_eq!(p.rank(), crate::progression::Rank::ScriptKiddie);
    }

    #[test]
    fn add_xp_updates_total() {
        let mut p = PlayerState::new();
        p.add_xp(500);
        assert_eq!(p.xp, 500);
    }

    #[test]
    fn rank_updates_with_xp() {
        let mut p = PlayerState::new();
        p.add_xp(2000);
        assert_eq!(p.rank(), crate::progression::Rank::Rookie);
    }

    #[test]
    fn mark_mission_complete_deduplicates() {
        let mut p = PlayerState::new();
        p.mark_mission_complete("m001_init");
        p.mark_mission_complete("m001_init");
        assert_eq!(p.completed_missions.len(), 1);
    }

    #[test]
    fn xp_to_next_rank() {
        let mut p = PlayerState::new();
        p.add_xp(500);
        assert_eq!(p.xp_to_next_rank(), Some(1500));
    }

    #[test]
    fn roundtrip_toml() {
        let mut p = PlayerState::new();
        p.add_xp(1234);
        p.mark_mission_complete("m001_init");
        p.unlocked_skills.push("hjkl".to_string());
        let toml_str = toml::to_string(&p).unwrap();
        let p2: PlayerState = toml::from_str(&toml_str).unwrap();
        assert_eq!(p2.xp, 1234);
        assert_eq!(p2.completed_missions, vec!["m001_init"]);
        assert_eq!(p2.unlocked_skills, vec!["hjkl"]);
    }

    #[test]
    fn speed_daemon_awarded_on_fifth_speed_run() {
        let mut p = PlayerState::new();
        for _ in 0..4 {
            p.record_speed_run();
        }
        assert!(!p.earned_achievements.contains(&"speed_daemon".to_string()));
        p.record_speed_run();
        assert!(p.earned_achievements.contains(&"speed_daemon".to_string()));
    }

    #[test]
    fn elite_streak_resets_on_non_elite_run() {
        let mut p = PlayerState::new();
        p.update_elite_streak(true);
        p.update_elite_streak(true);
        p.update_elite_streak(false);
        assert_eq!(p.elite_streak, 0);
        assert!(!p.earned_achievements.contains(&"elite_streak".to_string()));
    }

    #[test]
    fn elite_streak_awarded_on_fifth_consecutive() {
        let mut p = PlayerState::new();
        for _ in 0..5 {
            p.update_elite_streak(true);
        }
        assert!(p.earned_achievements.contains(&"elite_streak".to_string()));
    }

    #[test]
    fn new_player_speed_runs_and_elite_streak_are_zero() {
        let p = PlayerState::new();
        assert_eq!(p.speed_runs, 0);
        assert_eq!(p.elite_streak, 0);
    }

    #[test]
    fn macro_lord_awarded_on_third_macro_mission() {
        let mut p = PlayerState::new();
        p.record_macro_mission();
        p.record_macro_mission();
        assert!(!p.earned_achievements.contains(&"macro_lord".to_string()));
        p.record_macro_mission();
        assert!(p.earned_achievements.contains(&"macro_lord".to_string()));
    }

    #[test]
    fn roundtrip_toml_includes_speed_runs_and_elite_streak() {
        let mut p = PlayerState::new();
        p.speed_runs = 3;
        p.elite_streak = 2;
        let s = toml::to_string(&p).unwrap();
        let p2: PlayerState = toml::from_str(&s).unwrap();
        assert_eq!(p2.speed_runs, 3);
        assert_eq!(p2.elite_streak, 2);
    }
}
