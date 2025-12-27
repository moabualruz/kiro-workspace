use regex::Regex;
use std::collections::HashMap;

pub mod Wildcard {
    pub fn matches(s: &str, pattern: &str) -> bool {
        let escaped = regex::escape(pattern)
            .replace("\\*", ".*")
            .replace("\\?", ".");

        let regex_pattern = format!("^{}$", escaped);
        if let Ok(regex) = Regex::new(&regex_pattern) {
            regex.is_match(s)
        } else {
            false
        }
    }

    pub fn all<T: Clone>(input: &str, patterns: &HashMap<String, T>) -> Option<T> {
        let mut sorted_patterns: Vec<_> = patterns.iter().collect();
        sorted_patterns.sort_by(|(a, _), (b, _)| {
            match a.len().cmp(&b.len()) {
                std::cmp::Ordering::Equal => a.cmp(b),
                other => other,
            }
        });

        for (pattern, value) in sorted_patterns {
            if matches(input, pattern) {
                return Some(value.clone());
            }
        }

        None
    }

    #[derive(Debug)]
    pub struct StructuredInput<'a> {
        pub head: &'a str,
        pub tail: &'a [String],
    }

    pub fn all_structured<T: Clone>(input: &StructuredInput, patterns: &HashMap<String, T>) -> Option<T> {
        let mut sorted_patterns: Vec<_> = patterns.iter().collect();
        sorted_patterns.sort_by(|(a, _), (b, _)| {
            match a.len().cmp(&b.len()) {
                std::cmp::Ordering::Equal => a.cmp(b),
                other => other,
            }
        });

        for (pattern, value) in sorted_patterns {
            let parts: Vec<&str> = pattern.split_whitespace().collect();
            if !matches(input.head, parts[0]) {
                continue;
            }

            if parts.len() == 1 || match_sequence(input.tail, &parts[1..]) {
                return Some(value.clone());
            }
        }

        None
    }

    fn match_sequence(items: &[String], patterns: &[&str]) -> bool {
        if patterns.is_empty() {
            return true;
        }

        let (pattern, rest) = patterns.split_first().unwrap();

        if *pattern == "*" {
            return match_sequence(items, rest);
        }

        for (i, item) in items.iter().enumerate() {
            if matches(item, pattern) && match_sequence(&items[i + 1..], rest) {
                return true;
            }
        }

        false
    }
}
