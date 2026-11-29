use rand_core::Rng;
use std::error::Error;
use std::fmt;
use std::ops::{Index, IndexMut};
use std::time::{Duration, Instant};

pub mod accept;
pub mod select;
pub mod stop;

mod math;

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

pub trait State: Clone {
    fn objective(&self) -> f64;
}

pub trait AcceptanceCriterion<S: State> {
    fn accept(
        &mut self,
        rng: &mut dyn Rng,
        best: &S,
        current: &S,
        candidate: &S,
    ) -> Result<bool, Box<dyn Error>>;
}

pub trait StoppingCriterion<S: State> {
    fn done(&mut self, rng: &mut dyn Rng, best: &S, current: &S) -> Result<bool, Box<dyn Error>>;
}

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
    ) -> Result<(usize, usize), Box<dyn Error>>;
}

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
    fn new(collect_objectives: bool, num_destroy: usize, num_repair: usize) -> Self {
        Self {
            iteration_count: 0,
            total_runtime: Duration::ZERO,
            collect_objectives,
            objectives: collect_objectives.then(Vec::new),
            destroy_operator_counts: vec![OperatorCounts::default(); num_destroy],
            repair_operator_counts: vec![OperatorCounts::default(); num_repair],
        }
    }

    fn collect_objective(&mut self, elapsed_time: Duration, objective: f64) {
        if let Some(objectives) = &mut self.objectives {
            objectives.push(ObjectiveRecord {
                elapsed_time,
                objective,
            });
        }
    }

    fn collect_operators(&mut self, d_idx: usize, r_idx: usize, outcome: Outcome) {
        self.destroy_operator_counts[d_idx][outcome] += 1;
        self.repair_operator_counts[r_idx][outcome] += 1;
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

pub struct Alns<S: State> {
    collect_objectives: bool,
    listener: Option<Box<dyn Listener<S>>>,
    destroy_operators: Vec<Box<dyn DestroyOperator<S>>>,
    repair_operators: Vec<Box<dyn RepairOperator<S>>>,
}

impl<S: State> Default for Alns<S> {
    fn default() -> Self {
        Self {
            collect_objectives: false,
            listener: None,
            destroy_operators: Vec::new(),
            repair_operators: Vec::new(),
        }
    }
}

impl<S: State> Alns<S> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_with_operators(
        destroy_operators: Vec<Box<dyn DestroyOperator<S>>>,
        repair_operators: Vec<Box<dyn RepairOperator<S>>>,
    ) -> Self {
        Self {
            collect_objectives: false,
            listener: None,
            destroy_operators,
            repair_operators,
        }
    }
}

impl<S: State> Alns<S> {
    pub fn enable_objective_collecting(&mut self) {
        self.collect_objectives = true;
    }

    pub fn add_destroy_operator<O: DestroyOperator<S> + 'static>(&mut self, operator: O) {
        self.destroy_operators.push(Box::new(operator));
    }

    pub fn add_repair_operator<O: RepairOperator<S> + 'static>(&mut self, operator: O) {
        self.repair_operators.push(Box::new(operator));
    }

    pub fn set_listener<L: Listener<S> + 'static>(&mut self, listener: L) {
        self.listener = Some(Box::new(listener));
    }

    pub fn iterate(
        &mut self,
        init_sol: &S,
        select: &mut dyn OperatorSelectionScheme<S>,
        accept: &mut dyn AcceptanceCriterion<S>,
        stop: &mut dyn StoppingCriterion<S>,
        rng: &mut dyn Rng,
    ) -> Result<(S, Statistics), Box<dyn Error>> {
        if self.destroy_operators.is_empty() || self.repair_operators.is_empty() {
            panic!("Missing destroy or repair operators.");
        }

        let mut curr = init_sol.clone();
        let mut best = init_sol.clone();

        // info!(objective = best.objective(), "Initial solution objective");

        let mut stats = Statistics::new(
            self.collect_objectives,
            self.destroy_operators.len(),
            self.repair_operators.len(),
        );

        let started = Instant::now();
        if self.collect_objectives {
            stats.collect_objective(Duration::ZERO, best.objective());
        }

        loop {
            if stop.done(rng, &best, &curr)? {
                break;
            }

            let (d_idx, r_idx) = select.select(rng, &best, &curr)?;

            // debug!(destroy = d_idx, repair = r_idx, "Selected operators");

            let destroyed = self.destroy_operators[d_idx].destroy(&curr, rng)?;
            let cand = self.repair_operators[r_idx].repair(destroyed, rng)?;

            // let outcome = self.eval_cand(accept, &best, &curr, &cand, rng)?;
            let outcome = self.determine_outcome(accept, &best, &curr, &cand, rng)?;
            if let Some(listener) = self.listener.as_mut() {
                listener.on_outcome(outcome, &cand)?;
            }

            select.update(&cand, d_idx, r_idx, outcome)?;

            match outcome {
                Outcome::Best => {
                    best = cand.clone();
                    curr = cand;
                }
                Outcome::Reject => {}
                Outcome::Better | Outcome::Accept => curr = cand,
            }

            stats.iteration_count += 1;
            if self.collect_objectives {
                stats.collect_objective(started.elapsed(), curr.objective());
            }
            stats.collect_operators(d_idx, r_idx, outcome);
        }
        stats.total_runtime = started.elapsed();

        // info!(
        //     duration = ?stats.total_runtime,
        //     best = best.objective(),
        //     "Finished iterating"
        // );

        Ok((best, stats))
    }

    // fn eval_cand<Accept>(
    //     &mut self,
    //     accept: &mut dyn AcceptanceCriterion<S>,
    //     best: &S,
    //     curr: &S,
    //     cand: &S,
    //     rng: &mut dyn Rng,
    // ) -> Result<Outcome, Box<dyn Error>> {
    //     let outcome = self.determine_outcome(accept, best, curr, cand, rng)?;
    //
    //     if let Some(listener) = self.listener.as_mut() {
    //         listener.on_outcome(outcome, cand)?;
    //     }
    //
    //     Ok(outcome)
    // }

    fn determine_outcome(
        &mut self,
        accept: &mut dyn AcceptanceCriterion<S>,
        best: &S,
        curr: &S,
        cand: &S,
        rng: &mut dyn Rng,
    ) -> Result<Outcome, Box<dyn Error>> {
        let mut outcome = Outcome::Reject;

        if accept.accept(rng, best, curr, cand)? {
            // accept candidate
            outcome = Outcome::Accept;

            if cand.objective() < curr.objective() {
                outcome = Outcome::Better;
            }
        }

        if cand.objective() < best.objective() {
            // candidate is new best
            outcome = Outcome::Best;
            // info!(objective = cand.objective(), "New best solution");
        }

        Ok(outcome)
    }
}
