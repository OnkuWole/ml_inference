use dashmap::DashMap;
use std::time::{Duration, Instant};
use tracing::debug;

/// Token bucket for rate limiting
#[derive(Debug)]
struct TokenBucket {
    tokens: f64,
    last_refill: Instant,
    capacity: f64,
    refill_rate: f64, // tokens per second
}

impl TokenBucket {
    fn new(capacity: f64, refill_rate: f64) -> Self {
        Self {
            tokens: capacity,
            last_refill: Instant::now(),
            capacity,
            refill_rate,
        }
    }

    fn try_consume(&mut self, tokens: f64) -> bool {
        self.refill();

        if self.tokens >= tokens {
            self.tokens -= tokens;
            true
        } else {
            false
        }
    }

    fn refill(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill).as_secs_f64();
        let new_tokens = elapsed * self.refill_rate;

        self.tokens = (self.tokens + new_tokens).min(self.capacity);
        self.last_refill = now;
    }
}

/// Rate limiter using token bucket algorithm
pub struct RateLimiter {
    buckets: DashMap<String, TokenBucket>,
    requests_per_minute: u32,
}

impl RateLimiter {
    /// Create a new rate limiter with specified requests per minute
    pub fn new(requests_per_minute: u32) -> Self {
        Self {
            buckets: DashMap::new(),
            requests_per_minute,
        }
    }

    /// Check if a request from the given IP is allowed
    pub async fn check_rate_limit(&self, ip: &str) -> bool {
        let capacity = self.requests_per_minute as f64;
        let refill_rate = capacity / 60.0; // tokens per second

        let mut bucket = self
            .buckets
            .entry(ip.to_string())
            .or_insert_with(|| TokenBucket::new(capacity, refill_rate));

        let allowed = bucket.try_consume(1.0);

        if allowed {
            debug!("Rate limit check passed for IP: {}", ip);
        } else {
            debug!("Rate limit exceeded for IP: {}", ip);
        }

        allowed
    }

    /// Clean up old entries (optional maintenance)
    pub fn cleanup_old_entries(&self, max_age: Duration) {
        let now = Instant::now();
        self.buckets.retain(|_, bucket| {
            now.duration_since(bucket.last_refill) < max_age
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_rate_limiter_allows_within_limit() {
        let limiter = RateLimiter::new(10);
        let ip = "192.168.1.1";

        // Should allow first 10 requests
        for i in 0..10 {
            assert!(
                limiter.check_rate_limit(ip).await,
                "Request {} should be allowed",
                i
            );
        }
    }

    #[tokio::test]
    async fn test_rate_limiter_blocks_over_limit() {
        let limiter = RateLimiter::new(5);
        let ip = "192.168.1.2";

        // Exhaust the limit
        for _ in 0..5 {
            assert!(limiter.check_rate_limit(ip).await);
        }

        // Next request should be blocked
        assert!(!limiter.check_rate_limit(ip).await);
    }

    #[tokio::test]
    async fn test_rate_limiter_refills() {
        let limiter = RateLimiter::new(60); // 1 token per second
        let ip = "192.168.1.3";

        // Use one token
        assert!(limiter.check_rate_limit(ip).await);

        // Wait for refill
        tokio::time::sleep(Duration::from_secs(2)).await;

        // Should be able to use 2-3 more tokens
        assert!(limiter.check_rate_limit(ip).await);
        assert!(limiter.check_rate_limit(ip).await);
    }

    #[tokio::test]
    async fn test_rate_limiter_per_ip() {
        let limiter = RateLimiter::new(5);

        // Different IPs should have independent limits
        for i in 0..5 {
            assert!(limiter.check_rate_limit("192.168.1.1").await);
            assert!(limiter.check_rate_limit("192.168.1.2").await);
        }

        // Both should be exhausted
        assert!(!limiter.check_rate_limit("192.168.1.1").await);
        assert!(!limiter.check_rate_limit("192.168.1.2").await);
    }
}

