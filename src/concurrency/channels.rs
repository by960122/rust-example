//! 多生产者单消费者管道（mpsc::channel 练习）

use std::sync::mpsc;
use std::thread;

/// 启动 producers 个线程，各自发送 index * 10, 接收端汇总求和
pub fn channel_sum(producers: i32) -> i32 {
    let (tx, rx) = mpsc::channel();
    for index in 1..=producers {
        let sender = tx.clone();
        thread::spawn(move || sender.send(index * 10).unwrap());
    }
    drop(tx); // 必须丢弃原始发送端, 否则 rx.iter() 不会结束
    rx.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_channel_sum() {
        assert_eq!(channel_sum(3), 60); // 10 + 20 + 30
        assert_eq!(channel_sum(1), 10);
    }

    #[test]
    fn test_channel_sum_no_producers() {
        assert_eq!(channel_sum(0), 0);
    }
}