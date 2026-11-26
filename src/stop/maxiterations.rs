use crate::{State, StoppingCriterion};
use rand_core::Rng;
use std::error::Error;

pub struct MaxIterations {
    max_iterations: u64,
    current_iteration: u64,
}

impl MaxIterations {
    pub fn new(max_iterations: u64) -> Self {
        Self {
            max_iterations,
            current_iteration: 0,
        }
    }
}

impl<S: State> StoppingCriterion<S> for MaxIterations {
    fn done(
        &mut self,
        _rng: &mut dyn Rng,
        _best: &S,
        _current: &S,
    ) -> Result<bool, Box<dyn Error>> {
        self.current_iteration += 1;
        Ok(self.current_iteration > self.max_iterations)
    }
}
