use crate::math::weighted_random_index;
use crate::{OperatorSelectionScheme, Outcome, State};
use rand_core::Rng;
use std::error::Error;

pub struct RouletteWheel {
    scores: [f64; 4],
    decay: f64,
    num_destroy: usize,
    num_repair: usize,
    op_coupling: Option<Vec<Vec<bool>>>,
    d_weights: Vec<f64>,
    r_weights: Vec<f64>,
    coupled_r_indices: Option<Vec<usize>>,
    coupled_r_weights: Option<Vec<f64>>,
}

impl RouletteWheel {
    pub fn new(
        scores: [f64; 4],
        decay: f64,
        num_destroy: usize,
        num_repair: usize,
        op_coupling: Option<Vec<Vec<bool>>>,
    ) -> Result<Self, Box<dyn Error>> {
        let has_coupling = op_coupling.is_some();
        let scheme = Self {
            scores,
            decay,
            num_destroy,
            num_repair,
            op_coupling,
            d_weights: vec![1.0; num_destroy],
            r_weights: vec![1.0; num_repair],
            coupled_r_indices: has_coupling.then(|| Vec::with_capacity(num_repair)),
            coupled_r_weights: has_coupling.then(|| Vec::with_capacity(num_repair)),
        };
        scheme.validate()?;
        Ok(scheme)
    }

    fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.scores.iter().any(|&score| score < 0.0) {
            return Err("negative scores are not understood".into());
        }

        if !(0.0..=1.0).contains(&self.decay) {
            return Err("decay outside [0, 1] not understood".into());
        }

        if let Some(coupling) = &self.op_coupling {
            if coupling.is_empty() {
                return Err(format!(
                    "coupling matrix of shape (0, 0), expected ({}, {})",
                    self.num_destroy, self.num_repair
                )
                .into());
            }

            let rows = coupling.len();
            let cols = coupling[0].len();

            for (i, row) in coupling.iter().enumerate() {
                if row.len() != cols {
                    return Err(format!(
                        "the number of columns in row {} does not match the expected {}",
                        i, cols
                    )
                    .into());
                }
            }

            if rows != self.num_destroy || cols != self.num_repair {
                return Err(format!(
                    "coupling matrix of shape ({}, {}), expected ({}, {})",
                    rows, cols, self.num_destroy, self.num_repair
                )
                .into());
            }

            for (i, row) in coupling.iter().enumerate() {
                if !row.iter().any(|&value| value) {
                    return Err(
                        format!("destroy operator {} has no coupled repair operators", i).into(),
                    );
                }
            }
        }

        Ok(())
    }
}

impl<S: State> OperatorSelectionScheme<S> for RouletteWheel {
    fn select(
        &mut self,
        rng: &mut dyn Rng,
        _best: &S,
        _current: &S,
    ) -> Result<(usize, usize), Box<dyn Error>> {
        let d_idx = weighted_random_index(rng, &self.d_weights);

        if let (Some(coupling), Some(coupled_r_indices), Some(coupled_r_weights)) = (
            &self.op_coupling,
            &mut self.coupled_r_indices,
            &mut self.coupled_r_weights,
        ) {
            coupled_r_indices.clear();
            coupled_r_weights.clear();

            for (i, &is_coupled) in coupling[d_idx].iter().enumerate() {
                if is_coupled {
                    coupled_r_indices.push(i);
                    coupled_r_weights.push(self.r_weights[i]);
                }
            }

            let r_idx = coupled_r_indices[weighted_random_index(rng, &coupled_r_weights)];

            Ok((d_idx, r_idx))
        } else {
            let r_idx = weighted_random_index(rng, &self.r_weights);

            Ok((d_idx, r_idx))
        }
    }

    fn update(
        &mut self,
        _candidate: &S,
        delete_op_indx: usize,
        repair_op_indx: usize,
        outcome: Outcome,
    ) -> Result<(usize, usize), Box<dyn Error>> {
        let score = self.scores[outcome as usize];

        self.d_weights[delete_op_indx] *= self.decay;
        self.d_weights[delete_op_indx] += (1.0 - self.decay) * score;

        self.r_weights[repair_op_indx] *= self.decay;
        self.r_weights[repair_op_indx] += (1.0 - self.decay) * score;

        Ok((delete_op_indx, repair_op_indx))
    }
}
