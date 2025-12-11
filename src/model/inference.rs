use tracing::debug;

/// A dummy ML model that simulates inference
#[derive(Debug)]
pub struct MLModel {
    pub input_dim: usize,
    pub output_dim: usize,
    weights: Vec<Vec<f32>>,
}

impl MLModel {
    /// Create a new ML model with specified dimensions
    pub fn new(input_dim: usize, output_dim: usize) -> Self {
        // Initialize with dummy weights
        let weights = (0..output_dim)
            .map(|i| {
                (0..input_dim)
                    .map(|j| ((i + j) as f32) * 0.1)
                    .collect()
            })
            .collect();

        Self {
            input_dim,
            output_dim,
            weights,
        }
    }

    /// Perform inference on a single input
    pub async fn predict(&self, input: &[f32]) -> Vec<f32> {
        debug!("Running single prediction");

        // Simulate inference latency
        tokio::time::sleep(tokio::time::Duration::from_millis(20)).await;

        self.compute(input)
    }

    /// Perform batched inference on multiple inputs
    pub async fn predict_batch(&self, inputs: &[Vec<f32>]) -> Vec<Vec<f32>> {
        debug!("Running batch prediction with {} samples", inputs.len());

        // Simulate batched inference latency (more efficient than individual)
        let latency_ms = 30 + (inputs.len() as u64 * 5);
        tokio::time::sleep(tokio::time::Duration::from_millis(latency_ms)).await;

        inputs.iter().map(|input| self.compute(input)).collect()
    }

    /// Internal computation method (matrix multiplication simulation)
    fn compute(&self, input: &[f32]) -> Vec<f32> {
        self.weights
            .iter()
            .map(|weight_row| {
                weight_row
                    .iter()
                    .zip(input.iter())
                    .map(|(w, x)| w * x)
                    .sum::<f32>()
                    .tanh() // Simple activation
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_single_prediction() {
        let model = MLModel::new(5, 3);
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let output = model.predict(&input).await;

        assert_eq!(output.len(), 3);
        // Check that output is in reasonable range for tanh
        for val in output {
            assert!(val >= -1.0 && val <= 1.0);
        }
    }

    #[tokio::test]
    async fn test_batch_prediction() {
        let model = MLModel::new(5, 3);
        let inputs = vec![
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
            vec![5.0, 4.0, 3.0, 2.0, 1.0],
            vec![2.0, 2.0, 2.0, 2.0, 2.0],
        ];
        let outputs = model.predict_batch(&inputs).await;

        assert_eq!(outputs.len(), 3);
        for output in outputs {
            assert_eq!(output.len(), 3);
        }
    }
}

