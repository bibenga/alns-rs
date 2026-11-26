use rand::{Rng, RngExt};

pub(crate) fn weighted_random_index(rng: &mut dyn Rng, weights: &[f64]) -> usize {
    assert!(!weights.is_empty(), "invalid weights");

    if weights.len() == 1 {
        return 0;
    }

    let sum = sum(weights);
    let mut value = rng.random::<f64>() * sum;

    for (i, weight) in weights.iter().enumerate() {
        value -= weight;
        if value <= 0.0 {
            return i;
        }
    }

    // We will only be here when errors accumulate.
    weights.len() - 1
}

pub(crate) fn sum(weights: &[f64]) -> f64 {
    weights.iter().sum()
}
