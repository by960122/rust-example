//! # rust_example
//!
//! 一个用于练习 Rust 语言基础语法的项目。
//!
//! ## 模块结构
//!
//! - [`models::Book`] - 书籍数据模型
//! - [`utils`] - 工具函数
//! - [`numbers`] - 数字相关函数
//! - [`enums`] - 枚举类型
//! - [`concurrency`] - 并发编程练习
//! - [`logging`] - 日志练习（log + env_logger）
//!
//! ## 示例
//!
//! ```rust
//! use rust_example::models::Book;
//!
//! let book = Book::new("Rust 编程", 59.9);
//! println!("{:?}", book);
//! ```

pub mod concurrency;
pub mod enums;
pub mod logging;
pub mod models;
pub mod numbers;
pub mod utils;
