//! 日志练习（log 门面 + env_logger 后端）
//!
//! log 只提供日志宏（接口），不输出任何内容；
//! env_logger 是后端实现，负责真正打印和按级别过滤。

/// 初始化日志后端（整个进程只需调用一次，重复调用安全）
///
/// 默认级别 debug，可通过环境变量 RUST_LOG 覆盖，如 `RUST_LOG=warn`
pub fn init() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug"))
        .try_init(); // try_init 重复初始化只返回 Err，不会 panic
}

/// 五个日志级别各打一条，观察级别与过滤的关系
pub fn log_levels_demo() {
    log::trace!("trace: 最细粒度的跟踪信息");
    log::debug!("debug: 调试信息");
    log::info!("info: 常规运行信息");
    log::warn!("warn: 潜在问题警告");
    log::error!("error: 错误信息");
}

/// 解析正整数，各分支记录不同级别的日志（log 宏练习）
pub fn parse_positive(input: &str) -> Option<u32> {
    log::debug!("尝试解析: {}", input);
    match input.parse::<u32>() {
        Ok(0) => {
            log::warn!("{} 不是正数", input);
            None
        }
        Ok(n) => {
            log::info!("解析成功: {}", n);
            Some(n)
        }
        Err(e) => {
            log::error!("解析 {} 失败: {}", input, e);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 未初始化后端时 log 宏是空操作，不影响返回值断言

    #[test]
    fn test_parse_positive_ok() {
        assert_eq!(parse_positive("42"), Some(42));
        assert_eq!(parse_positive("1"), Some(1));
    }

    #[test]
    fn test_parse_positive_zero() {
        assert_eq!(parse_positive("0"), None);
    }

    #[test]
    fn test_parse_positive_invalid() {
        assert_eq!(parse_positive("abc"), None);
        assert_eq!(parse_positive("-3"), None); // u32 不接受负号
        assert_eq!(parse_positive(""), None);
    }
}