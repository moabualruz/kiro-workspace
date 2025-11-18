/// Legacy codebase analyzer
///
/// Analyzes legacy codebases to detect technology stack, architecture pattern,
/// and file structure.
use super::error::{MigrationError, MigrationResult};
use super::{ArchitecturePattern, CodebaseAnalysis, FileStructureSummary, TechnologyStack};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Analyzes legacy codebases
pub struct LegacyCodebaseAnalyzer;

impl LegacyCodebaseAnalyzer {
    /// Analyze a legacy codebase
    pub fn analyze(codebase_path: &Path) -> MigrationResult<CodebaseAnalysis> {
        if !codebase_path.exists() {
            return Err(MigrationError::InvalidCodebasePath(
                codebase_path.to_path_buf(),
            ));
        }

        // Scan file structure
        let file_structure = Self::scan_file_structure(codebase_path)?;

        // Detect technology stack
        let technology_stack = Self::detect_technology_stack(codebase_path, &file_structure)?;

        // Detect architecture pattern
        let architecture = Self::detect_architecture(&file_structure, &technology_stack);

        // Calculate confidence based on detection results
        let confidence = Self::calculate_confidence(&technology_stack, &architecture);

        Ok(CodebaseAnalysis {
            technology_stack,
            architecture,
            domain_models: Vec::new(), // Will be populated by DomainModelExtractor
            apis: Vec::new(),          // Will be populated by APIExtractor
            file_structure,
            confidence,
        })
    }

    /// Scan file structure of codebase
    fn scan_file_structure(codebase_path: &Path) -> MigrationResult<FileStructureSummary> {
        let mut total_files = 0;
        let mut source_files = 0;
        let mut test_files = 0;
        let mut config_files = Vec::new();
        let mut entry_points = Vec::new();

        Self::walk_directory(codebase_path, &mut |path: &Path| {
            total_files += 1;

            let file_name = path.file_name().unwrap_or_default().to_string_lossy();
            let extension = path.extension().unwrap_or_default().to_string_lossy();

            // Count source files
            if matches!(
                extension.as_ref(),
                "ts" | "tsx" | "js" | "jsx" | "py" | "java" | "go" | "rs" | "kt" | "php"
            ) {
                source_files += 1;

                // Check for entry points
                if matches!(
                    file_name.as_ref(),
                    "main.ts"
                        | "main.js"
                        | "index.ts"
                        | "index.js"
                        | "app.ts"
                        | "app.js"
                        | "server.ts"
                        | "server.js"
                        | "main.py"
                        | "app.py"
                        | "Main.java"
                        | "main.go"
                        | "main.rs"
                ) {
                    entry_points.push(path.to_string_lossy().to_string());
                }
            }

            // Count test files
            if file_name.contains("test") || file_name.contains("spec") {
                test_files += 1;
            }

            // Track config files
            if matches!(
                file_name.as_ref(),
                "package.json"
                    | "tsconfig.json"
                    | "webpack.config.js"
                    | "babel.config.js"
                    | "jest.config.js"
                    | "pyproject.toml"
                    | "setup.py"
                    | "requirements.txt"
                    | "pom.xml"
                    | "build.gradle"
                    | "Cargo.toml"
                    | "go.mod"
                    | "Dockerfile"
                    | ".env"
                    | ".env.example"
            ) {
                config_files.push(file_name.to_string());
            }
        })?;

        Ok(FileStructureSummary {
            total_files,
            source_files,
            test_files,
            config_files,
            entry_points,
        })
    }

    /// Detect technology stack
    fn detect_technology_stack(
        codebase_path: &Path,
        file_structure: &FileStructureSummary,
    ) -> MigrationResult<TechnologyStack> {
        let mut language = String::from("unknown");
        let mut framework = None;
        let mut database = None;
        let mut orm = None;
        let mut api_style = Vec::new();
        let mut other_technologies = Vec::new();

        // Detect language from file extensions
        let mut file_counts: HashMap<String, usize> = HashMap::new();
        Self::walk_directory(codebase_path, &mut |path: &Path| {
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy().to_string();
                *file_counts.entry(ext_str).or_insert(0) += 1;
            }
        })?;

        // Determine primary language
        if let Some((ext, _)) = file_counts.iter().max_by_key(|(_, count)| *count) {
            language = match ext.as_str() {
                "ts" | "tsx" => "typescript".to_string(),
                "js" | "jsx" => "javascript".to_string(),
                "py" => "python".to_string(),
                "java" => "java".to_string(),
                "go" => "go".to_string(),
                "rs" => "rust".to_string(),
                "kt" => "kotlin".to_string(),
                "php" => "php".to_string(),
                _ => "unknown".to_string(),
            };
        }

