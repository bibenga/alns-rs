use crate::State;
use rand_core::Rng;
use std::error::Error;

pub trait AcceptanceCriterion<S: State> {
    fn accept(
        &mut self,
        rng: &mut dyn Rng,
        best: &S,
        current: &S,
        candidate: &S,
    ) -> Result<bool, Box<dyn Error>>;
}
