// Sigma notation is a concise way to represent the sum of a sequence of terms.
// In this example, we will use sigma notation to calculate the weighted sum of a list of numbers.
fn sigma_notation(xs: &[f64], ws: &[f64]) -> f64 {
    if xs.len() != ws.len() {
        panic!("The lengths of xs and ws must be the same!");
    }

    let mut sum = 0.0;
    for i in 0..xs.len() {
        sum += xs[i] * ws[i];
    }

    println!("The weighted sum is: {}", sum);
    sum
}

// A perceptron is a simple algorithm used in machine learning for binary classification.
fn perceptron(xs: &[f64], ws: &[f64], b: f64) -> f64 {
    // In a perceptron, we calculate the weighted sum of the inputs and weights, add a bias term, 
    // and then apply an activation function (in this case, a step function).
    let weighted_sum = sigma_notation(xs, ws) + b;
    if weighted_sum > 0.0 {
        1.0
    } else {
        0.0
    }
}

fn main() {
    let xs = [1.0, 2.0, 3.0];
    let ws = [0.1, 0.2, 0.3];
    let b = -0.5;

    let weighted_sum = sigma_notation(&xs, &ws);
    println!("Weighted sum: {}", weighted_sum);

    let output = perceptron(&xs, &ws, b);
    println!("Perceptron output: {}", output);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sigma_notation() {
        // Test case: Calculate the weighted sum of the numbers 1.0, 2.0, and 3.0 with 
        // weights 0.1, 0.2, and 0.3.

        // The expected result is:
        // 1.0 * 0.1 + 2.0 * 0.2 + 3.0 * 0.3 = 0.1 + 0.4 + 0.9 = 1.4
        let xs = [1.0, 2.0, 3.0];
        let ws = [0.1, 0.2, 0.3];
        let result = sigma_notation(&xs, &ws);
        assert_eq!(result, 1.4);
    }

    #[test]
    fn test_perceptron() {
        // Test case: Calculate the output of a perceptron with inputs 1.0, 2.0, and 3.0,
        // weights 0.1, 0.2, and 0.3, and bias -0.5.
        // 1.0 * 0.1 + 2.0 * 0.2 + 3.0 * 0.3 - 0.5 = 1.4 - 0.5 = 0.9
        // Since 0.9 > 0, the output should be 1.0
        let xs = [1.0, 2.0, 3.0];
        let ws = [0.1, 0.2, 0.3];
        let b = -0.5;
        let result = perceptron(&xs, &ws, b);
        assert_eq!(result, 1.0);
    }
}