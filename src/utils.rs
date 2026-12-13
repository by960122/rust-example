//! 工具函数模块

pub mod helpers;
pub mod word_count;

// 重新导出，让外部可以直接使用 rust_demo::utils::length 等
pub use helpers::{length, shout, get_grade_status, smallest, announce_longer, transform};
pub use word_count::{word_count, most_frequent};
