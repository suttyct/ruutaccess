use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    ScriptKiddie,
    Rookie,
    BlackHat,
    GreyHat,
    WhiteHat,
    Elite,
}

impl Rank {
    pub fn from_xp(xp: u32) -> Self {
        match xp {
            0..=1999 => Rank::ScriptKiddie,
            2000..=5999 => Rank::Rookie,
            6000..=14999 => Rank::BlackHat,
            15000..=29999 => Rank::GreyHat,
            30000..=59999 => Rank::WhiteHat,
            _ => Rank::Elite,
        }
    }

    pub fn xp_threshold(&self) -> u32 {
        match self {
            Rank::ScriptKiddie => 0,
            Rank::Rookie => 2000,
            Rank::BlackHat => 6000,
            Rank::GreyHat => 15000,
            Rank::WhiteHat => 30000,
            Rank::Elite => 60000,
        }
    }

    pub fn next_threshold(&self) -> Option<u32> {
        match self {
            Rank::ScriptKiddie => Some(2000),
            Rank::Rookie => Some(6000),
            Rank::BlackHat => Some(15000),
            Rank::GreyHat => Some(30000),
            Rank::WhiteHat => Some(60000),
            Rank::Elite => None,
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Rank::ScriptKiddie => "SCRIPT KIDDIE",
            Rank::Rookie => "ROOKIE",
            Rank::BlackHat => "BLACK HAT",
            Rank::GreyHat => "GREY HAT",
            Rank::WhiteHat => "WHITE HAT",
            Rank::Elite => "ELITE",
        }
    }

    pub fn flavour(&self) -> &str {
        match self {
            Rank::ScriptKiddie => "Burner laptop, borrowed tools",
            Rank::Rookie => "First successful breach",
            Rank::BlackHat => "Known in underground forums",
            Rank::GreyHat => "Governments are watching",
            Rank::WhiteHat => "Corps pay you to break their own systems",
            Rank::Elite => "Ghost. No one knows your real name.",
        }
    }
}

impl Default for Rank {
    fn default() -> Self {
        Rank::ScriptKiddie
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_from_xp_zero_is_script_kiddie() {
        assert_eq!(Rank::from_xp(0), Rank::ScriptKiddie);
    }

    #[test]
    fn rank_from_xp_exactly_at_threshold() {
        assert_eq!(Rank::from_xp(2000), Rank::Rookie);
        assert_eq!(Rank::from_xp(6000), Rank::BlackHat);
    }

    #[test]
    fn rank_from_xp_just_below_threshold() {
        assert_eq!(Rank::from_xp(1999), Rank::ScriptKiddie);
        assert_eq!(Rank::from_xp(5999), Rank::Rookie);
    }

    #[test]
    fn rank_display_name() {
        assert_eq!(Rank::Elite.display_name(), "ELITE");
        assert_eq!(Rank::ScriptKiddie.display_name(), "SCRIPT KIDDIE");
    }

    #[test]
    fn rank_xp_threshold() {
        assert_eq!(Rank::Rookie.xp_threshold(), 2000);
        assert_eq!(Rank::Elite.xp_threshold(), 60000);
    }

    #[test]
    fn rank_next_threshold() {
        assert_eq!(Rank::ScriptKiddie.next_threshold(), Some(2000));
        assert_eq!(Rank::Elite.next_threshold(), None);
    }

    #[test]
    fn rank_flavour_text() {
        assert!(!Rank::BlackHat.flavour().is_empty());
    }
}
