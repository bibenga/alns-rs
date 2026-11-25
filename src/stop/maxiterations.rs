use crate::{State, StoppingCriterion};
use rand::Rng;
use std::error::Error;

pub struct MaxIterations {
    pub max_iterations: usize,
    current_iteration: usize,
}

impl MaxIterations {
    pub fn new(max_iterations: usize) -> Self {
        Self {
            max_iterations,
            current_iteration: 0,
        }
    }
}

impl<S: State> StoppingCriterion<S> for MaxIterations {
    fn is_done(
        &mut self,
        _rnd: &mut dyn Rng,
        _best: &S,
        _current: &S,
    ) -> Result<bool, Box<dyn Error>> {
        self.current_iteration += 1;
        Ok(self.current_iteration > self.max_iterations)
    }
}
