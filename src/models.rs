//! Book 模型模块

mod area;
pub mod book;
mod speak;

// 重新导出，让外部可以直接使用 rust_demo::models::Book
pub use area::Area;
pub use area::Circle;
pub use area::Square;
pub use book::Book;
pub use speak::Speak;
pub use speak::Cat;
pub use speak::Dog;

pub use area::print_area;
