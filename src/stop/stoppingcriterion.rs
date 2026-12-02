use crate::State;
use rand_core::Rng;
use std::error::Error;

pub trait StoppingCriterion<S: State> {
    fn done(&mut self, rng: &mut dyn Rng, best: &S, current: &S) -> Result<bool, Box<dyn Error>>;
}
