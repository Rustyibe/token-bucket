# 令牌桶算法 (Token Bucket Algorithm)

这是一个使用 Rust 实现的线程安全令牌桶算法的示例项目。令牌桶算法是一种常用的流量整形和速率限制算法。

## 什么是令牌桶算法？

令牌桶算法是一种流量整形（Traffic Shaping）和速率限制（Rate Limiting）算法。它的工作原理如下：

1. **桶（Bucket）**：有一个固定容量的桶，用来存储令牌（Tokens）
2. **令牌生成**：以恒定速率向桶中添加令牌
3. **请求处理**：每个请求需要消耗一定数量的令牌才能被处理
4. **桶容量限制**：桶有最大容量，多余的令牌会被丢弃

## 特性

- **线程安全**：使用 `Mutex` 确保多线程环境下的安全访问
- **灵活的令牌消费**：
  - 即时消费（如果令牌不足则失败）
  - 阻塞消费（等待令牌生成）
  - 带超时的消费（在指定时间内等待令牌）
- **共享桶支持**：`ArcTokenBucket` 允许在多个线程间共享同一个桶
- **实时令牌查询**：可以查询当前可用令牌数量

## 使用方法

### 1. 基本用法

```rust
use token_bucket::TokenBucket;

// 创建一个容量为 10，每秒补充 2 个令牌的桶
let bucket = TokenBucket::new(10, 2.0);

// 尝试消费 5 个令牌
if bucket.try_consume(5) {
    println!("请求被处理");
} else {
    println!("请求被限流");
}
```

### 2. 带超时的消费

```rust
use std::time::Duration;
use token_bucket::TokenBucket;

let bucket = TokenBucket::new(5, 1.0);

// 尝试在 3 秒内消费 3 个令牌
match bucket.consume_with_timeout(3, Duration::from_secs(3)) {
    Ok(()) => println!("成功消费令牌"),
    Err(()) => println!("超时，无法消费令牌"),
}
```

### 3. 跨线程共享

```rust
use std::sync::Arc;
use std::thread;
use token_bucket::ArcTokenBucket;

// 创建一个可共享的令牌桶
let bucket = ArcTokenBucket::new(20, 5.0);
let bucket_clone = bucket.clone();

thread::spawn(move || {
    if bucket_clone.try_consume(3) {
        println!("线程中成功消费 3 个令牌");
    }
});
```

## 运行示例

```bash
cargo run
```

运行后会看到四个演示示例：
1. 基本令牌桶用法
2. 带超时的令牌桶
3. 跨线程共享令牌桶
4. 速率限制模拟

## 测试

```bash
cargo test
```

项目包含全面的测试用例来验证实现的正确性。

## 应用场景

令牌桶算法常用于：
- API 速率限制
- 网络流量控制
- 并发请求限制
- 资源访问频率控制

## 算法优势

- **爆发处理能力**：可以处理短时间内的请求爆发
- **稳定限制**：长期来看保持恒定的处理速率
- **灵活性**：可以根据需要调整桶容量和令牌生成速率