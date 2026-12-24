use ndarray::{Array2, array};

fn heaviside(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { 1.0 }
}

fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let z = x.exp();
        z / (1.0 + z)
    }
}

fn tanh(x: f64) -> f64 {
    x.tanh()
}

fn relu(x: f64) -> f64 {
    x.max(0.0)
}

fn leaky_relu(x: f64) -> f64 {
    if x < 0.0 { 0.01 * x } else { x }
}

fn softmax(scores: &[f64]) -> Vec<f64> {
    let Some(max) = scores.iter().copied().reduce(f64::max) else {
        return Vec::new();
    };
    let mut weights: Vec<_> = scores.iter().map(|&x| (x - max).exp()).collect();
    let sum: f64 = weights.iter().sum();
    for weight in &mut weights {
        *weight /= sum;
    }
    weights
}

fn output_probabilities(hidden: &Array2<f64>, weights: &Array2<f64>) -> Vec<Vec<f64>> {
    let scores = hidden.mapv(relu).dot(weights);
    scores
        .rows()
        .into_iter()
        .map(|row| softmax(&row.to_vec()))
        .collect()
}

fn main() {
    let inputs = array![-2.0, -1.0, 0.0, 1.0, 2.0];
    println!("inputs:     {inputs}");
    println!("step:       {}", inputs.mapv(heaviside));
    println!("sigmoid:    {:.3}", inputs.mapv(sigmoid));
    println!("tanh:       {:.3}", inputs.mapv(tanh));
    println!("ReLU:       {}", inputs.mapv(relu));
    println!("leaky ReLU: {}", inputs.mapv(leaky_relu));
    println!("softmax:    {:.3?}", softmax(&inputs.to_vec()));

    let hidden = array![[2.0, -1.0], [-3.0, 1.0]];
    let weights = array![[1.0, 0.5, 0.0], [0.0, 1.0, 2.0]];
    for (example, probabilities) in output_probabilities(&hidden, &weights).iter().enumerate() {
        println!("example {example}: {probabilities:.3?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn scalar_activations() {
        let inputs = [-1.0, 0.0, 1.0];
        assert_eq!(inputs.map(heaviside), [0.0, 1.0, 1.0]);
        assert_eq!(inputs.map(relu), [0.0, 0.0, 1.0]);
        assert_eq!(relu(f64::NAN), 0.0);
        assert_eq!(inputs.map(leaky_relu), [-0.01, 0.0, 1.0]);
        assert_abs_diff_eq!(tanh(-1.0), -0.761594155956, epsilon = 1e-12);
        assert_eq!(tanh(0.0), 0.0);
        assert_abs_diff_eq!(tanh(1.0), 0.761594155956, epsilon = 1e-12);
    }

    #[test]
    fn sigmoid_handles_both_signs() {
        assert_abs_diff_eq!(sigmoid(-1.0), 0.26894142137, epsilon = 1e-12);
        assert_eq!(sigmoid(0.0), 0.5);
        assert_abs_diff_eq!(sigmoid(1.0), 0.73105857863, epsilon = 1e-12);
        assert!(sigmoid(-710.0) > 0.0);
        assert_eq!(sigmoid(-1000.0), 0.0);
        assert_eq!(sigmoid(1000.0), 1.0);
    }

    #[test]
    fn softmax_is_shift_invariant() {
        assert!(softmax(&[]).is_empty());
        let probabilities = softmax(&[1000.0, 1001.0, 1002.0]);
        assert_eq!(probabilities.len(), 3);
        assert!(probabilities.iter().all(|p| p.is_finite()));
        assert_abs_diff_eq!(probabilities.iter().sum::<f64>(), 1.0, epsilon = 1e-12);
        for (p, expected) in probabilities.into_iter().zip(softmax(&[0.0, 1.0, 2.0])) {
            assert_abs_diff_eq!(p, expected, epsilon = 1e-12);
        }
    }

    #[test]
    fn each_row_is_normalized_independently() {
        let hidden = array![[2.0, -1.0], [-3.0, 1.0]];
        let weights = array![[1.0, 0.5, 0.0], [0.0, 1.0, 2.0]];
        let rows = output_probabilities(&hidden, &weights);
        assert_eq!(rows.len(), 2);
        for row in &rows {
            assert_eq!(row.len(), 3);
            assert_abs_diff_eq!(row.iter().sum::<f64>(), 1.0, epsilon = 1e-12);
        }
        assert_abs_diff_eq!(rows[0][0], 0.665240955775, epsilon = 1e-12);
        assert_abs_diff_eq!(rows[1][0], 0.09003057317, epsilon = 1e-12);
    }
}
