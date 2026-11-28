use crate::{State, StoppingCriterion};
use rand_core::Rng;
use std::error::Error;
use std::time::{Duration, Instant};

pub struct MaxRuntime {
    pub max_runtime: Duration,
    started: Option<Instant>,
}

impl MaxRuntime {
    pub fn new(max_runtime: Duration) -> Self {
        Self {
            max_runtime,
            started: None,
        }
    }
}

impl<S: State> StoppingCriterion<S> for MaxRuntime {
    fn done(
        &mut self,
        _rng: &mut dyn Rng,
        _best: &S,
        _current: &S,
    ) -> Result<bool, Box<dyn Error>> {
        match self.started {
            None => {
                self.started = Some(Instant::now());
                Ok(false)
            }
            Some(started) => Ok(started.elapsed() > self.max_runtime),
        }
    }
}
