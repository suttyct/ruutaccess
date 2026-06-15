use serde::{Deserialize, Serialize};
use crate::progression::Rank;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub xp: u32,
    pub total_playtime_secs: u64,
    pub completed_missions: Vec<String>,
    pub unlocked_skills: Vec<String>,
    pub earned_achievements: Vec<String>,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            xp: 0,
            total_playtime_secs: 0,
            completed_missions: Vec::new(),
            unlocked_skills: Vec::new(),
            earned_achievements: Vec::new(),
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

    pub fn earn_achievement(&mut self, id: &str) {
        if !self.earned_achievements.iter().any(|a| a == id) {
            self.earned_achievements.push(id.to_string());
        }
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
}
