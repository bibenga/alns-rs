use std::fmt;
use std::ops::{Index, IndexMut};
use std::time::Duration;

use crate::Outcome;

/// Statistics collected while running ALNS.
#[derive(Debug)]
pub struct Statistics {
    iteration_count: u64,
    total_runtime: Duration,
    collect_objectives: bool,
    objectives: Option<Vec<ObjectiveRecord>>,
    destroy_operator_counts: Vec<OperatorCounts>,
    repair_operator_counts: Vec<OperatorCounts>,
}

impl Statistics {
    pub(crate) fn new(collect_objectives: bool, num_destroy: usize, num_repair: usize) -> Self {
        Self {
            iteration_count: 0,
            total_runtime: Duration::ZERO,
            collect_objectives,
            objectives: collect_objectives.then(Vec::new),
            destroy_operator_counts: vec![OperatorCounts::default(); num_destroy],
            repair_operator_counts: vec![OperatorCounts::default(); num_repair],
        }
    }

    pub(crate) fn collect_objective(&mut self, elapsed_time: Duration, objective: f64) {
        if let Some(objectives) = &mut self.objectives {
            objectives.push(ObjectiveRecord {
                elapsed_time,
                objective,
            });
        }
    }

    pub(crate) fn collect_operators(&mut self, d_idx: usize, r_idx: usize, outcome: Outcome) {
        self.destroy_operator_counts[d_idx][outcome] += 1;
        self.repair_operator_counts[r_idx][outcome] += 1;
    }

    pub(crate) fn inc_iteration_count(&mut self) {
        self.iteration_count += 1;
    }

    pub(crate) fn set_total_runtime(&mut self, total_runtime: Duration) {
        self.total_runtime = total_runtime;
    }

    pub fn iteration_count(&self) -> u64 {
        self.iteration_count
    }

    pub fn total_runtime(&self) -> Duration {
        self.total_runtime
    }

    pub fn collect_objectives(&self) -> bool {
        self.collect_objectives
    }

    // pub fn objectives(&self) -> Option<&[ObjectiveRecord]> {
    //     self.objectives.as_deref()
    // }

    pub fn objectives(&self) -> &[ObjectiveRecord] {
        self.objectives.as_deref().unwrap_or(&[])
    }

    pub fn destroy_operator_counts(&self) -> &[OperatorCounts] {
        &self.destroy_operator_counts
    }

    pub fn repair_operator_counts(&self) -> &[OperatorCounts] {
        &self.repair_operator_counts
    }
}

#[derive(Debug, Default)]
pub struct ObjectiveRecord {
    pub elapsed_time: Duration,
    pub objective: f64,
}

#[derive(Debug, Clone, Default)]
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
            "{{{}:{}, {}:{}, {}:{}, {}:{}}}",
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
