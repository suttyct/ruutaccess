#[derive(Debug, Clone)]
pub enum Validator {
    Exact { expected: String },
    Pattern { patterns: Vec<String> },
}

impl Validator {
    pub fn check(&self, buffer: &str) -> bool {
        match self {
            Validator::Exact { expected } => {
                let a = buffer.trim_end_matches('\n');
                let b = expected.trim_end_matches('\n');
                a == b
            }
            Validator::Pattern { patterns } => {
                let _ = patterns;
                false // implemented in Task 11
            }
        }
    }
}
