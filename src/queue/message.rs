use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Message sent to the inference queue
#[derive(Debug, Clone)]
pub struct InferenceMessage {
    pub request_id: Uuid,
    pub input: Vec<f32>,
}

/// Status of an inference request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InferenceStatus {
    Pending,
    Completed,
    Failed,
}

/// Result of an inference request
#[derive(Debug, Clone)]
pub struct InferenceResult {
    pub request_id: Uuid,
    pub status: InferenceStatus,
    pub output: Vec<f32>,
    pub error: Option<String>,
}

impl InferenceResult {
    pub fn pending(request_id: Uuid) -> Self {
        Self {
            request_id,
            status: InferenceStatus::Pending,
            output: Vec::new(),
            error: None,
        }
    }

    pub fn completed(request_id: Uuid, output: Vec<f32>) -> Self {
        Self {
            request_id,
            status: InferenceStatus::Completed,
            output,
            error: None,
        }
    }

    pub fn failed(request_id: Uuid, error: String) -> Self {
        Self {
            request_id,
            status: InferenceStatus::Failed,
            output: Vec::new(),
            error: Some(error),
        }
    }
}

