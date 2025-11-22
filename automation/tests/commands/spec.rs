#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spec_paths() {
        let spec_dir = PathBuf::from(".kiro/specs").join("test-project");
        assert_eq!(
            spec_dir.join("requirements.md").file_name().unwrap(),
            "requirements.md"
        );
        assert_eq!(spec_dir.join("design.md").file_name().unwrap(), "design.md");
        assert_eq!(spec_dir.join("tasks.md").file_name().unwrap(), "tasks.md");
    }
}

