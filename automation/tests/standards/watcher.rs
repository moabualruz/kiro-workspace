#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_standards_file() {
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.md"
        )));
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.yaml"
        )));
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.yml"
        )));
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.toml"
        )));
        assert!(!StandardsFileWatcher::is_standards_file(Path::new(
            "test.txt"
        )));
        assert!(!StandardsFileWatcher::is_standards_file(Path::new(
            "test.rs"
        )));
    }
}

