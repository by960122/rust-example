//! 多线程分段求和（thread::spawn + join 练习）

use std::thread;

/// 两个线程分别计算 1..=mid 与 mid+1..=end 的和,再合并结果
pub fn parallel_sum(mid: i32, end: i32) -> i32 {
    let sum1 = thread::spawn(move || {
        let mut total = 0;
        for num in 1..=mid {
            total += num;
        }
        total
    });
    let sum2 = thread::spawn(move || (mid + 1..=end).sum::<i32>());
    sum1.join().unwrap() + sum2.join().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum() {
        assert_eq!(parallel_sum(50, 100), 5050);
        assert_eq!(parallel_sum(5, 10), 55);
    }

    #[test]
    fn test_parallel_sum_single() {
        assert_eq!(parallel_sum(1, 1), 1);
    }
}