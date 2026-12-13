//! 词频统计（HashMap entry 练习）

use std::collections::HashMap;

/// 统计文本中每个单词出现的次数
pub fn word_count(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// 找出出现次数最多的单词（max_by_key 练习）
pub fn most_frequent<'a>(counts: &HashMap<&'a str, usize>) -> Option<(&'a str, usize)> {
    counts.iter().max_by_key(|(_, c)| *c).map(|(w, c)| (*w, *c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count() {
        let counts = word_count("the quick brown fox the lazy dog the");
        assert_eq!(counts.get("the"), Some(&3));
        assert_eq!(counts.get("fox"), Some(&1));
        assert_eq!(counts.len(), 6);
    }

    #[test]
    fn test_word_count_empty() {
        assert!(word_count("").is_empty());
        assert!(word_count("   ").is_empty());
    }

    #[test]
    fn test_most_frequent() {
        let counts = word_count("the quick brown fox the lazy dog the");
        assert_eq!(most_frequent(&counts), Some(("the", 3)));
        assert_eq!(most_frequent(&HashMap::new()), None);
    }
}