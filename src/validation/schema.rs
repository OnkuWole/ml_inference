use thiserror::Error;

/// Validation errors
#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Input length must be exactly {expected}, got {actual}")]
    InvalidLength { expected: usize, actual: usize },

    #[error("Input value {value} at index {index} is out of range [{min}, {max}]")]
    ValueOutOfRange {
        index: usize,
        value: f32,
        min: f32,
        max: f32,
    },

    #[error("Input contains NaN at index {0}")]
    ContainsNaN(usize),

    #[error("Input contains Infinity at index {0}")]
    ContainsInfinity(usize),
}

/// Input validator for prediction requests
pub struct InputValidator {
    expected_length: usize,
    min_value: f32,
    max_value: f32,
}

impl InputValidator {
    /// Create a new validator with default constraints
    pub fn new() -> Self {
        Self {
            expected_length: 5,
            min_value: -100.0,
            max_value: 100.0,
        }
    }

    /// Create a validator with custom constraints
    pub fn with_constraints(expected_length: usize, min_value: f32, max_value: f32) -> Self {
        Self {
            expected_length,
            min_value,
            max_value,
        }
    }

    /// Validate input data
    pub fn validate(&self, input: &[f32]) -> Result<(), ValidationError> {
        // Check length
        if input.len() != self.expected_length {
            return Err(ValidationError::InvalidLength {
                expected: self.expected_length,
                actual: input.len(),
            });
        }

        // Check each value
        for (index, &value) in input.iter().enumerate() {
            // Check for NaN
            if value.is_nan() {
                return Err(ValidationError::ContainsNaN(index));
            }

            // Check for Infinity
            if value.is_infinite() {
                return Err(ValidationError::ContainsInfinity(index));
            }

            // Check range
            if value < self.min_value || value > self.max_value {
                return Err(ValidationError::ValueOutOfRange {
                    index,
                    value,
                    min: self.min_value,
                    max: self.max_value,
                });
            }
        }

        Ok(())
    }
}

impl Default for InputValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_input() {
        let validator = InputValidator::new();
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        assert!(validator.validate(&input).is_ok());
    }

    #[test]
    fn test_invalid_length() {
        let validator = InputValidator::new();
        let input = vec![1.0, 2.0, 3.0];
        let result = validator.validate(&input);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::InvalidLength { .. }
        ));
    }

    #[test]
    fn test_value_out_of_range() {
        let validator = InputValidator::new();
        let input = vec![1.0, 2.0, 3.0, 4.0, 200.0]; // 200.0 exceeds max
        let result = validator.validate(&input);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::ValueOutOfRange { .. }
        ));
    }

    #[test]
    fn test_nan_input() {
        let validator = InputValidator::new();
        let input = vec![1.0, 2.0, f32::NAN, 4.0, 5.0];
        let result = validator.validate(&input);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::ContainsNaN(_)
        ));
    }

    #[test]
    fn test_infinity_input() {
        let validator = InputValidator::new();
        let input = vec![1.0, 2.0, f32::INFINITY, 4.0, 5.0];
        let result = validator.validate(&input);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::ContainsInfinity(_)
        ));
    }

    #[test]
    fn test_custom_constraints() {
        let validator = InputValidator::with_constraints(3, 0.0, 10.0);
        let valid_input = vec![1.0, 5.0, 9.0];
        assert!(validator.validate(&valid_input).is_ok());

        let invalid_input = vec![1.0, 5.0, 15.0]; // 15.0 exceeds max
        assert!(validator.validate(&invalid_input).is_err());
    }

    #[test]
    fn test_negative_values() {
        let validator = InputValidator::new();
        let input = vec![-10.0, -5.0, 0.0, 5.0, 10.0];
        assert!(validator.validate(&input).is_ok());
    }
}

