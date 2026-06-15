pub struct Achievement {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub condition_hint: &'static str,
}

impl Achievement {
    pub fn is_earned(&self, earned: &[String]) -> bool {
        earned.iter().any(|e| e == self.id)
    }
}

pub static ACHIEVEMENTS: &[Achievement] = &[
    Achievement { id: "ghost",        label: "Ghost",        description: "Complete a mission with zero hints",                      condition_hint: "Don't use any hints" },
    Achievement { id: "speed_daemon", label: "Speed Daemon", description: "Beat par time on 5 missions",                             condition_hint: "Complete 5 missions under par" },
    Achievement { id: "one_shot",     label: "One Shot",     description: "Complete a mission in a single compound command",         condition_hint: "Submit on first :wq" },
    Achievement { id: "macro_lord",   label: "Macro Lord",   description: "Use a macro in 3 different missions",                     condition_hint: "Record and replay qq @q in 3 missions" },
    Achievement { id: "deep_cover",   label: "Deep Cover",   description: "Complete all missions in a pack",                         condition_hint: "Finish every mission in one pack" },
    Achievement { id: "no_retreat",   label: "No Retreat",   description: "Complete a mission without using u (undo)",               condition_hint: "No undo key presses" },
    Achievement { id: "blind_run",    label: "Blind Run",    description: "Complete a mission without opening hints at all",         condition_hint: "Don't press ? once" },
    Achievement { id: "elite_streak", label: "Elite Streak", description: "Complete 5 missions in a row with ghost + speed bonuses", condition_hint: "5 consecutive ghost + speed runs" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn achievements_not_empty() {
        assert!(!ACHIEVEMENTS.is_empty());
    }

    #[test]
    fn all_achievement_ids_unique() {
        let ids: Vec<&str> = ACHIEVEMENTS.iter().map(|a| a.id).collect();
        let mut seen = std::collections::HashSet::new();
        for id in &ids { assert!(seen.insert(*id), "duplicate id: {}", id); }
    }

    #[test]
    fn is_earned_when_in_set() {
        let earned = vec!["ghost".to_string()];
        let a = ACHIEVEMENTS.iter().find(|a| a.id == "ghost").unwrap();
        assert!(a.is_earned(&earned));
    }

    #[test]
    fn is_not_earned_when_absent() {
        let earned: Vec<String> = vec![];
        let a = ACHIEVEMENTS.iter().find(|a| a.id == "ghost").unwrap();
        assert!(!a.is_earned(&earned));
    }
}
