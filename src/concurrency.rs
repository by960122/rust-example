//! 并发编程模块

pub mod channels;
pub mod shared_state;
pub mod threads;

// 重新导出,让外部可以直接使用 rust_example::concurrency::parallel_sum 等
pub use channels::channel_sum;
pub use shared_state::shared_collect;
pub use threads::parallel_sum;