/// API extractor
///
/// Extracts API definitions from legacy codebases.
use super::error::MigrationResult;
use super::{APIDefinition, APIEndpoint, CodebaseAnalysis};
use std::fs;
use std::path::Path;

/// Extracts API definitions from codebase analysis
pub struct APIExtractor;

impl APIExtractor {
    /// Extract APIs from analyzed codebase
    pub fn extract(codebase_path: &Path, analysis: &mut CodebaseAnalysis) -> MigrationResult<()> {
        // Extract based on detected API styles
        let api_styles = analysis.technology_stack.api_style.clone();
        for api_style in api_styles {
            match api_style.as_str() {
                "rest" => {
                    Self::extract_rest_apis(codebase_path, analysis)?;
                },
                "graphql" => {
                    Self::extract_graphql_apis(codebase_path, analysis)?;
                },
                "grpc" => {
                    Self::extract_grpc_apis(codebase_path, analysis)?;
                },
                _ => {},
            }
        }

        Ok(())
    }

    /// Extract REST APIs
    fn extract_rest_apis(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        // Look for controller/route files
        Self::scan_for_rest_endpoints(codebase_path, analysis)?;
        Ok(())
    }

    /// Extract GraphQL APIs
    fn extract_graphql_apis(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        // Look for GraphQL schema files
        Self::scan_for_graphql_schemas(codebase_path, analysis)?;
        Ok(())
    }

    /// Extract gRPC APIs
    fn extract_grpc_apis(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        // Look for .proto files
        Self::scan_for_proto_files(codebase_path, analysis)?;
        Ok(())
    }

    /// Scan for REST endpoints
    fn scan_for_rest_endpoints(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        Self::walk_directory(codebase_path, &mut |path: &Path| {
            if let Ok(content) = fs::read_to_string(path) {
                // Look for controller/route definitions
                let endpoints = Self::extract_rest_endpoints_from_content(&content);
                if !endpoints.is_empty() {
                    let api = APIDefinition {
                        name: path
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string(),
                        api_type: "rest".to_string(),
                        endpoints,
                        authentication: None,
                    };
                    analysis.apis.push(api);
                }
            }
        })?;

        Ok(())
    }

    /// Extract REST endpoints from content
    fn extract_rest_endpoints_from_content(content: &str) -> Vec<APIEndpoint> {
        let mut endpoints = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();

            // Look for TypeScript/JavaScript decorators
            if trimmed.starts_with("@Get")
                || trimmed.starts_with("@Post")
                || trimmed.starts_with("@Put")
                || trimmed.starts_with("@Delete")
            {
                if let Some(endpoint) = Self::parse_typescript_endpoint(trimmed) {
                    endpoints.push(endpoint);
                }
            }

            // Look for Python decorators
            if trimmed.starts_with("@app.route") || trimmed.starts_with("@router.") {
                if let Some(endpoint) = Self::parse_python_endpoint(trimmed) {
                    endpoints.push(endpoint);
                }
            }

            // Look for Java annotations
            if trimmed.starts_with("@GetMapping")
                || trimmed.starts_with("@PostMapping")
                || trimmed.starts_with("@PutMapping")
                || trimmed.starts_with("@DeleteMapping")
            {
                if let Some(endpoint) = Self::parse_java_endpoint(trimmed) {
                    endpoints.push(endpoint);
                }
            }
        }

