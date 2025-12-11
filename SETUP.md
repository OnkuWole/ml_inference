# Setup Instructions

This guide will help you set up and run the ML Inference API on your local machine.

## Prerequisites

### Option 1: Rust Installation (Recommended)

#### Linux / macOS
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

#### Windows
1. Download and install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)
   - Select "Desktop development with C++"
2. Download and install [Rust](https://www.rust-lang.org/tools/install)

### Option 2: Docker (Easiest)

Install [Docker](https://docs.docker.com/get-docker/) for your platform.

## Building the Project

### Native Build

```bash
# Clone the repository
cd ml_inference

# Build in debug mode (faster compilation)
cargo build

# Build in release mode (optimized)
cargo build --release
```

### Docker Build

```bash
# Build the Docker image
docker build -t ml-inference-api .
```

## Running the Server

### Native Run

```bash
# Run in debug mode
cargo run

# Run in release mode (better performance)
cargo run --release

# Run with custom configuration
RUST_LOG=debug PORT=8080 cargo run
```

### Docker Run

```bash
# Run the container
docker run -p 3000:3000 ml-inference-api

# Run with custom environment variables
docker run -p 8080:8080 \
  -e PORT=8080 \
  -e RUST_LOG=debug \
  ml-inference-api
```

## Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_model_inference

# Run with logging
RUST_LOG=debug cargo test
```

## Configuration

The server can be configured using environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `RUST_LOG` | `info` | Logging level (`error`, `warn`, `info`, `debug`, `trace`) |
| `HOST` | `0.0.0.0` | Server host address |
| `PORT` | `3000` | Server port |
| `MAX_BATCH_SIZE` | `8` | Maximum inference batch size |
| `BATCH_TIMEOUT_MS` | `50` | Batch collection timeout (ms) |
| `RATE_LIMIT_PER_MINUTE` | `60` | Requests per minute per IP |

Example:
```bash
RUST_LOG=debug HOST=127.0.0.1 PORT=8080 cargo run
```

## Testing the API

### Using the Test Scripts

#### Linux / macOS
```bash
chmod +x test_api.sh
./test_api.sh
```

#### Windows (PowerShell)
```powershell
.\test_api.ps1
```

### Manual Testing with curl

```bash
# Health check
curl http://localhost:3000/health

# Submit prediction
curl -X POST http://localhost:3000/predict \
  -H "Content-Type: application/json" \
  -d '{"input": [1.0, 2.0, 3.0, 4.0, 5.0]}'

# Get result (replace with actual UUID)
curl http://localhost:3000/predict/550e8400-e29b-41d4-a716-446655440000

# Check metrics
curl http://localhost:3000/metrics
```

### Testing with Python

```python
import requests
import time

# Submit request
response = requests.post(
    'http://localhost:3000/predict',
    json={'input': [1.0, 2.0, 3.0, 4.0, 5.0]}
)
data = response.json()
request_id = data['request_id']
print(f"Request ID: {request_id}")

# Wait for processing
time.sleep(0.1)

# Get result
response = requests.get(f'http://localhost:3000/predict/{request_id}')
print(response.json())
```

## Troubleshooting

### Build Errors

#### "linker `link.exe` not found" (Windows)
- Install Visual Studio Build Tools with C++ development tools
- Restart your terminal/IDE after installation

#### "could not find `Cargo.toml`"
- Make sure you're in the project directory
- Run `ls` or `dir` to verify you see `Cargo.toml`

#### Dependency compilation errors
- Update Rust: `rustup update`
- Clean build: `cargo clean && cargo build`

### Runtime Errors

#### Port already in use
- Change the port: `PORT=8080 cargo run`
- Find and kill the process using the port

#### Connection refused
- Verify the server is running
- Check firewall settings
- Try `localhost` instead of `127.0.0.1` or vice versa

### Performance Issues

#### Slow compilation
- Use `cargo build` (debug mode) for development
- Enable incremental compilation: `cargo build --incremental`

#### High memory usage
- The result store keeps all results in memory
- Consider implementing TTL or result cleanup

#### High latency
- Check batch settings (`MAX_BATCH_SIZE`, `BATCH_TIMEOUT_MS`)
- Monitor metrics at `/metrics`
- Check `RUST_LOG=debug` output

## Development Tips

### Code Formatting
```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check
```

### Linting
```bash
# Run Clippy
cargo clippy

# Fix automatically
cargo clippy --fix
```

### Documentation
```bash
# Generate and open documentation
cargo doc --open
```

### Watch Mode (auto-rebuild on changes)
```bash
# Install cargo-watch
cargo install cargo-watch

# Run with auto-reload
cargo watch -x run
```

## Production Deployment

### Checklist

- [ ] Build in release mode: `cargo build --release`
- [ ] Set appropriate `RUST_LOG` (e.g., `info` or `warn`)
- [ ] Configure rate limits appropriately
- [ ] Set up monitoring/alerting on metrics
- [ ] Configure reverse proxy (nginx, etc.)
- [ ] Set up SSL/TLS
- [ ] Implement result store cleanup
- [ ] Set up log aggregation
- [ ] Configure resource limits
- [ ] Test under load

### Systemd Service (Linux)

Create `/etc/systemd/system/ml-inference.service`:

```ini
[Unit]
Description=ML Inference API
After=network.target

[Service]
Type=simple
User=mlservice
Environment="RUST_LOG=info"
Environment="PORT=3000"
ExecStart=/usr/local/bin/ml_inference
Restart=always

[Install]
WantedBy=multi-user.target
```

Enable and start:
```bash
sudo systemctl enable ml-inference
sudo systemctl start ml-inference
```

### Docker Compose

Create `docker-compose.yml`:

```yaml
version: '3.8'

services:
  api:
    build: .
    ports:
      - "3000:3000"
    environment:
      - RUST_LOG=info
      - PORT=3000
      - RATE_LIMIT_PER_MINUTE=100
    restart: unless-stopped
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3000/health"]
      interval: 30s
      timeout: 10s
      retries: 3
```

Run:
```bash
docker-compose up -d
```

## Next Steps

- Read [ARCHITECTURE.md](ARCHITECTURE.md) for system design details
- Check [README.md](README.md) for API documentation
- Explore the code in `src/`
- Write additional tests
- Implement production features (TTL, cleanup, etc.)

