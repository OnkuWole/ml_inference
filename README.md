# ML Model Inference API

A production-ready asynchronous ML model inference API built with Rust, featuring request batching, rate limiting, input validation, and comprehensive monitoring.

## Features

- **Async Request Processing**: Non-blocking inference using Tokio async runtime
- **Intelligent Batching**: Automatic request batching with configurable size and time limits
- **Rate Limiting**: Per-IP token bucket rate limiting to prevent abuse
- **Input Validation**: Schema-based validation with detailed error messages
- **Metrics & Monitoring**: Prometheus-compatible metrics endpoint
- **Structured Logging**: Comprehensive tracing with `tracing` crate
- **High Performance**: Built with Axum and optimized for low latency

## Architecture

```
┌─────────────┐
│   Client    │
└──────┬──────┘
       │ POST /predict
       ▼
┌─────────────────────┐
│  Rate Limiter       │
│  (per-IP tracking)  │
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Input Validator    │
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Async Queue        │
│  (buffered channel) │
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Batch Worker       │
│  - Collects N reqs  │
│  - Or waits 50ms    │
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  ML Model Inference │
│  (simulated)        │
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Result Store       │
│  (DashMap)          │
└─────────────────────┘
```

## API Endpoints

### POST /predict
Submit an inference request.

**Request Body:**
```json
{
  "input": [1.0, 2.0, 3.0, 4.0, 5.0]
}
```

**Response:**
```json
{
  "request_id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "queued"
}
```

### GET /predict/:request_id
Retrieve inference results.

**Response (pending):**
```json
{
  "request_id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "pending"
}
```

**Response (completed):**
```json
{
  "request_id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "completed",
  "result": [0.123, 0.456, 0.789]
}
```

### GET /health
Health check endpoint.

### GET /metrics
Prometheus-compatible metrics.

## Configuration

Environment variables:
- `RUST_LOG`: Logging level (default: `info`)
- `HOST`: Server host (default: `0.0.0.0`)
- `PORT`: Server port (default: `3000`)
- `MAX_BATCH_SIZE`: Maximum batch size (default: `8`)
- `BATCH_TIMEOUT_MS`: Batch timeout in milliseconds (default: `50`)
- `RATE_LIMIT_PER_MINUTE`: Requests per minute per IP (default: `60`)

## Running the Server

```bash
# Development
cargo run

# Production (optimized)
cargo build --release
./target/release/ml_inference
```

## Testing

```bash
# Run all tests
cargo test

# Run with logging
RUST_LOG=debug cargo test

# Run specific test
cargo test inference_test
```

## Example Usage

```bash
# Submit prediction request
curl -X POST http://localhost:3000/predict \
  -H "Content-Type: application/json" \
  -d '{"input": [1.0, 2.0, 3.0, 4.0, 5.0]}'

# Get result
curl http://localhost:3000/predict/550e8400-e29b-41d4-a716-446655440000

# Check metrics
curl http://localhost:3000/metrics
```

## Performance Characteristics

- **Latency**: Sub-100ms for batched inference (simulated)
- **Throughput**: Handles thousands of requests per second
- **Batching**: Automatic batching reduces per-request overhead
- **Memory**: Efficient memory usage with bounded queues

## Project Structure

```
ml_inference/
├── src/
│   ├── main.rs              # Application entry point
│   ├── routes.rs            # HTTP route definitions
│   ├── handlers.rs          # Request handlers
│   ├── model/               # ML model simulation
│   │   ├── mod.rs
│   │   ├── loader.rs
│   │   └── inference.rs
│   ├── queue/               # Async request queue
│   │   ├── mod.rs
│   │   ├── worker.rs
│   │   └── message.rs
│   ├── rate_limit/          # Rate limiting
│   │   ├── mod.rs
│   │   └── limiter.rs
│   ├── validation/          # Input validation
│   │   ├── mod.rs
│   │   └── schema.rs
│   ├── monitor/             # Metrics and monitoring
│   │   ├── mod.rs
│   │   └── metrics.rs
│   └── utils/               # Utilities
│       ├── mod.rs
│       └── logging.rs
├── tests/                   # Integration tests
├── examples/                # Example inputs
└── Cargo.toml
```

## License

MIT

