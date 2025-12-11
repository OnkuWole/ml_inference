use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tracing::{debug, error, info, warn};

use crate::model::inference::MLModel;
use crate::monitor::metrics;

use super::message::{InferenceMessage, InferenceResult};

/// Worker that processes inference requests in batches
pub struct InferenceWorker {
    receiver: mpsc::Receiver<InferenceMessage>,
    model: Arc<MLModel>,
    result_store: Arc<dashmap::DashMap<uuid::Uuid, InferenceResult>>,
    max_batch_size: usize,
    batch_timeout_ms: u64,
}

impl InferenceWorker {
    pub fn new(
        receiver: mpsc::Receiver<InferenceMessage>,
        model: Arc<MLModel>,
        result_store: Arc<dashmap::DashMap<uuid::Uuid, InferenceResult>>,
        max_batch_size: usize,
        batch_timeout_ms: u64,
    ) -> Self {
        Self {
            receiver,
            model,
            result_store,
            max_batch_size,
            batch_timeout_ms,
        }
    }

    /// Run the worker loop
    pub async fn run(mut self) {
        info!("Inference worker started");

        loop {
            let batch = self.collect_batch().await;

            if batch.is_empty() {
                // Channel closed and no more messages
                info!("Inference worker shutting down");
                break;
            }

            self.process_batch(batch).await;
        }
    }

    /// Collect a batch of messages from the queue
    async fn collect_batch(&mut self) -> Vec<InferenceMessage> {
        let mut batch = Vec::with_capacity(self.max_batch_size);

        // Try to receive first message with timeout
        match timeout(
            Duration::from_millis(self.batch_timeout_ms),
            self.receiver.recv(),
        )
        .await
        {
            Ok(Some(msg)) => {
                batch.push(msg);
            }
            Ok(None) => {
                // Channel closed
                return batch;
            }
            Err(_) => {
                // Timeout with no messages
                return batch;
            }
        }

        // Try to collect more messages up to max batch size
        // Use try_recv for non-blocking collection
        while batch.len() < self.max_batch_size {
            match self.receiver.try_recv() {
                Ok(msg) => {
                    batch.push(msg);
                }
                Err(mpsc::error::TryRecvError::Empty) => {
                    // No more messages available right now
                    break;
                }
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    // Channel closed
                    break;
                }
            }
        }

        debug!("Collected batch of {} messages", batch.len());
        batch
    }

    /// Process a batch of inference requests
    async fn process_batch(&self, batch: Vec<InferenceMessage>) {
        let batch_size = batch.len();
        info!("Processing batch of {} requests", batch_size);

        // Update metrics
        metrics::record_batch_size(batch_size);
        metrics::decrement_queue_depth(batch_size);

        // Extract inputs and track request IDs
        let inputs: Vec<Vec<f32>> = batch.iter().map(|msg| msg.input.clone()).collect();
        let request_ids: Vec<uuid::Uuid> = batch.iter().map(|msg| msg.request_id).collect();

        // Perform batched inference
        let start = std::time::Instant::now();
        let results = match self.model.predict_batch(&inputs).await {
            outputs => outputs,
        };
        let duration = start.elapsed();

        // Record inference latency
        metrics::record_inference_latency(duration.as_secs_f64());

        info!(
            "Batch inference completed in {:?} ({:.2}ms per sample)",
            duration,
            duration.as_millis() as f64 / batch_size as f64
        );

        // Store results
        for (request_id, output) in request_ids.iter().zip(results.iter()) {
            let result = InferenceResult::completed(*request_id, output.clone());
            self.result_store.insert(*request_id, result);
            debug!("Stored result for request {}", request_id);
        }

        metrics::increment_completed_requests(batch_size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_batch_collection() {
        let model = Arc::new(MLModel::new(5, 3));
        let result_store = Arc::new(dashmap::DashMap::new());
        let (tx, rx) = mpsc::channel(10);

        let worker = InferenceWorker::new(model, rx, result_store, 3, 100);

        // Send some messages
        for i in 0..5 {
            let msg = InferenceMessage {
                request_id: uuid::Uuid::new_v4(),
                input: vec![i as f32; 5],
            };
            tx.send(msg).await.unwrap();
        }

        // Worker should collect up to max_batch_size (3)
        // This test is more of a smoke test due to async nature
        drop(tx);

        // Run worker in background
        tokio::spawn(async move {
            worker.run().await;
        });

        // Wait a bit for processing
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

