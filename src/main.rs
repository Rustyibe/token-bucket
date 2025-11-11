mod token_bucket;
use std::thread;
use std::time::Duration;
use token_bucket::{ArcTokenBucket, TokenBucket};

fn main() {
    println!("Token Bucket Algorithm Demo");
    println!("==========================");

    // Example 1: Basic token bucket usage
    println!("\n1. Basic Token Bucket Usage:");
    let bucket = TokenBucket::new(10, 2.0); // 10 capacity, 2 tokens/second refill rate

    println!("Initial tokens: {}", bucket.available_tokens());

    // Consume 5 tokens
    if bucket.try_consume(5) {
        println!("Successfully consumed 5 tokens");
    } else {
        println!("Failed to consume 5 tokens");
    }
    println!("Tokens remaining: {}", bucket.available_tokens());

    // Try to consume 6 more tokens (should fail as only 5 remain)
    if bucket.try_consume(6) {
        println!("Successfully consumed 6 tokens");
    } else {
        println!("Failed to consume 6 tokens (expected)");
    }

    // Example 2: Token bucket with timeout
    println!("\n2. Token Bucket with Timeout:");
    let bucket2 = TokenBucket::new(5, 0.5); // 5 capacity, 0.5 tokens/second
    bucket2.empty(); // Start empty to demonstrate refilling

    println!(
        "Starting with {} tokens (should be 0)",
        bucket2.available_tokens()
    );

    // Try to consume 2 tokens with 5 second timeout
    match bucket2.consume_with_timeout(2, Duration::from_secs(5)) {
        Ok(()) => println!("Successfully consumed 2 tokens after waiting for refill"),
        Err(()) => println!("Failed to consume 2 tokens within timeout"),
    }

    // Example 3: Shared token bucket across threads
    println!("\n3. Shared Token Bucket Across Threads:");
    let shared_bucket = ArcTokenBucket::new(20, 5.0); // 20 capacity, 5 tokens/second
    let shared_bucket_clone = shared_bucket.clone();

    // Consume some tokens in main thread
    if shared_bucket.try_consume(5) {
        println!("Main thread consumed 5 tokens");
    }

    // Spawn a thread that also uses the bucket
    let handle = thread::spawn(move || {
        if shared_bucket_clone.try_consume(3) {
            println!("Thread 1 consumed 3 tokens");
        }

        // Wait a bit then try to consume more
        thread::sleep(Duration::from_millis(200));
        if shared_bucket_clone.try_consume(7) {
            println!("Thread 1 consumed 7 more tokens");
        } else {
            println!("Thread 1 failed to consume 7 tokens");
        }
    });

    // Wait for thread to complete
    handle.join().unwrap();

    println!(
        "Tokens remaining after thread operations: {}",
        shared_bucket.available_tokens()
    );

    // Example 4: Rate limiting simulation
    println!("\n4. Rate Limiting Simulation (10 requests at 2 req/sec max):");
    let rate_limiter = TokenBucket::new(2, 2.0); // Burst of 2, 2 requests per second max

    for i in 1..=10 {
        if rate_limiter.try_consume(1) {
            println!("Request {} processed", i);
        } else {
            println!("Request {} delayed due to rate limit", i);
            // In a real application, you might sleep or return an error
            thread::sleep(Duration::from_millis(500)); // Brief pause before retry
            if rate_limiter.try_consume(1) {
                println!("Request {} processed after delay", i);
            } else {
                println!("Request {} dropped", i);
            }
        }

        // Small delay between requests to simulate incoming traffic
        thread::sleep(Duration::from_millis(200));
    }

    println!("\nDemonstration complete!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_bucket_basic() {
        let bucket = TokenBucket::new(10, 1.0);
        assert_eq!(bucket.available_tokens(), 10);

        assert!(bucket.try_consume(5));
        assert_eq!(bucket.available_tokens(), 5);

        assert!(bucket.try_consume(3));
        assert_eq!(bucket.available_tokens(), 2);
    }

    #[test]
    fn test_token_bucket_refill() {
        let bucket = TokenBucket::new(5, 2.0);
        assert_eq!(bucket.available_tokens(), 5);

        assert!(bucket.try_consume(5));
        assert_eq!(bucket.available_tokens(), 0);

        // Wait for 1 second - should refill 2 tokens
        thread::sleep(Duration::from_secs(1));
        assert!(bucket.available_tokens() >= 1); // At least 1 token should be available
    }
}
