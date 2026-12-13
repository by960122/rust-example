//! 数字计算模块

pub mod calculator;
pub mod fizzbuzz;

// 重新导出，让外部可以直接使用 rust_demo::numbers::average 等
pub use calculator::{celsius_to_fahrenheit, average, average_simple, divide, quarter};
pub use fizzbuzz::fizzbuzz;
