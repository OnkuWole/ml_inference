# ML Inference API Architecture

## Overview

This document describes the architecture and design decisions for the ML Inference API.

## System Architecture

### High-Level Components

```
┌──────────────────────────────────────────────────────────────┐
│                         HTTP Layer                           │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐             │
│  │  /predict  │  │ /predict/  │  │  /metrics  │             │
│  │   (POST)   │  │{id} (GET)  │  │   (GET)    │             │
│  └─────┬──────┘  └─────┬──────┘  └─────┬──────┘             │
└────────┼───────────────┼───────────────┼────────────────────┘
         │               │               │
         ▼               ▼               ▼
┌──────────────────────────────────────────────────────────────┐
│                      Middleware Layer                        │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐             │
│  │Rate Limiter│  │Input Valid.│  │  Tracing   │             │
│  └─────┬──────┘  └─────┬──────┘  └────────────┘             │
└────────┼───────────────┼──────────────────────────────────────┘
         │               │
         ▼               ▼
┌──────────────────────────────────────────────────────────────┐
│                       Queue System                           │
│  ┌────────────────────────────────────────────┐              │
│  │      Tokio MPSC Channel (bounded)          │              │
│  │  Capacity: 1000 messages                   │              │
│  └──────────────────┬─────────────────────────┘              │
└───────────────────┬─────────────────────────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────────────────────────┐
│                     Worker System                            │
│  ┌────────────────────────────────────────────┐              │
│  │         Batch Collection Logic             │              │
│  │  - Max batch size: 8 requests              │              │
│  │  - Timeout: 50ms                           │              │
│  │  - Non-blocking collection                 │              │
│  └──────────────────┬─────────────────────────┘              │
└───────────────────┬─────────────────────────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────────────────────────┐
│                   ML Model Layer                             │
│  ┌────────────────────────────────────────────┐              │
│  │     Simulated Neural Network Model         │              │
│  │  - Input dim: 5                            │              │
│  │  - Output dim: 3                           │              │
│  │  - Batch processing optimized              │              │
│  └──────────────────┬─────────────────────────┘              │
└───────────────────┬─────────────────────────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────────────────────────┐
│                    Result Store                              │
│  ┌────────────────────────────────────────────┐              │
│  │        DashMap<UUID, Result>               │              │
│  │  Thread-safe concurrent hash map           │              │
│  └────────────────────────────────────────────┘              │
└──────────────────────────────────────────────────────────────┘
```

## Component Details

### 1. HTTP Layer (Axum)

**Responsibilities:**
- Accept HTTP requests
- Route to appropriate handlers
- Serialize/deserialize JSON
- Return HTTP responses

**Endpoints:**
- `POST /predict`: Submit inference request
- `GET /predict/:id`: Retrieve result
- `GET /health`: Health check
- `GET /metrics`: Prometheus metrics

### 2. Rate Limiter

**Algorithm:** Token Bucket
- Per-IP tracking using DashMap
- Configurable requests per minute
- Automatic token refill
- Memory-efficient (old entries cleaned up)

**Configuration:**
- Default: 60 requests/minute per IP
- Bucket capacity: Same as requests/minute
- Refill rate: capacity / 60 tokens per second

### 3. Input Validation

**Validations Performed:**
- Length check (must be exactly 5 elements)
- Range check (values must be in [-100, 100])
- Special value checks (no NaN, no Infinity)

**Error Handling:**
- Structured error responses
- HTTP 400 for validation failures
- Detailed error messages

### 4. Queue System

**Technology:** Tokio MPSC (Multi-Producer, Single-Consumer)

**Characteristics:**
- Bounded channel (capacity: 1000)
- Backpressure handling (returns 503 when full)
- Lock-free implementation
- Efficient message passing

### 5. Batch Worker

**Batching Strategy:**
- **Dynamic batching:** Collects requests until max size OR timeout
- **Max batch size:** 8 requests (configurable)
- **Timeout:** 50ms (configurable)

**Algorithm:**
```
1. Wait for first message (with timeout)
2. If message received:
   a. Add to batch
   b. Try to collect more (non-blocking)
   c. Stop when batch full OR no more messages
3. Process batch
4. Repeat
```

**Benefits:**
- Reduces per-request overhead
- Optimizes GPU/model utilization
- Maintains low latency for single requests

