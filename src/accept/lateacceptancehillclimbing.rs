use crate::{AcceptanceCriterion, State};
use rand_core::Rng;
use std::error::Error;

pub struct LateAcceptanceHillClimbing {
    pub greedy: bool,
    pub better_history: bool,

    history: Vec<f64>,
    head: usize,
    size: usize,
}

impl LateAcceptanceHillClimbing {
    pub fn new(lookback_period: usize, greedy: bool, better_history: bool) -> Self {
        Self {
            greedy,
            better_history,
            history: vec![0.0; lookback_period],
            head: 0,
            size: 0,
        }
    }

    fn push(&mut self, v: f64) {
        let period = self.history.len();
        if period == 0 {
            return;
        }
        let idx = (self.head + self.size) % period;
        self.history[idx] = v;
        if self.size < period {
            self.size += 1;
        } else {
            self.head = (self.head + 1) % period;
        }
    }

    fn oldest(&self) -> f64 {
        self.history[self.head]
    }
}

impl<S: State> AcceptanceCriterion<S> for LateAcceptanceHillClimbing {
    fn accept(
        &mut self,
        _rng: &mut dyn Rng,
        _best: &S,
        current: &S,
        candidate: &S,
    ) -> Result<bool, Box<dyn Error>> {
        let cand_obj = candidate.objective();
        let curr_obj = current.objective();

        if self.size == 0 {
            self.push(curr_obj);
            return Ok(cand_obj < curr_obj);
        }

        let oldest = self.oldest();
        let mut res = cand_obj < oldest;

        if !res && self.greedy {
            res = cand_obj < curr_obj;
        }

        if self.better_history {
            self.push(curr_obj.min(oldest));
        } else {
            self.push(curr_obj);
        }

        Ok(res)
    }
}
