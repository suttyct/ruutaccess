#[derive(Debug, Clone)]
pub enum Validator {
    Exact { expected: String },
    Pattern { patterns: Vec<String> },
}

fn normalise(s: &str) -> &str {
    s.trim_end_matches('\n')
}

impl Validator {
    pub fn check(&self, buffer: &str) -> bool {
        match self {
            Validator::Exact { expected } => {
                normalise(buffer) == normalise(expected)
            }
            Validator::Pattern { patterns } => {
                let _ = patterns;
                false // implemented in Task 11
            }
        }
    }
}
