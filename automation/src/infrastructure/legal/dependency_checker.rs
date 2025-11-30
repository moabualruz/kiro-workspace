use crate::infrastructure::legal::error::{LegalError, LegalResult};
use crate::infrastructure::legal::file_scanner::FileScanner;
use crate::infrastructure::legal::traits::DependencyChecker;
use crate::infrastructure::legal::types::{
    CompatibilityLevel, CompatibilityReport, Dependency, IncompatibilityDetail, LicenseType,
};
use std::path::Path;

/// Implementation of dependency license checking
pub struct DependencyCheckerImpl;

impl DependencyChecker for DependencyCheckerImpl {
    fn extract_dependencies(&self, project_root: &Path) -> LegalResult<Vec<Dependency>> {
        let manifests = FileScanner::scan_manifests(project_root)?;

        let mut all_dependencies = Vec::new();

        for manifest_path in manifests {
            if let Some(file_name) = manifest_path.file_name() {
                if let Some(name_str) = file_name.to_str() {
                    let deps = match name_str {
                        "Cargo.toml" => Self::extract_cargo_dependencies(&manifest_path)?,
                        "package.json" => Self::extract_npm_dependencies(&manifest_path)?,
                        "package-lock.json" => Self::extract_npm_lock_dependencies(&manifest_path)?,
                        "yarn.lock" => Self::extract_yarn_dependencies(&manifest_path)?,
                        "requirements.txt" => Self::extract_pip_dependencies(&manifest_path)?,
                        "setup.py" | "pyproject.toml" => {
                            Self::extract_python_dependencies(&manifest_path)?
                        },
                        "go.mod" => Self::extract_go_dependencies(&manifest_path)?,
                        "pom.xml" => Self::extract_maven_dependencies(&manifest_path)?,
                        "build.gradle" | "build.gradle.kts" => {
                            Self::extract_gradle_dependencies(&manifest_path)?
                        },
                        "composer.json" => Self::extract_composer_dependencies(&manifest_path)?,
                        "pubspec.yaml" => Self::extract_dart_dependencies(&manifest_path)?,
                        _ => Vec::new(),
                    };

                    all_dependencies.extend(deps);
                }
            }
        }

        // Remove duplicates
        all_dependencies.sort_by(|a, b| a.name.cmp(&b.name));
        all_dependencies.dedup_by(|a, b| a.name == b.name);

        Ok(all_dependencies)
    }

    fn check_license_compatibility(
        &self,
        deps: &[Dependency],
        project_license: &LicenseType,
    ) -> LegalResult<CompatibilityReport> {
        let mut compatible_count = 0;
        let mut incompatible_count = 0;
        let mut incompatibilities = Vec::new();

        let project_compat_level = Self::get_compatibility_level(project_license);

        for dep in deps {
            if let Some(license_str) = &dep.license {
                let dep_license_type = LicenseType::from_str(license_str);
                let dep_compat_level = Self::get_compatibility_level(&dep_license_type);

                if Self::is_compatible(project_compat_level, dep_compat_level) {
                    compatible_count += 1;
                } else {
                    incompatible_count += 1;
                    incompatibilities.push(IncompatibilityDetail {
                        dependency: dep.name.clone(),
                        dependency_license: license_str.clone(),
                        project_license: project_license.display_name().to_string(),
                        reason: Self::get_incompatibility_reason(
                            project_compat_level,
                            dep_compat_level,
                        ),
                    });
                }
            }
        }

        Ok(CompatibilityReport {
            compatible_count,
            incompatible_count,
            incompatibilities,
        })
    }
}

