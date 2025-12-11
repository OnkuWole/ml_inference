use anyhow::Result;
use axum::Router;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

mod handlers;
mod model;
mod monitor;
mod queue;
mod rate_limit;
mod routes;
mod utils;
mod validation;

use model::loader::ModelLoader;
use queue::message::InferenceMessage;
use queue::worker::InferenceWorker;
use rate_limit::limiter::RateLimiter;

/// Application state shared across handlers
pub struct AppState {
    /// ML model for inference
    pub model: Arc<model::inference::MLModel>,
    /// Queue sender for inference requests
    pub queue_tx: mpsc::Sender<InferenceMessage>,
    /// Result store for completed predictions
    pub result_store: Arc<dashmap::DashMap<uuid::Uuid, queue::message::InferenceResult>>,
    /// Rate limiter for IP-based throttling
    pub rate_limiter: Arc<RateLimiter>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    utils::logging::init_tracing();

    info!("Starting ML Inference API...");

    // Load ML model
    info!("Loading ML model...");
    let model = ModelLoader::load().await?;
    let model = Arc::new(model);
    info!("Model loaded successfully");

    // Create bounded channel for inference queue
    let (queue_tx, queue_rx) = mpsc::channel::<InferenceMessage>(1000);

    // Create shared result store
    let result_store = Arc::new(dashmap::DashMap::new());

    // Create rate limiter
    let rate_limiter = Arc::new(RateLimiter::new(60)); // 60 requests per minute

    // Initialize metrics
    monitor::metrics::init_metrics();

    // Create application state
    let state = Arc::new(AppState {
        model: model.clone(),
        queue_tx,
        result_store: result_store.clone(),
        rate_limiter,
    });

    // Spawn inference worker
    let worker = InferenceWorker::new(
        queue_rx,
        model,
        result_store,
        8,  // max batch size
        50, // batch timeout in ms
    );

    tokio::spawn(async move {
        worker.run().await;
    });

    info!("Inference worker started");

    // Build router
    let app = routes::create_router(state);

    // Start server
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .unwrap_or(3000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Server listening on {}:{}", host, port);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

