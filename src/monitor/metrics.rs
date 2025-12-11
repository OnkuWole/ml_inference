use metrics::{counter, gauge, histogram};
use metrics_exporter_prometheus::{Matcher, PrometheusBuilder, PrometheusHandle};
use once_cell::sync::OnceCell;
use std::time::Duration;

static PROMETHEUS_HANDLE: OnceCell<PrometheusHandle> = OnceCell::new();

/// Initialize metrics system
pub fn init_metrics() {
    let handle = PrometheusBuilder::new()
        .set_buckets_for_metric(
            Matcher::Full("inference_latency_seconds".to_string()),
            &[0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0],
        )
        .expect("Failed to set buckets")
        .install_recorder()
        .expect("Failed to install Prometheus recorder");

    PROMETHEUS_HANDLE
        .set(handle)
        .expect("Metrics already initialized");
}

/// Export metrics in Prometheus format
pub fn export_metrics() -> String {
    PROMETHEUS_HANDLE
        .get()
        .map(|h| h.render())
        .unwrap_or_else(|| "# Metrics not initialized\n".to_string())
}

/// Increment total requests counter
pub fn increment_total_requests() {
    counter!("requests_total").increment(1);
}

/// Increment completed requests counter
pub fn increment_completed_requests(count: usize) {
    counter!("requests_completed_total").increment(count as u64);
}

/// Increment rate limit hits counter
pub fn increment_rate_limit_hits() {
    counter!("rate_limit_hits_total").increment(1);
}

/// Increment queue depth
pub fn increment_queue_depth() {
    gauge!("queue_depth").increment(1.0);
}

/// Decrement queue depth
pub fn decrement_queue_depth(count: usize) {
    gauge!("queue_depth").decrement(count as f64);
}

/// Record batch size
pub fn record_batch_size(size: usize) {
    histogram!("batch_size").record(size as f64);
}

/// Record inference latency
pub fn record_inference_latency(duration_secs: f64) {
    histogram!("inference_latency_seconds").record(duration_secs);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_initialization() {
        // Metrics are initialized in main, but we can test that init doesn't panic
        // Note: This will only work once per process
        if PROMETHEUS_HANDLE.get().is_none() {
            init_metrics();
        }
        assert!(PROMETHEUS_HANDLE.get().is_some());
    }

    #[test]
    fn test_export_metrics() {
        if PROMETHEUS_HANDLE.get().is_none() {
            init_metrics();
        }
        let output = export_metrics();
        assert!(!output.is_empty());
    }

    #[test]
    fn test_metric_functions() {
        if PROMETHEUS_HANDLE.get().is_none() {
            init_metrics();
        }

        // These should not panic
        increment_total_requests();
        increment_completed_requests(5);
        increment_rate_limit_hits();
        increment_queue_depth();
        decrement_queue_depth(1);
        record_batch_size(8);
        record_inference_latency(0.05);
    }
}

