use rand::RngExt;
use rand_core::Rng;

pub(crate) fn weighted_random_index(rng: &mut dyn Rng, weights: &[f64]) -> usize {
    assert!(!weights.is_empty(), "invalid weights");

    if weights.len() == 1 {
        return 0;
    }

    let sum: f64 = weights.iter().sum();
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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn simple() {
        let mut r = StdRng::seed_from_u64(1);

        let tests: Vec<(Vec<f64>, usize)> = vec![
            (vec![1.0], 0),           // one element
            (vec![0.0, 1.0], 1),      // only the second weight is non-zero
            (vec![5.0, 0.0, 0.0], 0), // only the first
            (vec![0.0, 0.0, 3.0], 2), // only the third
        ];

        for (weights, want) in tests {
            let got = weighted_random_index(&mut r, &weights);
            assert_eq!(
                got, want,
                "weights={:?}: got {}, want {}",
                weights, got, want
            );
        }
    }

    #[test]
    fn distribution() {
        let mut r = StdRng::seed_from_u64(1);

        let weights = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let total = 100_000;
        let mut counts = vec![0usize; weights.len()];

        for _ in 0..total {
            let idx = weighted_random_index(&mut r, &weights);
            counts[idx] += 1;
        }

        // Check that the frequencies roughly match the weight fractions
        let sum: f64 = weights.iter().sum();
        for (i, w) in weights.iter().enumerate() {
            let expected = (w / sum) * total as f64;
            let got = counts[i] as f64;
            assert!(
                ((got - expected) / expected).abs() <= 0.05, // allow 5% error
                "index {}: got {}, expected ~{}",
                i,
                got,
                expected
            );
        }
    }
}
