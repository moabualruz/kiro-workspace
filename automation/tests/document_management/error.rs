#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_status_codes() {
        assert_eq!(DocumentError::invalid_format("test").status_code(), 400);
        assert_eq!(DocumentError::file_size_exceeded(100, 200).status_code(), 413);
        assert_eq!(DocumentError::empty_file().status_code(), 400);
        assert_eq!(DocumentError::not_found("123").status_code(), 404);
        assert_eq!(DocumentError::storage_error("test").status_code(), 500);
    }

    #[test]
    fn test_error_display() {
        let err = DocumentError::invalid_format("PDF only");
        assert!(err.to_string().contains("Invalid document format"));
    }
}

