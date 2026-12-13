//! 多线程共享状态（Arc + Mutex 练习）

use std::sync::{Arc, Mutex};
use std::thread;

/// count 个线程向共享 Vec 写入各自的 id，全部结束后返回排序结果
pub fn shared_collect(count: i32) -> Vec<i32> {
    let data = Arc::new(Mutex::new(Vec::new()));
    let mut handlers = Vec::new();
    for id in 0..count {
        let d = Arc::clone(&data);
        let h = thread::spawn(move || {
            let mut guard = d.lock().unwrap();
            guard.push(id);
        });
        handlers.push(h);
    }
    for h in handlers {
        h.join().unwrap();
    }
    let mut result = data.lock().unwrap();
    result.sort(); // 线程写入顺序不确定,排序后才有确定结果
    result.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shared_collect() {
        assert_eq!(shared_collect(5), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_shared_collect_empty() {
        assert_eq!(shared_collect(0), Vec::<i32>::new());
    }
}