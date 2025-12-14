#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_error_display() {
        let err = PromptError::InputReadFailed("EOF reached".to_string());
        assert_eq!(err.to_string(), "Failed to read input: EOF reached");
    }

    #[test]
    fn test_validation_error_display() {
        let err = ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "string".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "Field 'age': expected type number, got string"
        );
    }

    #[test]
    fn test_progress_error_display() {
        let err = ProgressError::StepOutOfRange {
            total_steps: 5,
            attempted_step: 10,
        };
        assert_eq!(
            err.to_string(),
            "Step 10 out of range (total steps: 5)"
        );
    }

    #[test]
    fn test_summary_error_display() {
        let err = SummaryError::NoResults;
        assert_eq!(err.to_string(), "No results to summarize");
    }
}