        endpoints
    }

    /// Parse TypeScript endpoint
    fn parse_typescript_endpoint(line: &str) -> Option<APIEndpoint> {
        let method = if line.starts_with("@Get") {
            "GET"
        } else if line.starts_with("@Post") {
            "POST"
        } else if line.starts_with("@Put") {
            "PUT"
        } else if line.starts_with("@Delete") {
            "DELETE"
        } else {
            return None;
        };

        // Extract path from decorator
        if let Some(paren_pos) = line.find('(') {
            if let Some(close_paren) = line.find(')') {
                let path_part = &line[paren_pos + 1..close_paren];
                let path = path_part
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string();

                return Some(APIEndpoint {
                    path,
                    method: method.to_string(),
                    request_model: None,
                    response_model: None,
                    description: None,
                });
            }
        }

        None
    }

    /// Parse Python endpoint
    fn parse_python_endpoint(line: &str) -> Option<APIEndpoint> {
        let method = if line.contains("GET") {
            "GET"
        } else if line.contains("POST") {
            "POST"
        } else if line.contains("PUT") {
            "PUT"
        } else if line.contains("DELETE") {
            "DELETE"
        } else {
            "GET"
        };

        // Extract path from decorator
        if let Some(paren_pos) = line.find('(') {
            if let Some(close_paren) = line.find(')') {
                let path_part = &line[paren_pos + 1..close_paren];
                let path = path_part
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string();

                return Some(APIEndpoint {
                    path,
                    method: method.to_string(),
                    request_model: None,
                    response_model: None,
                    description: None,
                });
            }
        }

        None
    }

    /// Parse Java endpoint
    fn parse_java_endpoint(line: &str) -> Option<APIEndpoint> {
        let method = if line.contains("GetMapping") {
            "GET"
        } else if line.contains("PostMapping") {
            "POST"
        } else if line.contains("PutMapping") {
            "PUT"
        } else if line.contains("DeleteMapping") {
            "DELETE"
        } else {
            return None;
        };

        // Extract path from annotation
        if let Some(paren_pos) = line.find('(') {
            if let Some(close_paren) = line.find(')') {
                let path_part = &line[paren_pos + 1..close_paren];
                let path = path_part
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string();

                return Some(APIEndpoint {
                    path,
                    method: method.to_string(),
                    request_model: None,
                    response_model: None,
                    description: None,
                });
            }
        }

        None
    }

    /// Scan for GraphQL schemas
    fn scan_for_graphql_schemas(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        Self::walk_directory(codebase_path, &mut |path: &Path| {
            if let Some(ext) = path.extension() {
                if ext == "graphql" || ext == "gql" {
                    if let Ok(content) = fs::read_to_string(path) {
                        let endpoints = Self::extract_graphql_operations(&content);
                        if !endpoints.is_empty() {
                            let api = APIDefinition {
                                name: "GraphQL".to_string(),
                                api_type: "graphql".to_string(),
                                endpoints,
                                authentication: None,
                            };
                            analysis.apis.push(api);
                        }
                    }
                }
            }
        })?;

        Ok(())
    }

    /// Extract GraphQL operations
    fn extract_graphql_operations(content: &str) -> Vec<APIEndpoint> {
        let mut endpoints = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();

            // Look for type Query
            if trimmed.starts_with("type Query") {
                // Extract query operations
                for query_line in content.lines() {
                    if query_line.contains(":") && !query_line.contains("type") {
                        let operation = query_line.trim().split(':').next().unwrap_or("").trim();
                        if !operation.is_empty() {
                            endpoints.push(APIEndpoint {
                                path: operation.to_string(),
                                method: "QUERY".to_string(),
                                request_model: None,
                                response_model: None,
                                description: None,
                            });
                        }
                    }
                }
            }

            // Look for type Mutation
            if trimmed.starts_with("type Mutation") {
                // Extract mutation operations
                for mutation_line in content.lines() {
                    if mutation_line.contains(":") && !mutation_line.contains("type") {
                        let operation = mutation_line.trim().split(':').next().unwrap_or("").trim();
                        if !operation.is_empty() {
                            endpoints.push(APIEndpoint {
                                path: operation.to_string(),
                                method: "MUTATION".to_string(),
                                request_model: None,
                                response_model: None,
                                description: None,
                            });
                        }
                    }
                }
            }
        }

        endpoints
    }

    /// Scan for .proto files
    fn scan_for_proto_files(
        codebase_path: &Path,
        analysis: &mut CodebaseAnalysis,
    ) -> MigrationResult<()> {
        Self::walk_directory(codebase_path, &mut |path: &Path| {
            if let Some(ext) = path.extension() {
                if ext == "proto" {
                    if let Ok(content) = fs::read_to_string(path) {
                        let endpoints = Self::extract_grpc_services(&content);
                        if !endpoints.is_empty() {
                            let api = APIDefinition {
                                name: path
                                    .file_stem()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string(),
                                api_type: "grpc".to_string(),
                                endpoints,
                                authentication: None,
                            };
                            analysis.apis.push(api);
                        }
                    }
                }
            }
        })?;

        Ok(())
    }

    /// Extract gRPC services
    fn extract_grpc_services(content: &str) -> Vec<APIEndpoint> {
        let mut endpoints = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();

            // Look for rpc definitions
            if trimmed.starts_with("rpc ") {
                if let Some(space_pos) = trimmed.find(' ') {
                    let after_rpc = &trimmed[space_pos + 1..];
                    if let Some(paren_pos) = after_rpc.find('(') {
                        let method_name = after_rpc[..paren_pos].trim();
                        endpoints.push(APIEndpoint {
                            path: method_name.to_string(),
                            method: "RPC".to_string(),
                            request_model: None,
                            response_model: None,
                            description: None,
                        });
                    }
                }
            }
        }

        endpoints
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
