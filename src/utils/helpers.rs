//! 工具函数

/// 计算字符串长度
pub fn length(s: &str) -> usize {
    s.len()
}

/// 在字符串末尾添加 "!!!"
pub fn shout(s: &mut String) {
    s.push_str("!!!");
}

/// 判断成绩等级
pub fn get_grade_status(score: u8) -> &'static str {
    match score {
        90..=100 => "优秀",
        80..=89 => "良好",
        70..=79 => "中等",
        60..=69 => "及格",
        _ => "不及格",
    }
}

/// 找出切片中的最小元素（泛型 + PartialOrd 约束）
pub fn smallest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    if list.is_empty() {
        return None;
    }
    let mut min = list.first()?;
    for l in list {
        if l < min {
            min = l;
        }
    }
    Some(min)
}

/// 比较两个字符串长度，但只返回第一个（生命周期练习：'a 与 'b 独立）
pub fn announce_longer<'a, 'b>(a: &'a str, b: &'b str) -> &'a str {
    if b.len() > a.len() {
        println!("（{} 其实更长，但本函数只返回第一个）", b);
    }
    a // 只返回 a
}

/// 对切片每个元素应用闭包（泛型 + Fn 约束练习）
pub fn transform<F: Fn(i32) -> i32>(list: &[i32], f: F) -> Vec<i32> {
    list.iter().map(|x| f(*x)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_length() {
        let s = String::from("hello");
        assert_eq!(length(&s), 5);
    }

    #[test]
    fn test_shout() {
        let mut s = String::from("hello");
        let len_before = length(&s);
        shout(&mut s);
        assert_eq!(len_before, 5);
        assert_eq!(s, "hello!!!");
    }

    #[test]
    fn test_grade_status() {
        assert_eq!(get_grade_status(95), "优秀");
        assert_eq!(get_grade_status(85), "良好");
        assert_eq!(get_grade_status(75), "中等");
        assert_eq!(get_grade_status(65), "及格");
        assert_eq!(get_grade_status(59), "不及格");
    }

    #[test]
    fn test_smallest() {
        assert_eq!(smallest(&[10, 3, 7, 5]), Some(&3));
        assert_eq!(smallest(&["banana", "apple", "cherry"]), Some(&"apple"));
        assert_eq!(smallest::<i32>(&[]), None);
    }

    #[test]
    fn test_announce_longer() {
        let a = String::from("hello");
        let result;
        {
            let b = String::from("hi, longer string");
            result = announce_longer(&a, &b);
        } // b 提前 drop，返回值只依赖 a，依然合法
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_transform() {
        assert_eq!(transform(&[1, 2, 3], |x| x * 2), vec![2, 4, 6]);
        assert_eq!(transform(&[], |x| x + 1), Vec::<i32>::new());
    }
}
