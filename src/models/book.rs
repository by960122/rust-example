//! Book 数据模型定义

/// 书籍信息模型
#[derive(Debug, Clone)]
pub struct Book {
    /// 书籍标题
    pub title: String,
    /// 书籍价格
    pub price: f64,
}

impl Book {
    /// 创建一个新的书籍实例
    pub fn new(title: &str, price: f64) -> Self {
        Self {
            title: title.to_string(),
            price,
        }
    }

    /// 计算折扣后的价格
    pub fn discounted_price(&self, rate: f64) -> f64 {
        self.price * rate
    }

    /// 更新书籍标题
    pub fn rename(&mut self, new_title: &str) {
        self.title = new_title.to_string();
    }

    /// 更新书籍价格
    pub fn set_price(&mut self, price: f64) {
        self.price = price;
    }
}

impl Default for Book {
    fn default() -> Self {
        Self {
            title: String::from("默认书籍"),
            price: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_book_creation() {
        let book = Book::new("Rust 入门", 59.9);
        assert_eq!(book.title, "Rust 入门");
        assert_eq!(book.price, 59.9);
    }

    #[test]
    fn test_discounted_price() {
        let book = Book::new("Rust 入门", 100.0);
        assert_eq!(book.discounted_price(0.8), 80.0);
        assert_eq!(book.discounted_price(0.9), 90.0);
    }

    #[test]
    fn test_book_rename() {
        let mut book = Book::new("旧书名", 50.0);
        book.rename("新书名");
        assert_eq!(book.title, "新书名");
    }
}