impl DependencyCheckerImpl {
    fn extract_cargo_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('[') || line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some(eq_pos) = line.find('=') {
                let name = line[..eq_pos].trim().to_string();
                deps.push(Dependency {
                    name,
                    version: String::new(),
                    license: None,
                });
            }
        }

        Ok(deps)
    }

    fn extract_npm_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(dependencies) = json.get("dependencies").and_then(|v| v.as_object()) {
                for (name, _) in dependencies {
                    deps.push(Dependency {
                        name: name.clone(),
                        version: String::new(),
                        license: None,
                    });
                }
            }
        }

        Ok(deps)
    }

    fn extract_npm_lock_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        Self::extract_npm_dependencies(path)
    }

    fn extract_yarn_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        for line in content.lines() {
            if line.starts_with('"') && line.contains('@') {
                if let Some(at_pos) = line.find('@') {
                    let name = line[1..at_pos].to_string();
                    if !name.is_empty() && !deps.iter().any(|d: &Dependency| d.name == name) {
                        deps.push(Dependency {
                            name,
                            version: String::new(),
                            license: None,
                        });
                    }
                }
            }
        }

        Ok(deps)
    }

    fn extract_pip_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let name = if let Some(op_pos) = line.find(['=', '<', '>', '!', '~']) {
                line[..op_pos].trim().to_string()
            } else {
                line.to_string()
            };

            if !name.is_empty() {
                deps.push(Dependency {
                    name,
                    version: String::new(),
                    license: None,
                });
            }
        }

        Ok(deps)
    }

    fn extract_python_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        let mut in_deps = false;

        for line in content.lines() {
            let line = line.trim();

            if line.contains("dependencies") || line.contains("requires") {
                in_deps = true;
                continue;
            }

            if in_deps {
                if line.starts_with('[') || line.starts_with('{') {
                    continue;
                }
                if line.starts_with(']') || line.starts_with('}') {
                    in_deps = false;
                    continue;
                }

                let name = if let Some(op_pos) = line.find(|c| {
                    c == '='
                        || c == '<'
                        || c == '>'
                        || c == '!'
                        || c == '~'
                        || c == '"'
                        || c == '\''
                        || c == ','
                        || c == ']'
                }) {
                    line[..op_pos]
                        .trim()
                        .trim_matches(|c| c == '"' || c == '\'')
                        .to_string()
                } else {
                    line.trim_matches(|c| c == '"' || c == '\'' || c == ',')
                        .to_string()
                };

                if !name.is_empty() && !name.starts_with('#') {
                    deps.push(Dependency {
                        name,
                        version: String::new(),
                        license: None,
                    });
                }
            }
        }

        Ok(deps)
    }

    fn extract_go_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with("require") {
                continue;
            }
            if line.is_empty() || line.starts_with('(') || line.starts_with(')') {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if !parts.is_empty() {
                deps.push(Dependency {
                    name: parts[0].to_string(),
                    version: parts.get(1).map(|s| s.to_string()).unwrap_or_default(),
                    license: None,
                });
            }
        }

        Ok(deps)
    }

    fn extract_maven_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        let mut in_deps = false;

        for line in content.lines() {
            if line.contains("<dependencies>") {
                in_deps = true;
                continue;
            }
            if line.contains("</dependencies>") {
                in_deps = false;
                continue;
            }

            if in_deps && line.contains("<artifactId>") {
                if let Some(start) = line.find('>') {
                    if let Some(end) = line.rfind('<') {
                        if end > start {
                            let name = line[start + 1..end].trim().to_string();
                            if !name.is_empty() {
                                deps.push(Dependency {
                                    name,
                                    version: String::new(),
                                    license: None,
                                });
                            }
                        }
                    }
                }
            }
        }

        Ok(deps)
    }

    fn extract_gradle_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        for line in content.lines() {
            let line = line.trim();
            if (line.contains("implementation")
                || line.contains("api")
                || line.contains("testImplementation"))
                && line.contains('"')
            {
                if let Some(start) = line.find('"') {
                    if let Some(end) = line.rfind('"') {
                        if end > start {
                            let dep_str = &line[start + 1..end];
                            let parts: Vec<&str> = dep_str.split(':').collect();
                            if !parts.is_empty() {
                                deps.push(Dependency {
                                    name: parts[0].to_string(),
                                    version: parts
                                        .get(1)
                                        .map(|s| s.to_string())
                                        .unwrap_or_default(),
                                    license: None,
                                });
                            }
                        }
                    }
                }
            }
        }

        Ok(deps)
    }

    fn extract_composer_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(require) = json.get("require").and_then(|v| v.as_object()) {
                for (name, _) in require {
                    if !name.starts_with("php") {
                        deps.push(Dependency {
                            name: name.clone(),
                            version: String::new(),
                            license: None,
                        });
                    }
                }
            }
        }

        Ok(deps)
    }

    fn extract_dart_dependencies(path: &Path) -> LegalResult<Vec<Dependency>> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LegalError::FileReadError(path.to_path_buf(), e.to_string()))?;

        let mut deps = Vec::new();
        let mut in_deps = false;

        for line in content.lines() {
            let line = line.trim();

            if line.starts_with("dependencies:") {
                in_deps = true;
                continue;
            }

            if in_deps && line.starts_with("dev_dependencies:") {
                in_deps = false;
            }

            if in_deps
                && !line.starts_with("dependencies:")
                && !line.is_empty()
                && !line.starts_with('#')
            {
                let name = if let Some(colon_pos) = line.find(':') {
                    line[..colon_pos].trim().to_string()
                } else {
                    line.to_string()
                };

                if !name.is_empty() {
                    deps.push(Dependency {
                        name,
                        version: String::new(),
                        license: None,
                    });
                }
            }
        }

        Ok(deps)
    }

    fn get_compatibility_level(license: &LicenseType) -> CompatibilityLevel {
        match license {
            LicenseType::MIT
            | LicenseType::Apache2
            | LicenseType::BSD2
            | LicenseType::BSD3
            | LicenseType::ISC => CompatibilityLevel::Permissive,
            LicenseType::LGPL2 | LicenseType::LGPL3 => CompatibilityLevel::WeakCopyleft,
            LicenseType::GPL2 | LicenseType::GPL3 | LicenseType::AGPL3 => {
                CompatibilityLevel::StrongCopyleft
            },
            LicenseType::MPL2 => CompatibilityLevel::WeakCopyleft,
            LicenseType::Unknown => CompatibilityLevel::Unknown,
        }
    }

    fn is_compatible(project_level: CompatibilityLevel, dep_level: CompatibilityLevel) -> bool {
        matches!(
            (project_level, dep_level),
            (CompatibilityLevel::Unknown, _)
                | (_, CompatibilityLevel::Unknown)
                | (CompatibilityLevel::Permissive, _)
                | (
                    CompatibilityLevel::WeakCopyleft,
                    CompatibilityLevel::Permissive
                )
                | (
                    CompatibilityLevel::WeakCopyleft,
                    CompatibilityLevel::WeakCopyleft
                )
                | (
                    CompatibilityLevel::StrongCopyleft,
                    CompatibilityLevel::Permissive
                )
                | (
                    CompatibilityLevel::StrongCopyleft,
                    CompatibilityLevel::StrongCopyleft
                )
        )
    }

    fn get_incompatibility_reason(
        project_level: CompatibilityLevel,
        dep_level: CompatibilityLevel,
    ) -> String {
        match (project_level, dep_level) {
            (CompatibilityLevel::WeakCopyleft, CompatibilityLevel::StrongCopyleft) => {
                "Strong copyleft dependency incompatible with weak copyleft project license"
                    .to_string()
            },
            (CompatibilityLevel::Permissive, CompatibilityLevel::StrongCopyleft) => {
                "Strong copyleft dependency incompatible with permissive project license"
                    .to_string()
            },
            (CompatibilityLevel::Permissive, CompatibilityLevel::WeakCopyleft) => {
                "Weak copyleft dependency may require source disclosure".to_string()
            },
            _ => "License compatibility issue detected".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_extract_cargo_dependencies() -> LegalResult<()> {
        let temp_dir = TempDir::new().map_err(|e| {
            LegalError::FileReadError(std::path::PathBuf::from("temp"), e.to_string())
        })?;
        let cargo_file = temp_dir.path().join("Cargo.toml");
        fs::write(
            &cargo_file,
            r#"[dependencies]
serde = "1.0"
tokio = "1.0"
"#,
        )
        .map_err(|e| LegalError::FileWriteError(cargo_file.clone(), e.to_string()))?;

        let deps = DependencyCheckerImpl::extract_cargo_dependencies(&cargo_file)?;
        assert!(!deps.is_empty());
        assert!(deps.iter().any(|d| d.name == "serde"));
        assert!(deps.iter().any(|d| d.name == "tokio"));
        Ok(())
    }

    #[test]
    fn test_extract_npm_dependencies() -> LegalResult<()> {
        let temp_dir = TempDir::new().map_err(|e| {
            LegalError::FileReadError(std::path::PathBuf::from("temp"), e.to_string())
        })?;
        let package_file = temp_dir.path().join("package.json");
        fs::write(
            &package_file,
            r#"{
  "dependencies": {
    "express": "^4.17.1",
    "react": "^17.0.2"
  }
}
"#,
        )
        .map_err(|e| LegalError::FileWriteError(package_file.clone(), e.to_string()))?;

        let deps = DependencyCheckerImpl::extract_npm_dependencies(&package_file)?;
        assert!(!deps.is_empty());
        assert!(deps.iter().any(|d| d.name == "express"));
        assert!(deps.iter().any(|d| d.name == "react"));
        Ok(())
    }

    #[test]
    fn test_extract_pip_dependencies() -> LegalResult<()> {
        let temp_dir = TempDir::new().map_err(|e| {
            LegalError::FileReadError(std::path::PathBuf::from("temp"), e.to_string())
        })?;
        let req_file = temp_dir.path().join("requirements.txt");
        fs::write(
            &req_file,
            r#"requests==2.28.0
flask>=2.0.0
# This is a comment
numpy
"#,
        )
        .map_err(|e| LegalError::FileWriteError(req_file.clone(), e.to_string()))?;

        let deps = DependencyCheckerImpl::extract_pip_dependencies(&req_file)?;
        assert!(!deps.is_empty());
        assert!(deps.iter().any(|d| d.name == "requests"));
        assert!(deps.iter().any(|d| d.name == "flask"));
        assert!(deps.iter().any(|d| d.name == "numpy"));
        Ok(())
    }

    #[test]
    fn test_compatibility_permissive_with_permissive() {
        let project_level = CompatibilityLevel::Permissive;
        let dep_level = CompatibilityLevel::Permissive;
        assert!(DependencyCheckerImpl::is_compatible(
            project_level,
            dep_level
        ));
    }

    #[test]
    fn test_compatibility_permissive_with_copyleft() {
        let project_level = CompatibilityLevel::Permissive;
        let dep_level = CompatibilityLevel::StrongCopyleft;
        // Permissive licenses can use any dependency
        assert!(DependencyCheckerImpl::is_compatible(
            project_level,
            dep_level
        ));
    }

    #[test]
    fn test_compatibility_weak_copyleft_with_strong_copyleft() {
        let project_level = CompatibilityLevel::WeakCopyleft;
        let dep_level = CompatibilityLevel::StrongCopyleft;
        assert!(!DependencyCheckerImpl::is_compatible(
            project_level,
            dep_level
        ));
    }

    #[test]
    fn test_compatibility_strong_copyleft_with_strong_copyleft() {
        let project_level = CompatibilityLevel::StrongCopyleft;
        let dep_level = CompatibilityLevel::StrongCopyleft;
        assert!(DependencyCheckerImpl::is_compatible(
            project_level,
            dep_level
        ));
    }

    #[test]
    fn test_get_compatibility_level_mit() {
        let level = DependencyCheckerImpl::get_compatibility_level(&LicenseType::MIT);
        assert_eq!(level, CompatibilityLevel::Permissive);
    }

    #[test]
    fn test_get_compatibility_level_gpl() {
        let level = DependencyCheckerImpl::get_compatibility_level(&LicenseType::GPL3);
        assert_eq!(level, CompatibilityLevel::StrongCopyleft);
    }

    #[test]
    fn test_get_compatibility_level_lgpl() {
        let level = DependencyCheckerImpl::get_compatibility_level(&LicenseType::LGPL3);
        assert_eq!(level, CompatibilityLevel::WeakCopyleft);
    }

    #[test]
    fn test_check_license_compatibility() -> LegalResult<()> {
        let deps = vec![
            Dependency {
                name: "dep1".to_string(),
                version: "1.0".to_string(),
                license: Some("MIT".to_string()),
            },
            Dependency {
                name: "dep2".to_string(),
                version: "2.0".to_string(),
                license: Some("GPL-3.0".to_string()),
            },
        ];

        let checker = DependencyCheckerImpl;
        let report = checker.check_license_compatibility(&deps, &LicenseType::MIT)?;

        // MIT (permissive) can use both MIT and GPL-3.0 dependencies
        assert_eq!(report.compatible_count, 2);
        assert_eq!(report.incompatible_count, 0);
        assert!(report.incompatibilities.is_empty());
        Ok(())
    }
}
