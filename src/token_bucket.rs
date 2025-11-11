use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Internal state of the token bucket
struct TokenBucketState {
    capacity: f64,
    tokens: f64,
    refill_rate: f64,
    last_refill: Instant,
}

/// A thread-safe token bucket implementation for rate limiting
pub struct TokenBucket {
    state: Mutex<TokenBucketState>,
}

impl TokenBucket {
    /// Creates a new token bucket with the given capacity and refill rate
    ///
    /// # Arguments
    /// * `capacity` - Maximum number of tokens the bucket can hold
    /// * `refill_rate` - Number of tokens added per second
    pub fn new(capacity: u32, refill_rate: f64) -> Self {
        TokenBucket {
            state: Mutex::new(TokenBucketState {
                capacity: capacity as f64,
                tokens: capacity as f64,
                refill_rate,
                last_refill: Instant::now(),
            }),
        }
    }

    /// Attempts to consume `n` tokens from the bucket without blocking
    ///
    /// # Arguments
    /// * `n` - Number of tokens to consume
    ///
    /// # Returns
    /// * `true` if the tokens were consumed, `false` if insufficient tokens
    pub fn try_consume(&self, n: u32) -> bool {
        let mut state = self.state.lock().unwrap();
        Self::refill_internal(&mut state);

        if state.tokens >= n as f64 {
            state.tokens -= n as f64;
            true
        } else {
            false
        }
    }

