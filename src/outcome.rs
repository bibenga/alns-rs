use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    Best = 0,
    Better = 1,
    Accept = 2,
    Reject = 3,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Outcome::Best => "Best",
            Outcome::Better => "Better",
            Outcome::Accept => "Accept",
            Outcome::Reject => "Reject",
        };
        f.write_str(s)
    }
}
