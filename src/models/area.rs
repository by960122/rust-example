pub trait Area {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("面积 {:.2}", self.area())
    }
}

pub fn print_area(item: &impl Area) {
    println!("{}", item.describe());
}

#[derive(Debug)]
pub struct Circle {
    r: f64,
}

impl Circle {
    /// 创建一个指定半径的圆
    pub fn new(r: f64) -> Self {
        Self { r }
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.r * self.r
    }
}

#[derive(Debug)]
pub struct Square {
    side: f64,
}

impl Square {
    /// 创建一个指定边长的正方形
    pub fn new(side: f64) -> Self {
        Self { side }
    }
}

impl Area for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_area() {
        let circle = Circle::new(2.0);
        assert!((circle.area() - 12.56636).abs() < 1e-4);
    }

    #[test]
    fn test_square_area() {
        let square = Square::new(3.0);
        assert_eq!(square.area(), 9.0);
    }

    #[test]
    fn test_describe_default_method() {
        // describe 是 trait 默认方法，未重写时直接可用
        let square = Square::new(3.0);
        assert_eq!(square.describe(), "面积 9.00");
    }
}
