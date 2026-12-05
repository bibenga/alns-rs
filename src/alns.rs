use crate::{
    AcceptanceCriterion, DestroyOperator, Listener, OperatorSelectionScheme, Outcome,
    RepairOperator, State, Statistics, StoppingCriterion,
};
use rand_core::Rng;
use std::error::Error;
use std::time::{Duration, Instant};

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
    pub fn set_objective_collecting(&mut self, collect_objectives: bool) {
        self.collect_objectives = collect_objectives;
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

            stats.inc_iteration_count();
            if self.collect_objectives {
                stats.collect_objective(started.elapsed(), curr.objective());
            }
            stats.collect_operators(d_idx, r_idx, outcome);
        }
        stats.set_total_runtime(started.elapsed());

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
