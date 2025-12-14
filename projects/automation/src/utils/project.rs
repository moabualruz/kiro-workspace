use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Project name - newtype for type safety
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProjectName(String);

impl ProjectName {
    /// Create a new project name
    pub fn new(name: impl Into<String>) -> Self {
        ProjectName(name.into())
    }

    /// Get the project name as a string
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProjectName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<String> for ProjectName {
    fn from(name: String) -> Self {
        ProjectName(name)
    }
}

impl From<&str> for ProjectName {
    fn from(name: &str) -> Self {
        ProjectName(name.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: ProjectName,
    pub path: PathBuf,
    pub project_type: ProjectType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProjectType {
    Node,
    Rust,
    Go,
    Python,
    GradleKotlin,
    Gradle,
    Maven,
    Php,
    Flutter,
    Unknown,
}

impl ProjectType {
    pub fn as_str(&self) -> &str {
        match self {
            ProjectType::Node => "Node.js",
            ProjectType::Rust => "Rust",
            ProjectType::Go => "Go",
            ProjectType::Python => "Python",
            ProjectType::GradleKotlin => "Gradle (Kotlin)",
            ProjectType::Gradle => "Gradle (Java)",
            ProjectType::Maven => "Maven",
            ProjectType::Php => "PHP",
            ProjectType::Flutter => "Flutter",
            ProjectType::Unknown => "Unknown",
        }
    }
}

/// Discover all projects in a directory
pub fn discover_projects(root: &Path) -> Result<Vec<Project>> {
    let mut projects = Vec::new();
    discover_projects_recursive(root, &mut projects)?;
    Ok(projects)
}

fn discover_projects_recursive(path: &Path, projects: &mut Vec<Project>) -> Result<()> {
    let project_type = detect_project_type(path);

    if project_type != ProjectType::Unknown {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        projects.push(Project {
            name: ProjectName::new(name),
            path: path.to_path_buf(),
            project_type,
        });
    } else {
        // Recursively search subdirectories
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    // Skip common non-project directories
                    let dir_name = entry_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");

                    if !["node_modules", "target", "dist", "build", ".git", ".kiro"]
                        .contains(&dir_name)
                    {
                        discover_projects_recursive(&entry_path, projects)?;
                    }
                }
            }
        }
    }

    Ok(())
}

/// Detect project type based on files in directory
pub fn detect_project_type(path: &Path) -> ProjectType {
    // Check for marker files in priority order
    let markers = [
        ("package.json", ProjectType::Node),
        ("Cargo.toml", ProjectType::Rust),
        ("go.mod", ProjectType::Go),
        ("build.gradle.kts", ProjectType::GradleKotlin),
        ("build.gradle", ProjectType::Gradle),
        ("pom.xml", ProjectType::Maven),
        ("composer.json", ProjectType::Php),
        ("pubspec.yaml", ProjectType::Flutter),
    ];

    // Check for Python files (multiple markers)
    if path.join("requirements.txt").exists() || path.join("pyproject.toml").exists() {
        return ProjectType::Python;
    }

    // Use iterator to find first matching marker
    markers
        .iter()
        .find(|(marker, _)| path.join(marker).exists())
        .map(|(_, project_type)| project_type)
        .cloned()
        .unwrap_or(ProjectType::Unknown)
}

/// Filter projects by name pattern
pub fn filter_projects(projects: Vec<Project>, filter: Option<String>) -> Vec<Project> {
    match filter {
        Some(pattern) => projects
            .into_iter()
            .filter(|p| p.name.as_str().contains(&pattern))
            .collect(),
        None => projects,
    }
}
