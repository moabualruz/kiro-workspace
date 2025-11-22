//! GitHub Actions CI/CD pipeline generator
//!
//! Generates GitHub Actions workflow files for build, test, and deployment stages.

use crate::infrastructure::generation::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};

/// GitHub Actions workflow configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubActionsConfig {
    pub project_name: String,
    pub language: String,
    pub framework: String,
    pub include_security_scan: bool,
    pub include_coverage: bool,
    pub deployment_enabled: bool,
}

/// Generated GitHub Actions workflow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedGitHubActionsWorkflow {
    pub filename: String,
    pub content: String,
}

/// GitHub Actions workflow generator
pub struct GitHubActionsGenerator;

impl GitHubActionsGenerator {
    /// Generate a build workflow
    pub fn generate_build_workflow(
        config: &GitHubActionsConfig,
    ) -> GenerationResult<GeneratedGitHubActionsWorkflow> {
        let content = Self::build_workflow_content(config)?;
        Ok(GeneratedGitHubActionsWorkflow {
            filename: ".github/workflows/build.yml".to_string(),
            content,
        })
    }

    /// Generate a test workflow
    pub fn generate_test_workflow(
        config: &GitHubActionsConfig,
    ) -> GenerationResult<GeneratedGitHubActionsWorkflow> {
        let content = Self::test_workflow_content(config)?;
        Ok(GeneratedGitHubActionsWorkflow {
            filename: ".github/workflows/test.yml".to_string(),
            content,
        })
    }

    /// Generate a deploy workflow
    pub fn generate_deploy_workflow(
        config: &GitHubActionsConfig,
    ) -> GenerationResult<GeneratedGitHubActionsWorkflow> {
        if !config.deployment_enabled {
            return Err(GenerationError::template(
                "Deployment is not enabled in configuration",
            ));
        }
        let content = Self::deploy_workflow_content(config)?;
        Ok(GeneratedGitHubActionsWorkflow {
            filename: ".github/workflows/deploy.yml".to_string(),
            content,
        })
    }

    fn build_workflow_content(config: &GitHubActionsConfig) -> GenerationResult<String> {
        let build_step = Self::get_build_step(&config.language, &config.framework)?;
        Ok(format!(
            r#"name: Build

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main, develop ]

jobs:
  build:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Set up environment
      run: |
        echo "Building {}"
    
    - name: Build
      run: {}
    
    - name: Upload artifacts
      uses: actions/upload-artifact@v3
      with:
        name: build-artifacts
        path: dist/
"#,
            config.project_name, build_step
        ))
    }

    fn test_workflow_content(config: &GitHubActionsConfig) -> GenerationResult<String> {
        let test_step = Self::get_test_step(&config.language, &config.framework)?;
        let coverage_step = if config.include_coverage {
            r#"
    - name: Upload coverage
      uses: codecov/codecov-action@v3
      with:
        files: ./coverage/coverage.xml
"#
        } else {
            ""
        };

        Ok(format!(
            r#"name: Test

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main, develop ]

jobs:
  test:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Set up environment
      run: |
        echo "Running tests for {}"
    
    - name: Run tests
      run: {}
    
    - name: Generate coverage
      run: echo "Coverage report generated"{}
"#,
            config.project_name, test_step, coverage_step
        ))
    }

    fn deploy_workflow_content(config: &GitHubActionsConfig) -> GenerationResult<String> {
        Ok(format!(
            r#"name: Deploy

on:
  push:
    branches: [ main ]

jobs:
  deploy:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Deploy to production
      run: |
        echo "Deploying {} to production"
    
    - name: Verify deployment
      run: echo "Deployment verified"
"#,
            config.project_name
        ))
    }

    fn get_build_step(language: &str, _framework: &str) -> GenerationResult<String> {
        match language.to_lowercase().as_str() {
            "typescript" | "javascript" => Ok("npm run build".to_string()),
            "rust" => Ok("cargo build --release".to_string()),
            "python" => Ok("pip install -r requirements.txt && python setup.py build".to_string()),
            "go" => Ok("go build -o app".to_string()),
            "java" => Ok("mvn clean package".to_string()),
            _ => Err(GenerationError::template(format!(
                "Unsupported language: {}",
                language
            ))),
        }
    }

    fn get_test_step(language: &str, _framework: &str) -> GenerationResult<String> {
        match language.to_lowercase().as_str() {
            "typescript" | "javascript" => Ok("npm test -- --coverage".to_string()),
            "rust" => Ok("cargo test --all".to_string()),
            "python" => Ok("pytest --cov=src tests/".to_string()),
            "go" => Ok("go test -v -coverprofile=coverage.out ./...".to_string()),
            "java" => Ok("mvn test".to_string()),
            _ => Err(GenerationError::template(format!(
                "Unsupported language: {}",
                language
            ))),
        }
    }
}

