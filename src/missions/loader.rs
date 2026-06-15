use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Mission {
    pub mission: MissionMeta,
    pub story: StorySection,
    pub editor: EditorSection,
    pub objective: Objective,
    #[serde(default)]
    pub hints: Vec<MissionHint>,
    #[serde(default)]
    pub achievements: Vec<AchievementDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MissionMeta {
    pub id: String,
    pub title: String,
    pub pack: String,
    pub tier: String,
    pub xp_reward: u32,
    pub time_par: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StorySection {
    pub contact: String,
    pub briefing: String,
    pub success_msg: String,
    pub fail_msg: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EditorSection {
    pub filename: String,
    pub starting_buffer: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Objective {
    pub description: String,
    pub validator: String,
    #[serde(default)]
    pub expected_buffer: String,
    #[serde(default)]
    pub expected_patterns: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MissionHint {
    pub text: String,
    pub xp_cost: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AchievementDef {
    pub id: String,
    pub condition: String,
    pub label: String,
}

/// Win-condition validator built from the objective section.
pub enum Validator {
    Exact { expected: String },
    Pattern { patterns: Vec<String> },
}

impl Mission {
    pub fn validator(&self) -> Validator {
        match self.objective.validator.as_str() {
            "pattern" => Validator::Pattern {
                patterns: self.objective.expected_patterns.clone(),
            },
            _ => Validator::Exact {
                expected: self.objective.expected_buffer.clone(),
            },
        }
    }

    pub fn from_toml(src: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(src)
    }
}

pub fn builtin_missions() -> Vec<(&'static str, &'static str)> {
    vec![
        ("m001_init",              include_str!("../../data/missions/m001_init.toml")),
        ("m002_first_breach",      include_str!("../../data/missions/m002_first_breach.toml")),
        ("m003_cover_tracks",      include_str!("../../data/missions/m003_cover_tracks.toml")),
        ("m004_corrupted_payload", include_str!("../../data/missions/m004_corrupted_payload.toml")),
        ("m005_signal_patch",      include_str!("../../data/missions/m005_signal_patch.toml")),
        ("m006_word_hunter",       include_str!("../../data/missions/m006_word_hunter.toml")),
        ("m007_lines_edge",        include_str!("../../data/missions/m007_lines_edge.toml")),
        ("m008_top_floor",         include_str!("../../data/missions/m008_top_floor.toml")),
        ("m009_clone_protocol",    include_str!("../../data/missions/m009_clone_protocol.toml")),
        ("m010_keyword_swap",      include_str!("../../data/missions/m010_keyword_swap.toml")),
        ("m011_character_hunt",    include_str!("../../data/missions/m011_character_hunt.toml")),
        ("m012_semicolon_protocol",include_str!("../../data/missions/m012_semicolon_protocol.toml")),
        ("m013_quote_surgery",     include_str!("../../data/missions/m013_quote_surgery.toml")),
        ("m014_inner_block",       include_str!("../../data/missions/m014_inner_block.toml")),
        ("m015_the_repeater",      include_str!("../../data/missions/m015_the_repeater.toml")),
        ("m016_named_drop",        include_str!("../../data/missions/m016_named_drop.toml")),
        ("m017_visual_strike",     include_str!("../../data/missions/m017_visual_strike.toml")),
        ("m018_line_selection",    include_str!("../../data/missions/m018_line_selection.toml")),
        ("m019_register_vault",    include_str!("../../data/missions/m019_register_vault.toml")),
        ("m020_visual_replace",    include_str!("../../data/missions/m020_visual_replace.toml")),
        ("m021_find_replace",      include_str!("../../data/missions/m021_find_replace.toml")),
        ("m022_global_sweep",      include_str!("../../data/missions/m022_global_sweep.toml")),
        ("m023_three_forward",     include_str!("../../data/missions/m023_three_forward.toml")),
        ("m024_mass_delete",       include_str!("../../data/missions/m024_mass_delete.toml")),
        ("m025_the_multiplier",    include_str!("../../data/missions/m025_the_multiplier.toml")),
        ("m026_the_architect",     include_str!("../../data/missions/m026_the_architect.toml")),
        ("m027_pattern_sweep",     include_str!("../../data/missions/m027_pattern_sweep.toml")),
        ("m028_deep_infiltration", include_str!("../../data/missions/m028_deep_infiltration.toml")),
        ("m029_ghost_protocol",    include_str!("../../data/missions/m029_ghost_protocol.toml")),
        ("m030_zero_day",          include_str!("../../data/missions/m030_zero_day.toml")),
    ]
}

pub fn load_builtin_missions() -> Vec<Mission> {
    builtin_missions()
        .into_iter()
        .filter_map(|(id, src)| {
            Mission::from_toml(src).map_err(|e| {
                eprintln!("Warning: failed to parse built-in mission {}: {}", id, e);
            }).ok()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[mission]
id = "test_001"
title = "Test Mission"
pack = "core"
tier = "script_kiddie"
xp_reward = 100
time_par = 60

[story]
contact = "CIPHER"
briefing = "Do the thing."
success_msg = "Win!"
fail_msg = "Lose."

[editor]
filename = "test.txt"
starting_buffer = "hello\n"

[objective]
description = "Change hello to world"
validator = "exact"
expected_buffer = "world\n"

[[hints]]
text = "Use cw"
xp_cost = 0
"#;

    #[test]
    fn parse_valid_mission_toml() {
        let m = Mission::from_toml(SAMPLE).expect("parse failed");
        assert_eq!(m.mission.id, "test_001");
        assert_eq!(m.mission.xp_reward, 100);
        assert_eq!(m.story.contact, "CIPHER");
        assert_eq!(m.editor.filename, "test.txt");
        assert_eq!(m.hints.len(), 1);
    }

    #[test]
    fn validator_exact_when_type_is_exact() {
        let m = Mission::from_toml(SAMPLE).unwrap();
        assert!(matches!(m.validator(), Validator::Exact { .. }));
    }

    #[test]
    fn load_builtin_missions_returns_thirty() {
        let missions = load_builtin_missions();
        assert_eq!(missions.len(), 30);
    }

    #[test]
    fn builtin_mission_ids_are_correct() {
        let missions = load_builtin_missions();
        let ids: Vec<&str> = missions.iter().map(|m| m.mission.id.as_str()).collect();
        assert!(ids.contains(&"m001_init"));
        assert!(ids.contains(&"m015_the_repeater"));
        assert!(ids.contains(&"m030_zero_day"));
    }
}
