use rand::Rng;
use std::f64;

pub mod helpers {
    use std::collections::HashMap;
    use std::hash::Hash;

    /// Computes empirical entropy (in bits) from a list of sampled values of any type.
    pub fn empirical_entropy<T>(samples: &[T]) -> f64
    where
        T: Eq + Hash,
    {
        let mut counts: HashMap<&T, f64> = HashMap::new();
        let num_outcomes = samples.len();
        for sample in samples {
            counts
                .entry(sample)
                .and_modify(|counter| *counter += 1.0)
                .or_insert(0.0);
        }
        let frequencies: Vec<f64> = counts.values().map(|&c| c / num_outcomes as f64).collect();
        println!("freqs:{:?}", frequencies);
        entropy(&frequencies)
    }
    /// Calculates Shannon entropy (in bits) for a probability vector.
    pub fn entropy(probabilities: &[f64]) -> f64 {
        probabilities
            .iter()
            .filter(|&&p| p > 0.0)
            .map(|&p| -p * p.log2())
            .sum()
    }

    /// Computes the exponential probability distribution for a given lambda.
    /// TODO: find a better distribution than the exponential distribution
    pub fn compute_probabilities(num_outcomes: usize, lambda: f64) -> Vec<f64> {
        let unnormalized: Vec<f64> = (1..=num_outcomes)
            .map(|i| (-lambda * i as f64).exp())
            .collect();
        let sum: f64 = unnormalized.iter().sum();
        unnormalized.iter().map(|x| x / sum).collect()
    }
    /// Finds the lambda parameter such that the resulting probability vector has the target entropy.
    pub fn find_lambda(
        num_outcomes: usize,
        target_entropy_bits: f64,
        tolerance: f64,
        max_iterations: usize,
    ) -> f64 {
        let mut low = 0.0;
        let mut high = 10.0;

        while entropy(&compute_probabilities(num_outcomes, high)) > target_entropy_bits {
            high *= 2.0;
            if high > 1e6 {
                panic!("Cannot bracket target entropy; try a different family or check H range.");
            }
        }

        for _ in 0..max_iterations {
            let mid = 0.5 * (low + high);
            let entropy_mid = entropy(&compute_probabilities(num_outcomes, mid));
            if (entropy_mid - target_entropy_bits).abs() < tolerance {
                return mid;
            }
            if entropy_mid > target_entropy_bits {
                low = mid;
            } else {
                high = mid;
            }
        }
        0.5 * (low + high)
    }
    /// Builds alias sampling tables for efficient categorical sampling.
    pub fn build_alias_table(probabilities: &[f64]) -> (Vec<usize>, Vec<f64>) {
        let num_outcomes = probabilities.len();
        let mut alias_probs = vec![0.0; num_outcomes];
        let mut alias = vec![0; num_outcomes];

        let mut scaled: Vec<f64> = probabilities
            .iter()
            .map(|&p| p * num_outcomes as f64)
            .collect();
        let mut small = vec![];
        let mut large = vec![];

        for (i, &val) in scaled.iter().enumerate() {
            if val < 1.0 {
                small.push(i);
            } else {
                large.push(i);
            }
        }

        while let (Some(small_idx), Some(large_idx)) = (small.pop(), large.pop()) {
            alias_probs[small_idx] = scaled[small_idx];
            alias[small_idx] = large_idx;
            scaled[large_idx] = scaled[large_idx] + scaled[small_idx] - 1.0;
            if scaled[large_idx] < 1.0 {
                small.push(large_idx);
            } else {
                large.push(large_idx);
            }
        }

        for &remaining in large.iter().chain(small.iter()) {
            alias_probs[remaining] = 1.0;
        }

        (alias, alias_probs)
    }
}

#[derive(Debug)]
pub struct EntropyRNG {
    num_outcomes: usize,
    probabilities: Vec<f64>,
    alias_indices: Vec<usize>,
    alias_probs: Vec<f64>,
}

impl EntropyRNG {
    /// Creates a new EntropyRNG with the given number of outcomes and target entropy (in bits).
    pub fn new(num_outcomes: usize, target_entropy_bits: f64) -> Self {
        let lambda = helpers::find_lambda(num_outcomes, target_entropy_bits, 1e-6, 100);
        let probabilities = helpers::compute_probabilities(num_outcomes, lambda);
        let (alias_indices, alias_probs) = helpers::build_alias_table(&probabilities);

        EntropyRNG {
            num_outcomes,
            probabilities,
            alias_indices,
            alias_probs,
        }
    }

    /// Draws a single sample using the alias method.
    pub fn draw(&self) -> usize {
        let mut rng = rand::rng();
        let column = rng.random_range(0..self.num_outcomes);
        if rng.random::<f64>() < self.alias_probs[column] {
            column + 1
        } else {
            self.alias_indices[column] + 1
        }
    }

    /// Returns the theoretical entropy of the initialized distribution.
    pub fn theoretical_entropy(&self) -> f64 {
        helpers::entropy(&self.probabilities)
    }

    /// Returns a reference to the internal probability vector.
    pub fn get_probabilities(&self) -> &[f64] {
        &self.probabilities
    }
}

pub struct EntropyDraw<T> {
    rng: EntropyRNG,
    values: Vec<T>,
}

impl<T> EntropyDraw<T> {
    pub fn new(target_entropy_bits: f64, values: Vec<T>) -> Self {
        let num_outcomes = values.len();
        println!("{} num outcomes", num_outcomes);

        EntropyDraw {
            rng: EntropyRNG::new(num_outcomes, target_entropy_bits),
            values,
        }
    }

    pub fn draw(&self) -> &T {
        let index = self.rng.draw();
        &self.values[index - 1]
    }
}
