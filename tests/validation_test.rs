use ml_inference::validation::schema::{InputValidator, ValidationError};

#[test]
fn test_valid_input_passes() {
    let validator = InputValidator::new();
    let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];

    let result = validator.validate(&input);
    assert!(result.is_ok(), "Valid input should pass validation");
}

#[test]
fn test_wrong_length_rejected() {
    let validator = InputValidator::new();

    // Too short
    let input_short = vec![1.0, 2.0];
    let result = validator.validate(&input_short);
    assert!(result.is_err());
    match result.unwrap_err() {
        ValidationError::InvalidLength { expected, actual } => {
            assert_eq!(expected, 5);
            assert_eq!(actual, 2);
        }
        _ => panic!("Expected InvalidLength error"),
    }

    // Too long
    let input_long = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
    let result = validator.validate(&input_long);
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err(),
        ValidationError::InvalidLength { .. }
    ));
}

#[test]
fn test_value_too_large_rejected() {
    let validator = InputValidator::new();
    let input = vec![1.0, 2.0, 150.0, 4.0, 5.0]; // 150.0 exceeds 100.0

    let result = validator.validate(&input);
    assert!(result.is_err());
    match result.unwrap_err() {
        ValidationError::ValueOutOfRange {
            index,
            value,
            min: _,
            max,
        } => {
            assert_eq!(index, 2);
            assert_eq!(value, 150.0);
            assert_eq!(max, 100.0);
        }
        _ => panic!("Expected ValueOutOfRange error"),
    }
}

#[test]
fn test_value_too_small_rejected() {
    let validator = InputValidator::new();
    let input = vec![1.0, -150.0, 3.0, 4.0, 5.0]; // -150.0 below -100.0

    let result = validator.validate(&input);
    assert!(result.is_err());
    match result.unwrap_err() {
        ValidationError::ValueOutOfRange {
            index,
            value,
            min,
            max: _,
        } => {
            assert_eq!(index, 1);
            assert_eq!(value, -150.0);
            assert_eq!(min, -100.0);
        }
        _ => panic!("Expected ValueOutOfRange error"),
    }
}

#[test]
fn test_nan_rejected() {
    let validator = InputValidator::new();
    let input = vec![1.0, 2.0, f32::NAN, 4.0, 5.0];

    let result = validator.validate(&input);
    assert!(result.is_err());
    match result.unwrap_err() {
        ValidationError::ContainsNaN(index) => {
            assert_eq!(index, 2);
        }
        _ => panic!("Expected ContainsNaN error"),
    }
}

#[test]
fn test_infinity_rejected() {
    let validator = InputValidator::new();

    // Positive infinity
    let input_pos = vec![1.0, 2.0, 3.0, f32::INFINITY, 5.0];
    let result = validator.validate(&input_pos);
    assert!(result.is_err());
    match result.unwrap_err() {
        ValidationError::ContainsInfinity(index) => {
            assert_eq!(index, 3);
        }
        _ => panic!("Expected ContainsInfinity error"),
    }

    // Negative infinity
    let input_neg = vec![f32::NEG_INFINITY, 2.0, 3.0, 4.0, 5.0];
    let result = validator.validate(&input_neg);
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err(),
        ValidationError::ContainsInfinity(_)
    ));
}

#[test]
fn test_custom_validator_constraints() {
    let validator = InputValidator::with_constraints(3, 0.0, 10.0);

    // Valid input
    let valid = vec![0.0, 5.0, 10.0];
    assert!(validator.validate(&valid).is_ok());

    // Invalid length
    let wrong_len = vec![1.0, 2.0];
    assert!(validator.validate(&wrong_len).is_err());

    // Out of range
    let too_large = vec![1.0, 2.0, 15.0];
    assert!(validator.validate(&too_large).is_err());

    let too_small = vec![-1.0, 2.0, 3.0];
    assert!(validator.validate(&too_small).is_err());
}

#[test]
fn test_boundary_values() {
    let validator = InputValidator::new();

    // Exactly at min boundary
    let at_min = vec![-100.0, 0.0, 0.0, 0.0, 0.0];
    assert!(validator.validate(&at_min).is_ok());

    // Exactly at max boundary
    let at_max = vec![100.0, 0.0, 0.0, 0.0, 0.0];
    assert!(validator.validate(&at_max).is_ok());

    // Just below min
    let below_min = vec![-100.1, 0.0, 0.0, 0.0, 0.0];
    assert!(validator.validate(&below_min).is_err());

    // Just above max
    let above_max = vec![100.1, 0.0, 0.0, 0.0, 0.0];
    assert!(validator.validate(&above_max).is_err());
}

#[test]
fn test_negative_values_within_range() {
    let validator = InputValidator::new();
    let input = vec![-50.0, -25.0, 0.0, 25.0, 50.0];

    let result = validator.validate(&input);
    assert!(
        result.is_ok(),
        "Negative values within range should be valid"
    );
}

#[test]
fn test_default_validator() {
    let validator = InputValidator::default();
    let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];

    assert!(validator.validate(&input).is_ok());
}

