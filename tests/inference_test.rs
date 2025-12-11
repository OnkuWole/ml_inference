use ml_inference::model::inference::MLModel;

#[tokio::test]
async fn test_model_single_inference() {
    let model = MLModel::new(5, 3);
    let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];

    let output = model.predict(&input).await;

    assert_eq!(output.len(), 3, "Output dimension should be 3");

    // Verify tanh activation bounds
    for (i, &val) in output.iter().enumerate() {
        assert!(
            val >= -1.0 && val <= 1.0,
            "Output {} = {} is out of tanh bounds [-1, 1]",
            i,
            val
        );
    }
}

#[tokio::test]
async fn test_model_batch_inference() {
    let model = MLModel::new(5, 3);
    let batch = vec![
        vec![1.0, 2.0, 3.0, 4.0, 5.0],
        vec![5.0, 4.0, 3.0, 2.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 0.0],
        vec![-1.0, -2.0, -3.0, -4.0, -5.0],
    ];

    let outputs = model.predict_batch(&batch).await;

    assert_eq!(outputs.len(), 4, "Should have 4 outputs for 4 inputs");

    for (i, output) in outputs.iter().enumerate() {
        assert_eq!(
            output.len(),
            3,
            "Output {} should have dimension 3",
            i
        );

        for &val in output {
            assert!(
                val >= -1.0 && val <= 1.0,
                "Output value {} is out of bounds",
                val
            );
        }
    }
}

#[tokio::test]
async fn test_batch_vs_single_consistency() {
    let model = MLModel::new(5, 3);
    let input = vec![2.0, 3.0, 4.0, 5.0, 6.0];

    // Single prediction
    let single_output = model.predict(&input).await;

    // Batch prediction with single element
    let batch_output = model.predict_batch(&vec![input]).await;

    assert_eq!(batch_output.len(), 1);
    assert_eq!(
        single_output, batch_output[0],
        "Single and batch predictions should match"
    );
}

#[tokio::test]
async fn test_zero_input() {
    let model = MLModel::new(5, 3);
    let input = vec![0.0; 5];

    let output = model.predict(&input).await;

    assert_eq!(output.len(), 3);

    // With zero input and tanh activation, output should be near zero
    for &val in &output {
        assert!(
            val.abs() < 0.1,
            "Zero input should produce near-zero output, got {}",
            val
        );
    }
}

#[tokio::test]
async fn test_large_batch() {
    let model = MLModel::new(5, 3);
    let batch_size = 32;
    let batch: Vec<Vec<f32>> = (0..batch_size)
        .map(|i| vec![i as f32; 5])
        .collect();

    let outputs = model.predict_batch(&batch).await;

    assert_eq!(outputs.len(), batch_size);

    for output in outputs {
        assert_eq!(output.len(), 3);
    }
}

#[tokio::test]
async fn test_inference_latency() {
    use std::time::Instant;

    let model = MLModel::new(5, 3);
    let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];

    let start = Instant::now();
    let _output = model.predict(&input).await;
    let duration = start.elapsed();

    // Should simulate at least 20ms latency
    assert!(
        duration.as_millis() >= 15,
        "Inference should take at least 15ms, took {:?}",
        duration
    );
}

