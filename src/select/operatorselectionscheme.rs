use crate::{Outcome, State};
use rand_core::Rng;
use std::error::Error;

pub trait OperatorSelectionScheme<S: State> {
    fn select(
        &mut self,
        rng: &mut dyn Rng,
        best: &S,
        current: &S,
    ) -> Result<(usize, usize), Box<dyn Error>>;

    fn update(
        &mut self,
        candidate: &S,
        delete_op_indx: usize,
        repair_op_indx: usize,
        outcome: Outcome,
    ) -> Result<(), Box<dyn Error>>;
}
