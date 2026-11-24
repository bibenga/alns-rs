use rand::rngs::StdRng;
use rand_core::Rng;
use std::error::Error;
use std::fmt;
use std::ops::{Index, IndexMut};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    Best = 0,
    Better = 1,
    Accept = 2,
    Reject = 3,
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

/// Statistics collected while running ALNS.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Statistics {
    pub iteration_count: u64,
    pub total_runtime: Duration,
    pub objectives: Vec<ObjectiveRecord>,
    pub destroy_operator_counts: Vec<OperatorCounts>,
    pub repair_operator_counts: Vec<OperatorCounts>,
}

impl Statistics {
    pub(crate) fn new(num_destroy: usize, num_repair: usize) -> Self {
        Self {
            iteration_count: 0,
            total_runtime: Duration::ZERO,
            objectives: Vec::with_capacity(128),
            destroy_operator_counts: vec![OperatorCounts::default(); num_destroy],
            repair_operator_counts: vec![OperatorCounts::default(); num_repair],
        }
    }

    pub(crate) fn collect_objective(&mut self, elapsed_time: Duration, objective: f64) {
        self.objectives.push(ObjectiveRecord {
            elapsed_time,
            objective,
        });
    }

    pub(crate) fn collect_operators(&mut self, d_idx: usize, r_idx: usize, outcome: Outcome) {
        self.destroy_operator_counts[d_idx][outcome] += 1;
        self.repair_operator_counts[r_idx][outcome] += 1;
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ObjectiveRecord {
    pub elapsed_time: Duration,
    pub objective: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct OperatorCounts([u64; 4]);

impl Index<Outcome> for OperatorCounts {
    type Output = u64;

    fn index(&self, outcome: Outcome) -> &u64 {
        &self.0[outcome as usize]
    }
}

impl IndexMut<Outcome> for OperatorCounts {
    fn index_mut(&mut self, outcome: Outcome) -> &mut u64 {
        &mut self.0[outcome as usize]
    }
}

impl fmt::Display for OperatorCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{{{}:{} {}:{} {}:{} {}:{}}}",
            Outcome::Best,
            self[Outcome::Best],
            Outcome::Better,
            self[Outcome::Better],
            Outcome::Accept,
            self[Outcome::Accept],
            Outcome::Reject,
            self[Outcome::Reject],
        )
    }
}
