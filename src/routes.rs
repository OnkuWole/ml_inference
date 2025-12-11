use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::trace::TraceLayer;

use crate::handlers;
use crate::AppState;

/// Creates the application router with all routes and middleware
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // Prediction endpoints
        .route("/predict", post(handlers::submit_prediction))
        .route("/predict/:request_id", get(handlers::get_prediction))
        // Health check
        .route("/health", get(handlers::health_check))
        // Metrics endpoint
        .route("/metrics", get(handlers::metrics))
        // Add application state
        .with_state(state)
        // Add tracing middleware
        .layer(TraceLayer::new_for_http())
}