    /// Attempts to consume `n` tokens from the bucket, waiting if necessary
    ///
    /// # Arguments
    /// * `n` - Number of tokens to consume
    ///
    /// # Returns
    /// * `Ok(())` if tokens were consumed, `Err(())` if timeout was reached
    pub fn consume(&self, n: u32) -> Result<(), ()> {
        loop {
            {
                let mut state = self.state.lock().unwrap();
                Self::refill_internal(&mut state);

                if state.tokens >= n as f64 {
                    state.tokens -= n as f64;
                    return Ok(());
                }
            }

            // Sleep briefly before checking again
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Attempts to consume `n` tokens from the bucket with a timeout
    ///
    /// # Arguments
    /// * `n` - Number of tokens to consume
    /// * `timeout` - Maximum time to wait for tokens
    ///
    /// # Returns
    /// * `Ok(())` if tokens were consumed, `Err(())` if timeout was reached
    pub fn consume_with_timeout(&self, n: u32, timeout: Duration) -> Result<(), ()> {
        let start = Instant::now();

        loop {
            {
                let mut state = self.state.lock().unwrap();
                Self::refill_internal(&mut state);

                if state.tokens >= n as f64 {
                    state.tokens -= n as f64;
                    return Ok(());
                }
            }

            if start.elapsed() >= timeout {
                return Err(());
            }

            // Sleep briefly before checking again
            std::thread::sleep(std::cmp::min(
                Duration::from_millis(10),
                timeout.saturating_sub(start.elapsed()),
            ));
        }
    }

    /// Refills the bucket with tokens based on elapsed time
    fn refill_internal(state: &mut TokenBucketState) {
        let now = Instant::now();
        let elapsed = now.duration_since(state.last_refill).as_secs_f64();
        state.tokens = (state.tokens + elapsed * state.refill_rate).min(state.capacity);
        state.last_refill = now;
    }

    /// Returns the current number of tokens in the bucket
    pub fn available_tokens(&self) -> u32 {
        let mut state = self.state.lock().unwrap();
        Self::refill_internal(&mut state);
        state.tokens as u32
    }

    /// Returns the maximum capacity of the bucket
    pub fn capacity(&self) -> u32 {
        let state = self.state.lock().unwrap();
        state.capacity as u32
    }

    /// Returns the refill rate (tokens per second)
    pub fn refill_rate(&self) -> f64 {
        let state = self.state.lock().unwrap();
        state.refill_rate
    }

    /// Sets the bucket to empty
    pub fn empty(&self) {
        let mut state = self.state.lock().unwrap();
        state.tokens = 0.0;
    }

    /// Sets the bucket to full
    pub fn fill(&self) {
        let mut state = self.state.lock().unwrap();
        state.tokens = state.capacity;
    }
}

/// A thread-safe token bucket that can be shared between threads
#[derive(Clone)]
pub struct ArcTokenBucket {
    inner: Arc<TokenBucket>,
}

impl ArcTokenBucket {
    /// Creates a new shared token bucket with the given capacity and refill rate
    pub fn new(capacity: u32, refill_rate: f64) -> Self {
        ArcTokenBucket {
            inner: Arc::new(TokenBucket::new(capacity, refill_rate)),
        }
    }

    /// Attempts to consume `n` tokens from the bucket without blocking
    pub fn try_consume(&self, n: u32) -> bool {
        self.inner.try_consume(n)
    }

    /// Attempts to consume `n` tokens from the bucket, waiting if necessary
    pub fn consume(&self, n: u32) -> Result<(), ()> {
        self.inner.consume(n)
    }

    /// Attempts to consume `n` tokens from the bucket with a timeout
    pub fn consume_with_timeout(&self, n: u32, timeout: Duration) -> Result<(), ()> {
        self.inner.consume_with_timeout(n, timeout)
    }

    /// Returns the current number of tokens in the bucket
    pub fn available_tokens(&self) -> u32 {
        self.inner.available_tokens()
    }

    /// Returns the maximum capacity of the bucket
    pub fn capacity(&self) -> u32 {
        self.inner.capacity()
    }

    /// Returns the refill rate (tokens per second)
    pub fn refill_rate(&self) -> f64 {
        self.inner.refill_rate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_basic_functionality() {
        let bucket = TokenBucket::new(10, 1.0); // 10 capacity, 1 token/second refill rate

        assert_eq!(bucket.available_tokens(), 10); // Initially full

        assert!(bucket.try_consume(5)); // Should succeed
        assert_eq!(bucket.available_tokens(), 5); // 5 left

        assert!(bucket.try_consume(3)); // Should succeed
        assert_eq!(bucket.available_tokens(), 2); // 2 left

        assert!(bucket.try_consume(2)); // Should succeed
        assert_eq!(bucket.available_tokens(), 0); // 0 left

        assert!(!bucket.try_consume(1)); // Should fail - no tokens
    }

    #[test]
    fn test_refill() {
        let bucket = TokenBucket::new(5, 2.0); // 5 capacity, 2 tokens/second refill rate
        assert_eq!(bucket.available_tokens(), 5); // Initially full

        // Consume all tokens
        assert!(bucket.try_consume(5));
        assert_eq!(bucket.available_tokens(), 0);

        // Wait for 1 second - should refill 2 tokens
        thread::sleep(Duration::from_secs(1));
        assert!(bucket.available_tokens() >= 1); // At least 1 token should be available

        // Wait for another second - should refill 2 more (but cap at 5)
        thread::sleep(Duration::from_secs(1));
        assert!(bucket.available_tokens() >= 3); // At least 3 tokens should be available
    }

    #[test]
    fn test_consume_with_timeout() {
        let bucket = TokenBucket::new(1, 0.5); // 1 capacity, 0.5 tokens/second refill rate
        assert!(bucket.try_consume(1)); // Empty the bucket

        // Try to consume 1 token with 2.5 second timeout
        // It takes 2 seconds to refill 1 token, so should succeed before timeout
        let result = bucket.consume_with_timeout(1, Duration::from_millis(2500));
        assert!(result.is_ok());
    }

    #[test]
    fn test_timeout_expired() {
        let bucket = TokenBucket::new(5, 0.1); // Very slow refill rate
        bucket.empty(); // Start empty

        // Try to consume 5 tokens with 100ms timeout
        // It would take 50 seconds to refill 5 tokens at 0.1 tokens/sec
        let result = bucket.consume_with_timeout(5, Duration::from_millis(100));
        assert!(result.is_err());
    }

    #[test]
    fn test_shared_bucket() {
        let bucket = ArcTokenBucket::new(10, 2.0);

        // Test that it can be shared across threads
        let bucket_clone = bucket.clone();
        let handle = thread::spawn(move || {
            assert!(bucket_clone.try_consume(5));
            bucket_clone.available_tokens()
        });

        let result = handle.join().unwrap();
        assert_eq!(result, 5);
        assert_eq!(bucket.available_tokens(), 5);
    }
}
