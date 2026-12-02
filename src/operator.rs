use crate::State;
use rand_core::Rng;
use std::error::Error;

pub trait DestroyOperator<S: State> {
    fn destroy(&mut self, state: &S, rng: &mut dyn Rng) -> Result<S, Box<dyn Error>>;
}

impl<S, F> DestroyOperator<S> for F
where
    S: State,
    F: FnMut(&S, &mut dyn Rng) -> Result<S, Box<dyn Error>>,
{
    fn destroy(&mut self, state: &S, rng: &mut dyn Rng) -> Result<S, Box<dyn Error>> {
        self(state, rng)
    }
}

#[macro_export]
macro_rules! destroy_operators {
    ($($op:expr),* $(,)?) => {
        ::std::vec![
            $(::std::boxed::Box::new($op) as ::std::boxed::Box<dyn $crate::DestroyOperator<_>>),*
        ]
    };
}

pub trait RepairOperator<S: State> {
    fn repair(&mut self, state: S, rng: &mut dyn Rng) -> Result<S, Box<dyn Error>>;
}

impl<S, F> RepairOperator<S> for F
where
    S: State,
    F: FnMut(S, &mut dyn Rng) -> Result<S, Box<dyn Error>>,
{
    fn repair(&mut self, state: S, rng: &mut dyn Rng) -> Result<S, Box<dyn Error>> {
        self(state, rng)
    }
}

#[macro_export]
macro_rules! repair_operators {
    ($($op:expr),* $(,)?) => {
        ::std::vec![
            $(::std::boxed::Box::new($op) as ::std::boxed::Box<dyn $crate::RepairOperator<_>>),*
        ]
    };
}