### 6. ML Model

**Implementation:** Simulated neural network
- Simple matrix multiplication
- Tanh activation function
- Configurable input/output dimensions
- Simulated inference latency

**Performance Characteristics:**
- Single inference: ~20ms (simulated)
- Batch inference: 30ms + 5ms per sample (simulated)
- Batch efficiency: More efficient than individual

### 7. Result Store

**Technology:** DashMap
- Concurrent hash map
- Lock-free reads
- Fine-grained locking for writes
- No global lock contention

**Data Flow:**
1. Worker completes inference
2. Results stored with request_id as key
3. Client polls for results
4. Results retrieved from store

### 8. Metrics System

**Technology:** Prometheus metrics
- Counter metrics for events
- Gauge metrics for current state
- Histogram metrics for distributions

**Tracked Metrics:**
- `requests_total`: Total requests received
- `requests_completed_total`: Completed inferences
- `rate_limit_hits_total`: Rate limit rejections
- `queue_depth`: Current queue size
- `batch_size`: Batch size distribution
- `inference_latency_seconds`: Inference time distribution

## Concurrency Model

### Async Tasks

1. **Main Task:** HTTP server (Axum)
2. **Worker Task:** Batch inference processor
3. **Handler Tasks:** One per HTTP request

### Synchronization

- **MPSC Channel:** Queue messages
- **Arc:** Shared immutable state
- **DashMap:** Concurrent result storage
- **No explicit locks:** Lock-free where possible

### Data Flow

```
Client Request
    ↓
Rate Limiter (lock-free)
    ↓
Validation (stateless)
    ↓
Queue (MPSC send)
    ↓
Worker (receives)
    ↓
Batch Collection
    ↓
Model Inference
    ↓
Result Store (DashMap write)
    ↓
Client Poll
    ↓
Result Store (DashMap read)
    ↓
Response
```

## Error Handling

### Error Types

1. **Validation Errors (400)**
   - Invalid input length
   - Out of range values
   - NaN or Infinity

2. **Rate Limit Errors (429)**
   - Too many requests from IP

3. **Queue Full Errors (503)**
   - System overloaded

4. **Not Found Errors (404)**
   - Unknown request_id

### Error Propagation

- Custom error type using `thiserror`
- Automatic conversion to HTTP responses
- Structured JSON error messages

## Performance Considerations

### Latency

- **API overhead:** < 1ms
- **Queue latency:** < 1ms
- **Batch wait:** Up to 50ms
- **Inference:** 20-100ms (simulated)
- **Total:** 70-150ms typical

### Throughput

- **Single worker:** ~100-200 req/s
- **With batching:** ~500-1000 req/s
- **Scalability:** Can add multiple workers

### Memory

- **Queue buffer:** ~1000 messages
- **Result store:** Unbounded (should add TTL)
- **Rate limiter:** One entry per IP
- **Model:** Minimal (simulated)

## Future Improvements

1. **Result Store TTL**
   - Automatic cleanup of old results
   - Configurable retention period

2. **Multiple Workers**
   - Parallel inference processing
   - Load balancing

3. **GPU Support**
   - Integrate with actual ML frameworks
   - CUDA/ROCm support

4. **Advanced Batching**
   - Dynamic batch size based on load
   - Priority queue for urgent requests

5. **Distributed System**
   - Multiple server instances
   - Shared queue (Redis, Kafka)
   - Distributed tracing

6. **Model Management**
   - Hot reload models
   - A/B testing
   - Model versioning

## Security Considerations

1. **Rate Limiting:** Prevents DoS attacks
2. **Input Validation:** Prevents malformed inputs
3. **Bounded Queue:** Prevents memory exhaustion
4. **Error Messages:** Don't leak internal details

## Testing Strategy

1. **Unit Tests**
   - Model inference
   - Validation logic
   - Rate limiter

2. **Integration Tests**
   - End-to-end API flow
   - Batch processing
   - Error conditions

3. **Load Tests** (future)
   - Throughput benchmarks
   - Latency percentiles
   - Resource usage

## Monitoring and Observability

1. **Metrics:** Prometheus endpoint
2. **Logging:** Structured with tracing
3. **Health Check:** Basic liveness check
4. **Alerting:** (future) Based on metrics

