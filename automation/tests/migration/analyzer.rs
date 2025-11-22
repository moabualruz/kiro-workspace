#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_codebase_path() {
        let result = LegacyCodebaseAnalyzer::analyze(Path::new("/nonexistent/path"));
        assert!(result.is_err());
    }
}