        // Detect framework and technologies from config files
        for config_file in &file_structure.config_files {
            match config_file.as_str() {
                "package.json" => {
                    if let Ok(content) = fs::read_to_string(codebase_path.join(config_file)) {
                        if content.contains("nestjs") || content.contains("@nestjs") {
                            framework = Some("nestjs".to_string());
                        } else if content.contains("express") {
                            framework = Some("express".to_string());
                        } else if content.contains("react") {
                            other_technologies.push("react".to_string());
                        } else if content.contains("vue") {
                            other_technologies.push("vue".to_string());
                        }

                        if content.contains("typeorm") {
                            orm = Some("typeorm".to_string());
                        } else if content.contains("sequelize") {
                            orm = Some("sequelize".to_string());
                        }

                        if content.contains("apollo") || content.contains("graphql") {
                            api_style.push("graphql".to_string());
                        }

                        if content.contains("postgresql") || content.contains("pg") {
                            database = Some("postgresql".to_string());
                        } else if content.contains("mongodb") {
                            database = Some("mongodb".to_string());
                        }
                    }
                }
                "pyproject.toml" | "setup.py" | "requirements.txt" => {
                    if let Ok(content) = fs::read_to_string(codebase_path.join(config_file)) {
                        if content.contains("django") {
                            framework = Some("django".to_string());
                        } else if content.contains("fastapi") {
                            framework = Some("fastapi".to_string());
                        } else if content.contains("flask") {
                            framework = Some("flask".to_string());
                        }

                        if content.contains("sqlalchemy") {
                            orm = Some("sqlalchemy".to_string());
                        }

                        if content.contains("postgresql") {
                            database = Some("postgresql".to_string());
                        } else if content.contains("mongodb") {
                            database = Some("mongodb".to_string());
                        }
                    }
                }
                "pom.xml" => {
                    if let Ok(content) = fs::read_to_string(codebase_path.join(config_file)) {
                        if content.contains("spring-boot") {
                            framework = Some("spring-boot".to_string());
                        }

                        if content.contains("hibernate") {
                            orm = Some("hibernate".to_string());
                        }
                    }
                }
                "go.mod" => {
                    if let Ok(content) = fs::read_to_string(codebase_path.join(config_file)) {
                        if content.contains("gin") {
                            framework = Some("gin".to_string());
                        } else if content.contains("echo") {
                            framework = Some("echo".to_string());
                        }
                    }
                }
                "Cargo.toml" => {
                    if let Ok(content) = fs::read_to_string(codebase_path.join(config_file)) {
                        if content.contains("actix") {
                            framework = Some("actix".to_string());
                        } else if content.contains("axum") {
                            framework = Some("axum".to_string());
                        }
                    }
                }
                _ => {}
            }
        }

        // Default to REST if no API style detected
        if api_style.is_empty() {
            api_style.push("rest".to_string());
        }

        Ok(TechnologyStack {
            language,
            framework,
            database,
            orm,
            api_style,
            other_technologies,
        })
    }

    /// Detect architecture pattern
    fn detect_architecture(
        file_structure: &FileStructureSummary,
        technology_stack: &TechnologyStack,
    ) -> ArchitecturePattern {
        // Simple heuristics for architecture detection
        // This is a basic implementation that can be enhanced

        // If many entry points, likely microservices
        if file_structure.entry_points.len() > 3 {
            return ArchitecturePattern::Microservices;
        }

        // If framework is microservices-oriented
        if let Some(ref framework) = technology_stack.framework {
            if framework.contains("nest") || framework.contains("spring") {
                return ArchitecturePattern::Layered;
            }
        }

        // Default to monolith
        ArchitecturePattern::Monolith
    }

    /// Calculate confidence score
    fn calculate_confidence(
        technology_stack: &TechnologyStack,
        _architecture: &ArchitecturePattern,
    ) -> f64 {
        let mut confidence: f64 = 0.5; // Base confidence

        // Increase confidence if language is detected
        if technology_stack.language != "unknown" {
            confidence += 0.2;
        }

        // Increase confidence if framework is detected
        if technology_stack.framework.is_some() {
            confidence += 0.15;
        }

        // Increase confidence if database is detected
        if technology_stack.database.is_some() {
            confidence += 0.1;
        }

        // Increase confidence if ORM is detected
        if technology_stack.orm.is_some() {
            confidence += 0.05;
        }

        confidence.min(1.0)
    }

    /// Walk directory recursively
    fn walk_directory<F>(path: &Path, callback: &mut F) -> MigrationResult<()>
    where
        F: FnMut(&Path),
    {
        if path.is_file() {
            callback(path);
            return Ok(());
        }

        if path.is_dir() {
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                let path = entry.path();

                // Skip hidden directories and common exclusions
                if let Some(name) = path.file_name() {
                    let name_str = name.to_string_lossy();
                    if name_str.starts_with('.')
                        || matches!(
                            name_str.as_ref(),
                            "node_modules" | "target" | "dist" | "build" | "__pycache__"
                        )
                    {
                        continue;
                    }
                }

                if path.is_dir() {
                    Self::walk_directory(&path, callback)?;
                } else {
                    callback(&path);
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_codebase_path() {
        let result = LegacyCodebaseAnalyzer::analyze(Path::new("/nonexistent/path"));
        assert!(result.is_err());
    }
}
