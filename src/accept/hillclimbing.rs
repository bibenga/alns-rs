use crate::{AcceptanceCriterion, State};
use rand::Rng;
use std::error::Error;

#[derive(Default)]
pub struct HillClimbing;

impl HillClimbing {
    pub fn new() -> Self {
        Self
    }
}

impl<S: State> AcceptanceCriterion<S> for HillClimbing {
    fn accept(
        &mut self,
        _rnd: &mut dyn Rng,
        _best: &S,
        current: &S,
        candidate: &S,
    ) -> Result<bool, Box<dyn Error>> {
        Ok(candidate.objective() <= current.objective())
    }
}
