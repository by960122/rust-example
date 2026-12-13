//! 数字相关函数

/// 摄氏度转华氏度
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

/// 计算分数数组的平均值（使用手动计数）
/// 
/// 这是为了练习 Rust 基础语法而实现的"简单"版本
pub fn average_simple(scores: &[f64]) -> f64 {
    if scores.is_empty() {
        return 0.0;
    }
    let mut index_total: i32 = 0;
    let mut total: f64 = 0.0;
    for score in scores {
        index_total += 1;
        total += score;
    }
    total / index_total as f64
}

/// 计算分数数组的平均值（使用切片长度）
/// 
/// 这是更"Rust 风格"的实现方式
pub fn average(scores: &[f64]) -> f64 {
    if scores.is_empty() {
        return 0.0;
    }
    let total: f64 = scores.iter().sum();
    total / scores.len() as f64
}

/// 除法，除数为 0 时返回 Err（Result 练习）
pub fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("除数不能为0".to_string());
    }
    Ok(a / b)
}

/// 连续除以两次 2，用 ? 向上抛错（Result ? 练习）
pub fn quarter(a: f64) -> Result<f64, String> {
    let r: f64 = divide(a, 2 as f64)?;
    divide(r, 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celsius_to_fahrenheit() {
        assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < f64::EPSILON);
        assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < f64::EPSILON);
        assert!((celsius_to_fahrenheit(25.0) - 77.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_average_simple() {
        let scores = [85.0, 92.5, 78.0, 90.0];
        let avg = average_simple(&scores);
        assert!((avg - 86.375).abs() < f64::EPSILON);

        // 测试空数组
        assert_eq!(average_simple(&[]), 0.0);
    }

    #[test]
    fn test_average() {
        let scores = [85.0, 92.5, 78.0, 90.0];
        let avg = average(&scores);
        assert!((avg - 86.375).abs() < f64::EPSILON);

        // 测试空数组
        assert_eq!(average(&[]), 0.0);
    }

    #[test]
    fn test_divide() {
        assert_eq!(divide(10.0, 2.0), Ok(5.0));
        assert!(divide(10.0, 0.0).is_err());
    }

    #[test]
    fn test_quarter() {
        assert_eq!(quarter(100.0), Ok(25.0));
    }
}
