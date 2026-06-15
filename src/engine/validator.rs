use regex::Regex;

fn normalise(s: &str) -> &str {
    s.trim_end_matches('\n')
}

/// How the mission runner checks if the player has solved the puzzle.
#[derive(Debug, Clone)]
pub enum Validator {
    /// Buffer must match `expected` exactly (trailing newlines ignored).
    Exact { expected: String },
    /// Every pattern (regex) must match somewhere in the buffer.
    Pattern { patterns: Vec<String> },
}

impl Validator {
    pub fn check(&self, buffer: &str) -> bool {
        match self {
            Validator::Exact { expected } => {
                normalise(buffer) == normalise(expected)
            }
            Validator::Pattern { patterns } => {
                patterns.iter().all(|pat| {
                    Regex::new(pat)
                        .map(|re| re.is_match(buffer))
                        .unwrap_or(false)
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_match_passes() {
        let v = Validator::Exact { expected: "hello\nworld".to_string() };
        assert!(v.check("hello\nworld"));
    }

    #[test]
    fn exact_match_ignores_trailing_newline() {
        let v = Validator::Exact { expected: "hello\n".to_string() };
        assert!(v.check("hello"));
    }

    #[test]
    fn exact_match_fails_on_content_difference() {
        let v = Validator::Exact { expected: "hello".to_string() };
        assert!(!v.check("world"));
    }

    #[test]
    fn pattern_all_must_match() {
        let v = Validator::Pattern {
            patterns: vec![r"timeout = 60".to_string(), r"debug = true".to_string()],
        };
        assert!(v.check("timeout = 60\ndebug = true\nother = stuff"));
    }

    #[test]
    fn pattern_fails_if_any_missing() {
        let v = Validator::Pattern {
            patterns: vec![r"timeout = 60".to_string(), r"debug = true".to_string()],
        };
        assert!(!v.check("timeout = 60\ndebug = false"));
    }

    #[test]
    fn pattern_uses_regex() {
        let v = Validator::Pattern {
            patterns: vec![r"port = \d+".to_string()],
        };
        assert!(v.check("port = 8080"));
        assert!(!v.check("port = abc"));
    }

    #[test]
    fn pattern_invalid_regex_returns_false() {
        let v = Validator::Pattern {
            patterns: vec!["[invalid regex".to_string()],
        };
        assert!(!v.check("anything"));
    }
}
