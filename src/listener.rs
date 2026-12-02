use std::error::Error;
use std::time::Instant;

use crate::{Outcome, State};

pub trait Listener<S: State> {
    fn on_outcome(&mut self, outcome: Outcome, state: &S) -> Result<(), Box<dyn Error>>;
}

impl<S, F> Listener<S> for F
where
    S: State,
    F: FnMut(Outcome, &S) -> Result<(), Box<dyn Error>>,
{
    fn on_outcome(&mut self, outcome: Outcome, state: &S) -> Result<(), Box<dyn Error>> {
        self(outcome, state)
    }
}

pub struct DebugListener {
    start: Instant,
    current_iteration: u64,
    best_count: u64,
}

impl Default for DebugListener {
    fn default() -> Self {
        Self {
            start: Instant::now(),
            current_iteration: 0,
            best_count: 0,
        }
    }
}

impl DebugListener {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<S: State> Listener<S> for DebugListener {
    fn on_outcome(&mut self, outcome: Outcome, state: &S) -> Result<(), Box<dyn Error>> {
        self.current_iteration += 1;
        if outcome == Outcome::Best {
            self.best_count += 1;
            println!(
                "best #{:<4} | iter {:>8} | {:>9.2?} | obj = {:.4}",
                self.best_count,
                self.current_iteration,
                self.start.elapsed(),
                state.objective()
            );
        }
        Ok(())
    }
}
