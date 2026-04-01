// Vector Magnitude Calculator
// This program calculates the magnitude of a vector given its x and y components.
fn vector_magnitude(x: f64, y: f64) -> f64 {
    // The magnitude of a vector is calculated using the formula:
    // magnitude = sqrt(x^2 + y^2)
    (x * x + y * y).sqrt()
}

// Combine the vectors to get the total distance traveled.
fn combined_vectors(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let v1 = vector_magnitude(x1, y1);
    let v2 = vector_magnitude(x2, y2);
    v1 + v2
}

// Add 1D vectors together.
fn vector_addition(v1:&[f64], v2:&[f64]) -> Vec<f64> {
    // Iterate through both vectors simultaneously, adding corresponding elements together.
    v1.iter().zip(v2.iter()).map(|(x, y)| x + y).collect()
}

// Subtract 1D vectors from each other.
fn vector_subtraction(v1:&[f64], v2:&[f64]) -> Vec<f64> {
    // Iterate through both vectors simultaneously, subtracting corresponding elements.
    v1.iter().zip(v2.iter()).map(|(x, y)| x - y).collect()
}

// Multiply a vector by a scalar value.
fn scalar_multiplication(scalar: f64, vector: &[f64]) -> Vec<f64> {
    // Multiply each element of the vector by the scalar value.
    vector.iter().map(|x| scalar * x).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_magnitude() {
        // Test case: Calculate the magnitude of the vector (3.0, 4.0).
        // The expected result is:
        // 3.0^2 + 4.0^2 = 9.0 + 16.0 = 25.0
        // magnitude = sqrt(25.0) = 5.0
        assert_eq!(vector_magnitude(3.0, 4.0), 5.0);
    }

    #[test]
    fn test_combined_vectors() {
        // Test case: Calculate the combined magnitude of two vectors (3.0, 4.0) and (1.0, 2.0).
        // The expected result is:
        // magnitude of vector 1 = sqrt(3.0^2 + 4.0^2) = 5.0
        // magnitude of vector 2 = sqrt(1.0^2 + 2.0^2) = sqrt(5.0) ≈ 2.23606797749979
        // combined magnitude = 5.0 + 2.23606797749979 ≈ 7.23606797749979
        // 4.0^2 + 3.0^2 = 16.0 + 9.0 = 25.0
        // magnitude of vector 1 = sqrt(25.0) = 5.0
        // 2.0^2 + 6.0^2 = 4.0 + 36.0 = 40.0
        // magnitude of vector 2 = sqrt(40.0) ≈ 6.32455532033676
        // combined magnitude = 5.0 + 6.32455532033676 ≈ 11.32455532033676
        assert_eq!(combined_vectors(4.0, 3.0, 2.0, 6.0), 11.32455532033676);
    }

    #[test]
    fn test_vector_addition() {
        // Test case: Add the vectors [4.0, 3.0] and [2.0, 6.0].
        // The expected result is: [6.0, 9.0]
        assert_eq!(vector_addition(&[4.0, 3.0], &[2.0, 6.0]), vec![6.0, 9.0]);
    }

    #[test]
    fn test_vector_subtraction() {
        // Test case: Subtract the vectors [2.0, 6.0] from [4.0, 3.0].
        // The expected result is: [2.0, -3.0]
        assert_eq!(vector_subtraction(&[4.0, 3.0], &[2.0, 6.0]), vec![2.0, -3.0]);
    }

    #[test]
    fn test_scalar_multiplication() {
        // Test case: Multiply the vector [4.0, 3.0] by the scalar 5.0.
        // The expected result is: [20.0, 15.0]
        // What this does is take the same [4.0, 3.0] vector and just multiplies it 5 times in the same direction.
        assert_eq!(scalar_multiplication(5.0, &[4.0, 3.0]), vec![20.0, 15.0]);
    }
}


