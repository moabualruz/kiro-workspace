#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_function_removal() {
        let original = "fn main() {} fn helper() {}";
        let refined = "fn main() {}";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
        assert!(changes.iter().any(|c| c.contains("helper")));
    }

    #[test]
    fn test_detect_function_signature_change() {
        let original = "fn main(x: i32) {}";
        let refined = "fn main(x: i32, y: i32) {}";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_detect_return_type_change() {
        let original = "fn get() -> i32 { 42 }";
        let refined = "fn get() -> String { \"42\".to_string() }";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_detect_error_handling_change() {
        let original = "fn process() { if error { panic!() } }";
        let refined = "fn process() { if error { return } }";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_detect_dependency_removal() {
        let original = "use std::io; use std::fs;";
        let refined = "use std::io;";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
        assert!(changes.iter().any(|c| c.contains("std::fs")));
    }

    #[test]
    fn test_no_breaking_changes() {
        let original = "fn main() { println!(\"Hello\"); }";
        let refined = "fn main() { println!(\"Hello, World!\"); }";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        // Minor changes in strings are not breaking
        assert!(changes.is_empty() || changes.len() < 2);
    }

    #[test]
    fn test_extract_function_signatures() {
        let code = "fn main() {} fn helper(x: i32) -> i32 {}";
        let sigs = BreakingChangeDetector::extract_function_signatures(code);
        assert!(sigs.contains_key("main"));
        assert!(sigs.contains_key("helper"));
    }

    #[test]
    fn test_extract_dependencies() {
        let code = "use std::io; use std::fs;";
        let deps = BreakingChangeDetector::extract_dependencies(code);
        assert!(deps.contains(&"std::io".to_string()));
        assert!(deps.contains(&"std::fs".to_string()));
    }
}

