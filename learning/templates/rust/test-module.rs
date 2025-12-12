// Template: Test Module
// Use this template when organizing tests for your module
// Replace {{ModuleName}} with your module name

/// Module being tested
pub mod {{module_name}} {
    /// Function to test
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    /// Function with error handling
    pub fn divide(a: i32, b: i32) -> Result<i32, String> {
        if b == 0 {
            Err("Division by zero".to_string())
        } else {
            Ok(a / b)
        }
    }

    /// Function with validation
    pub fn validate_email(email: &str) -> bool {
        email.contains('@') && email.contains('.')
    }

    /// Async function
    pub async fn fetch_data(id: u64) -> Result<String, String> {
        if id == 0 {
            Err("Invalid ID".to_string())
        } else {
            Ok(format!("Data for ID {}", id))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{{module_name}}::*;

    // ============ Unit Tests ============

    #[test]
    fn test_add_positive_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_add_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }

    #[test]
    fn test_add_mixed_numbers() {
        assert_eq!(add(5, -3), 2);
    }

    // ============ Error Handling Tests ============

    #[test]
    fn test_divide_success() {
        assert_eq!(divide(10, 2), Ok(5));
    }

    #[test]
    fn test_divide_by_zero() {
        assert!(divide(10, 0).is_err());
        assert_eq!(divide(10, 0), Err("Division by zero".to_string()));
    }

    // ============ Validation Tests ============

    #[test]
    fn test_validate_email_valid() {
        assert!(validate_email("user@example.com"));
    }

    #[test]
    fn test_validate_email_invalid_no_at() {
        assert!(!validate_email("userexample.com"));
    }

    #[test]
    fn test_validate_email_invalid_no_dot() {
        assert!(!validate_email("user@example"));
    }

    #[test]
    fn test_validate_email_empty() {
        assert!(!validate_email(""));
    }

    // ============ Async Tests ============

    #[tokio::test]
    async fn test_fetch_data_valid_id() {
        let result = fetch_data(1).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Data for ID 1");
    }

    #[tokio::test]
    async fn test_fetch_data_invalid_id() {
        let result = fetch_data(0).await;
        assert!(result.is_err());
    }

    // ============ Parameterized Tests ============

    #[test]
    fn test_add_multiple_cases() {
        let test_cases = vec![
            (1, 1, 2),
            (0, 0, 0),
            (-1, 1, 0),
            (100, 200, 300),
        ];

        for (a, b, expected) in test_cases {
            assert_eq!(add(a, b), expected, "Failed for add({}, {})", a, b);
        }
    }

    // ============ Integration-style Tests ============

    #[test]
    fn test_workflow() {
        // Test a workflow combining multiple functions
        let result1 = add(10, 5);
        assert_eq!(result1, 15);

        let result2 = divide(result1, 3);
        assert!(result2.is_ok());
        assert_eq!(result2.unwrap(), 5);
    }

    // ============ Panic Tests ============

    #[test]
    #[should_panic]
    fn test_panic_on_invalid_input() {
        let _result = divide(10, 0).expect("Should panic");
    }

    // ============ Ignored Tests ============

    #[test]
    #[ignore]
    fn test_slow_operation() {
        // This test is ignored by default
        // Run with: cargo test -- --ignored
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
}

// ============ Doc Tests ============

/// Add two numbers together.
///
/// # Examples
///
/// ```
/// # use {{module_name}}::add;
/// assert_eq!(add(2, 3), 5);
/// ```
pub fn add_documented(a: i32, b: i32) -> i32 {
    a + b
}
