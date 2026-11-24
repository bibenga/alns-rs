use rand_core::Rng;
use std::error::Error;
use std::fmt;

// use crate::state::State;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    Best,
    Better,
    Accept,
    Reject,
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

pub trait State {
    fn objective(&self) -> f64;
}

pub trait AcceptanceCriterion<S: State> {
    fn accept(
        &mut self,
        rnd: &mut dyn Rng,
        best: &S,
        current: &S,
        candidate: &S,
    ) -> Result<bool, Box<dyn Error>>;
}

pub trait StoppingCriterion<S: State> {
    fn is_done(&mut self, rnd: &mut dyn Rng, best: &S, current: &S)
    -> Result<bool, Box<dyn Error>>;
}

pub trait OperatorSelectionScheme<S: State> {
    fn select(
        &mut self,
        rnd: &mut dyn Rng,
        best: &S,
        current: &S,
    ) -> Result<(usize, usize), Box<dyn Error>>;

    fn update(
        &mut self,
        candidate: &S,
        delete_op_indx: usize,
        repair_op_indx: usize,
        outcome: Outcome,
    ) -> Result<(usize, usize), Box<dyn Error>>;
}

pub trait Operator<S: State> {
    fn apply(&mut self, state: &S, rnd: &mut dyn Rng) -> Result<S, Box<dyn Error>>;
}

impl<S, F> Operator<S> for F
where
    S: State,
    F: FnMut(&S, &mut dyn Rng) -> Result<S, Box<dyn Error>>,
{
    fn apply(&mut self, state: &S, rnd: &mut dyn Rng) -> Result<S, Box<dyn Error>> {
        self(state, rnd)
    }
}
