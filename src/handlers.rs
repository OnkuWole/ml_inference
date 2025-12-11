use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::monitor::metrics;
use crate::queue::message::{InferenceMessage, InferenceResult, InferenceStatus};
use crate::validation::schema::InputValidator;
use crate::AppState;

/// Request body for prediction endpoint
#[derive(Debug, Deserialize)]
pub struct PredictRequest {
    pub input: Vec<f32>,
}

/// Response for successful prediction submission
#[derive(Debug, Serialize)]
pub struct PredictResponse {
    pub request_id: Uuid,
    pub status: String,
}

/// Response for prediction result query
#[derive(Debug, Serialize)]
pub struct PredictResultResponse {
    pub request_id: Uuid,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Vec<f32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

/// Custom error type for handlers
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Validation error: {0}")]
    ValidationError(String),
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    #[error("Queue full")]
    QueueFull,
    #[error("Not found")]
    NotFound,
    #[error("Internal server error")]
    InternalError,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ApiError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::RateLimitExceeded => {
                (StatusCode::TOO_MANY_REQUESTS, self.to_string())
            }
            ApiError::QueueFull => (StatusCode::SERVICE_UNAVAILABLE, self.to_string()),
            ApiError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            ApiError::InternalError => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        };

        let body = Json(ErrorResponse {
            error: error_message,
        });

        (status, body).into_response()
    }
}

/// Handler for submitting prediction requests
pub async fn submit_prediction(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<PredictRequest>,
) -> Result<Json<PredictResponse>, ApiError> {
    // TODO: Extract real IP from request headers
    let client_ip = "127.0.0.1".to_string();

    // Check rate limit
    if !state.rate_limiter.check_rate_limit(&client_ip).await {
        warn!("Rate limit exceeded for IP: {}", client_ip);
        metrics::increment_rate_limit_hits();
        return Err(ApiError::RateLimitExceeded);
    }

    // Validate input
    let validator = InputValidator::new();
    if let Err(e) = validator.validate(&payload.input) {
        warn!("Validation failed: {}", e);
        return Err(ApiError::ValidationError(e.to_string()));
    }

    // Generate unique request ID
    let request_id = Uuid::new_v4();

    // Create inference message
    let message = InferenceMessage {
        request_id,
        input: payload.input,
    };

    // Send to queue
    if let Err(e) = state.queue_tx.send(message).await {
        error!("Failed to send message to queue: {}", e);
        return Err(ApiError::QueueFull);
    }

    info!("Prediction request queued: {}", request_id);
    metrics::increment_total_requests();
    metrics::increment_queue_depth();

    Ok(Json(PredictResponse {
        request_id,
        status: "queued".to_string(),
    }))
}

/// Handler for retrieving prediction results
pub async fn get_prediction(
    State(state): State<Arc<AppState>>,
    Path(request_id): Path<Uuid>,
) -> Result<Json<PredictResultResponse>, ApiError> {
    match state.result_store.get(&request_id) {
        Some(result) => {
            let response = match result.status {
                InferenceStatus::Pending => PredictResultResponse {
                    request_id,
                    status: "pending".to_string(),
                    result: None,
                    error: None,
                },
                InferenceStatus::Completed => PredictResultResponse {
                    request_id,
                    status: "completed".to_string(),
                    result: Some(result.output.clone()),
                    error: None,
                },
                InferenceStatus::Failed => PredictResultResponse {
                    request_id,
                    status: "failed".to_string(),
                    result: None,
                    error: result.error.clone(),
                },
            };
            Ok(Json(response))
        }
        None => {
            // Check if request is still in queue (pending)
            // For simplicity, we'll just return not found
            Err(ApiError::NotFound)
        }
    }
}

/// Health check handler
pub async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "ml-inference-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

/// Metrics handler (Prometheus format)
pub async fn metrics() -> String {
    metrics::export_metrics()
}

