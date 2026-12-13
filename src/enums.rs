//! 枚举模块

pub mod traffic_light;

// 重新导出，让外部可以直接使用 rust_example::enums::TrafficLight
pub use traffic_light::{next, TrafficLight};
