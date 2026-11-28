use crate::{State, StoppingCriterion};
use rand_core::Rng;
use std::error::Error;

pub struct NoImprovement {
    max_iterations: usize,
    counter: usize,
    is_initialized: bool,
    target: f64,
}

impl NoImprovement {
    pub fn new(max_iterations: usize) -> Self {
        Self {
            max_iterations,
            counter: 0,
            is_initialized: false,
            target: 0.0,
        }
    }
}

impl<S: State> StoppingCriterion<S> for NoImprovement {
    fn done(&mut self, _rng: &mut dyn Rng, best: &S, _current: &S) -> Result<bool, Box<dyn Error>> {
        if !self.is_initialized || best.objective() < self.target {
            self.is_initialized = true;
            self.target = best.objective();
            self.counter = 0;
        } else {
            self.counter += 1;
        }
        Ok(self.counter >= self.max_iterations)
    }
}
