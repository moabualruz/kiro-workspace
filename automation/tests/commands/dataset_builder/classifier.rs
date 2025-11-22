#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn create_test_file(path: &str, content: &str) -> ScannedFile {
        ScannedFile {
            path: PathBuf::from(path),
            content: content.to_string(),
            relative_path: path.to_string(),
        }
    }

    #[test]
    fn test_classify_boilerplate() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("boilerplates/rust-axum/src/main.rs", "// content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Boilerplate);
        assert!(classified.instruction.contains("boilerplate"));
        assert!(classified
            .instruction
            .contains("boilerplates/rust-axum/src/main.rs"));
    }

    #[test]
    fn test_classify_framework_template() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file(
            "language_ecosystem_boilerplate_templates/nestjs/controller.ts",
            "// content",
        );
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::FrameworkTemplate);
        assert!(classified.instruction.contains("framework-specific"));
    }

    #[test]
    fn test_classify_best_practice() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("best-practices/security/auth.md", "# Auth");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::BestPractice);
        assert!(classified.instruction.contains("best-practice"));
    }

    #[test]
    fn test_classify_example() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("examples/api/user.rs", "// example");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Example);
        assert!(classified.instruction.contains("example patterns"));
    }

    #[test]
    fn test_classify_template() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("templates/component.tsx", "// template");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Template);
        assert!(classified.instruction.contains("template"));
    }

    #[test]
    fn test_classify_auto_correction_logic() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("rust-auto-correction/rules.rs", "// rules");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::AutoCorrectionLogic);
        assert!(classified.instruction.contains("auto-correction"));
    }

    #[test]
    fn test_classify_workspace_population_rule() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("automated_workspace_population/setup.sh", "#!/bin/bash");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::WorkspacePopulationRule);
        assert!(classified.instruction.contains("project structures"));
    }

    #[test]
    fn test_classify_design_analysis_example() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file(".kiro/specs/feature/design.md", "# Design");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::DesignAnalysisExample);
        assert!(classified
            .instruction
            .contains("requirements, design, and tasks"));
    }

    #[test]
    fn test_classify_design_analysis() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("docs/analysis/architecture.md", "# Architecture");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::DesignAnalysis);
        assert!(classified.instruction.contains("requirements, analysis"));
    }

    #[test]
    fn test_classify_unknown() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("random/unknown.txt", "content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Unknown);
        assert!(classified.instruction.contains("Review and categorize"));
    }

    #[test]
    fn test_case_insensitive_matching() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        // Test with uppercase path
        let file = create_test_file("BOILERPLATES/Rust-Axum/SRC/Main.rs", "// content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Boilerplate);
    }

    #[test]
    fn test_windows_path_separators() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        // Test with Windows-style backslashes
        let file = create_test_file("boilerplates\\rust-axum\\src\\main.rs", "// content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Boilerplate);
    }

    #[test]
    fn test_classify_batch() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let files = vec![
            create_test_file("boilerplates/rust/main.rs", "// rust"),
            create_test_file("best-practices/coding.md", "# Coding"),
            create_test_file("unknown/file.txt", "content"),
        ];

        let result = classifier.classify(files);

        assert_eq!(result.classified.len(), 3);
        assert_eq!(result.unknown_files.len(), 1);
        assert_eq!(result.unknown_files[0], "unknown/file.txt");
    }

    #[test]
    fn test_classify_batch_all_known() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let files = vec![
            create_test_file("boilerplates/rust/main.rs", "// rust"),
            create_test_file("examples/api/user.rs", "// example"),
        ];

        let result = classifier.classify(files);

        assert_eq!(result.classified.len(), 2);
        assert_eq!(result.unknown_files.len(), 0);
    }

    #[test]
    fn test_instruction_path_replacement() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let path = "boilerplates/rust-axum/src/main.rs";
        let instruction = classifier.generate_instruction(&FileType::Boilerplate, path);

        assert!(instruction.contains(path));
        assert!(!instruction.contains("{path}"));
    }

    #[test]
    fn test_determine_type_order_matters() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        // If a path matches multiple patterns, the first one should win
        // In this case, .kiro/specs/ should match before any other pattern
        let file_type = classifier.determine_type(".kiro/specs/feature/design.md");
        assert_eq!(file_type, FileType::DesignAnalysisExample);
    }
}

