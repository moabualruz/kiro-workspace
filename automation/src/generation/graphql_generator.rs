//! GraphQL schema and resolver generator
//!
//! Generates GraphQL types, queries, mutations, and resolvers for entities
//! with validation and error handling. Supports deterministic, reproducible
//! code generation following workspace rules.

use crate::core::entity::Entity;
use crate::generation::{GenerationError, GenerationResult, TemplateRenderer};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// GraphQL operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GraphQLOperation {
    Query,
    Mutation,
    Subscription,
}

impl GraphQLOperation {
    /// Get the operation name
    pub fn name(&self) -> &'static str {
        match self {
            GraphQLOperation::Query => "query",
            GraphQLOperation::Mutation => "mutation",
            GraphQLOperation::Subscription => "subscription",
        }
    }
}

/// GraphQL schema configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphQLSchemaConfig {
    /// Entity name (singular)
    pub entity_name: String,
    /// Entity name (plural)
    pub entity_name_plural: String,
    /// Whether to include pagination
    pub include_pagination: bool,
    /// Whether to include filtering
    pub include_filtering: bool,
    /// Whether to include sorting
    pub include_sorting: bool,
    /// Whether to include subscriptions
    pub include_subscriptions: bool,
    /// Response time requirement in milliseconds
    pub response_time_requirement_ms: u32,
    /// Minimum test coverage percentage
    pub min_test_coverage: u32,
}

impl GraphQLSchemaConfig {
    /// Create a new GraphQL schema configuration
    pub fn new(entity_name: impl Into<String>, entity_name_plural: impl Into<String>) -> Self {
        GraphQLSchemaConfig {
            entity_name: entity_name.into(),
            entity_name_plural: entity_name_plural.into(),
            include_pagination: true,
            include_filtering: true,
            include_sorting: true,
            include_subscriptions: false,
            response_time_requirement_ms: 200,
            min_test_coverage: 80,
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> GenerationResult<()> {
        if self.entity_name.is_empty() {
            return Err(GenerationError::template("Entity name cannot be empty"));
        }
        if self.entity_name_plural.is_empty() {
            return Err(GenerationError::template(
                "Entity name plural cannot be empty",
            ));
        }
        if self.response_time_requirement_ms == 0 {
            return Err(GenerationError::template(
                "Response time requirement must be greater than 0",
            ));
        }
        if self.min_test_coverage > 100 {
            return Err(GenerationError::template(
                "Minimum test coverage cannot exceed 100%",
            ));
        }
        Ok(())
    }
}

/// Generated GraphQL schema file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedGraphQLSchema {
    /// Schema file type
    pub schema_type: GraphQLSchemaType,
    /// File name
    pub file_name: String,
    /// Generated code
    pub code: String,
    /// Validation errors (if any)
    pub validation_errors: Vec<String>,
    /// Quality gate checks
    pub quality_checks: GraphQLQualityGateChecks,
}

/// GraphQL schema file type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GraphQLSchemaType {
    Types,
    Queries,
    Mutations,
    Resolvers,
}

impl GraphQLSchemaType {
    /// Get the file name suffix
    pub fn file_suffix(&self) -> &'static str {
        match self {
            GraphQLSchemaType::Types => ".types.graphql",
            GraphQLSchemaType::Queries => ".queries.graphql",
            GraphQLSchemaType::Mutations => ".mutations.graphql",
            GraphQLSchemaType::Resolvers => ".resolvers.ts",
        }
    }
}

/// Quality gate checks for GraphQL schema
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GraphQLQualityGateChecks {
    /// Has valid GraphQL syntax
    pub has_valid_syntax: bool,
    /// Has input validation
    pub has_input_validation: bool,
    /// Has error handling
    pub has_error_handling: bool,
    /// Has authorization checks
    pub has_authorization: bool,
    /// Has documentation
    pub has_documentation: bool,
    /// Has tests
    pub has_tests: bool,
    /// Follows naming conventions
    pub follows_naming_conventions: bool,
    /// Has metrics/tracing
    pub has_metrics: bool,
}

impl GraphQLQualityGateChecks {
    /// Check if all quality gates pass
    pub fn all_pass(&self) -> bool {
        self.has_valid_syntax
            && self.has_input_validation
            && self.has_error_handling
            && self.has_authorization
            && self.has_documentation
            && self.has_tests
            && self.follows_naming_conventions
            && self.has_metrics
    }

    /// Get list of failed checks
    pub fn failed_checks(&self) -> Vec<&'static str> {
        let mut failed = Vec::new();
        if !self.has_valid_syntax {
            failed.push("Invalid GraphQL syntax");
        }
        if !self.has_input_validation {
            failed.push("Missing input validation");
        }
        if !self.has_error_handling {
            failed.push("Missing error handling");
        }
        if !self.has_authorization {
            failed.push("Missing authorization checks");
        }
        if !self.has_documentation {
            failed.push("Missing documentation");
        }
        if !self.has_tests {
            failed.push("Missing tests");
        }
        if !self.follows_naming_conventions {
            failed.push("Does not follow naming conventions");
        }
        if !self.has_metrics {
            failed.push("Missing metrics/tracing");
        }
        failed
    }
}

/// GraphQL schema validator
pub struct GraphQLSchemaValidator;

impl GraphQLSchemaValidator {
    /// Validate a generated schema
    pub fn validate(code: &str, schema_type: GraphQLSchemaType) -> GraphQLQualityGateChecks {
        GraphQLQualityGateChecks {
            has_valid_syntax: Self::check_valid_syntax(code),
            has_input_validation: Self::check_input_validation(code, schema_type),
            has_error_handling: Self::check_error_handling(code),
            has_authorization: Self::check_authorization(code),
            has_documentation: Self::check_documentation(code),
            has_tests: Self::check_tests(code),
            follows_naming_conventions: Self::check_naming_conventions(code),
            has_metrics: Self::check_metrics(code),
        }
    }

    fn check_valid_syntax(code: &str) -> bool {
        code.contains("type ") || code.contains("input ") || code.contains("async ")
    }

    fn check_input_validation(code: &str, _schema_type: GraphQLSchemaType) -> bool {
        code.contains("validate") || code.contains("validation")
    }

    fn check_error_handling(code: &str) -> bool {
        code.contains("throw") || code.contains("Error") || code.contains("catch")
    }

    fn check_authorization(code: &str) -> bool {
        code.contains("auth") || code.contains("permission") || code.contains("context.user")
    }

    fn check_documentation(code: &str) -> bool {
        code.contains("\"\"\"") || code.contains("///") || code.contains("/**")
    }

    fn check_tests(code: &str) -> bool {
        code.contains("test") || code.contains("spec") || code.contains("describe")
    }

    fn check_naming_conventions(code: &str) -> bool {
        code.contains("Query") || code.contains("Mutation") || code.contains("Payload")
    }

    fn check_metrics(code: &str) -> bool {
        code.contains("metric") || code.contains("trace") || code.contains("span")
    }
}

/// GraphQL generator
pub struct GraphQLGenerator {
    #[allow(dead_code)]
    renderer: TemplateRenderer,
}

impl GraphQLGenerator {
    /// Create a new GraphQL generator
    pub fn new(renderer: TemplateRenderer) -> Self {
        GraphQLGenerator { renderer }
    }

    /// Generate GraphQL schema for an entity
    pub fn generate_schema(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<Vec<GeneratedGraphQLSchema>> {
        // Validate configuration
        config.validate()?;

        // Validate entity
        entity
            .validate()
            .map_err(|e| GenerationError::template(format!("Entity validation failed: {}", e)))?;

        let mut schemas = Vec::new();

        // Generate GraphQL types
        schemas.push(self.generate_types_schema(entity, config)?);

        // Generate GraphQL queries
        schemas.push(self.generate_queries_schema(entity, config)?);

        // Generate GraphQL mutations
        schemas.push(self.generate_mutations_schema(entity, config)?);

        // Generate GraphQL resolvers
        schemas.push(self.generate_resolvers_schema(entity, config)?);

        Ok(schemas)
    }

    /// Generate GraphQL types schema
    fn generate_types_schema(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<GeneratedGraphQLSchema> {
        let file_name = format!(
            "{}{}",
            config.entity_name.to_lowercase(),
            GraphQLSchemaType::Types.file_suffix()
        );
        let code = self.render_types_template(entity, config)?;
        let quality_checks = GraphQLSchemaValidator::validate(&code, GraphQLSchemaType::Types);

        Ok(GeneratedGraphQLSchema {
            schema_type: GraphQLSchemaType::Types,
            file_name,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate GraphQL queries schema
    fn generate_queries_schema(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<GeneratedGraphQLSchema> {
        let file_name = format!(
            "{}{}",
            config.entity_name.to_lowercase(),
            GraphQLSchemaType::Queries.file_suffix()
        );
        let code = self.render_queries_template(entity, config)?;
        let quality_checks = GraphQLSchemaValidator::validate(&code, GraphQLSchemaType::Queries);

        Ok(GeneratedGraphQLSchema {
            schema_type: GraphQLSchemaType::Queries,
            file_name,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate GraphQL mutations schema
    fn generate_mutations_schema(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<GeneratedGraphQLSchema> {
        let file_name = format!(
            "{}{}",
            config.entity_name.to_lowercase(),
            GraphQLSchemaType::Mutations.file_suffix()
        );
        let code = self.render_mutations_template(entity, config)?;
        let quality_checks = GraphQLSchemaValidator::validate(&code, GraphQLSchemaType::Mutations);

        Ok(GeneratedGraphQLSchema {
            schema_type: GraphQLSchemaType::Mutations,
            file_name,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate GraphQL resolvers schema
    fn generate_resolvers_schema(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<GeneratedGraphQLSchema> {
        let file_name = format!(
            "{}{}",
            config.entity_name.to_lowercase(),
            GraphQLSchemaType::Resolvers.file_suffix()
        );
        let code = self.render_resolvers_template(entity, config)?;
        let quality_checks = GraphQLSchemaValidator::validate(&code, GraphQLSchemaType::Resolvers);

        Ok(GeneratedGraphQLSchema {
            schema_type: GraphQLSchemaType::Resolvers,
            file_name,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Render types template
    fn render_types_template(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());

        if let Ok(fields) = entity.fields() {
            let field_defs: Vec<String> = fields
                .iter()
                .map(|f| format!("  {}: {}!", f.name, f.field_type.as_str()))
                .collect();
            context.insert("fields", field_defs.join("\n"));
        }

        Ok(self.generate_types_code(entity, config, &context))
    }

    /// Render queries template
    fn render_queries_template(
        &self,
        _entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());

        Ok(self.generate_queries_code(config, &context))
    }

    /// Render mutations template
    fn render_mutations_template(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());

        if let Ok(fields) = entity.fields() {
            let field_names: Vec<String> = fields.iter().map(|f| f.name.clone()).collect();
            context.insert("fields", field_names.join(", "));
        }

        Ok(self.generate_mutations_code(entity, config, &context))
    }

    /// Render resolvers template
    fn render_resolvers_template(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());

        if let Ok(fields) = entity.fields() {
            let field_names: Vec<String> = fields.iter().map(|f| f.name.clone()).collect();
            context.insert("fields", field_names.join(", "));
        }

        Ok(self.generate_resolvers_code(entity, config, &context))
    }

    /// Generate types code
    fn generate_types_code(
        &self,
        entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let fields_str = entity
            .fields()
            .unwrap_or_default()
            .iter()
            .map(|f| format!("  {}: {}!", f.name, f.field_type.as_str()))
            .collect::<Vec<_>>()
            .join("\n");

        format!(
            r#"""
""" {0} type definition """
type {0} {{
  id: UUID!
{1}
  createdAt: DateTime!
  updatedAt: DateTime!
}}

""" {0} connection for pagination """
type {0}Connection {{
  edges: [{0}Edge!]!
  pageInfo: PageInfo!
}}

""" {0} edge for cursor-based pagination """
type {0}Edge {{
  node: {0}!
  cursor: String!
}}

""" Page information for pagination """
type PageInfo {{
  hasNextPage: Boolean!
  hasPreviousPage: Boolean!
  startCursor: String
  endCursor: String
}}

""" Error information """
type Error {{
  code: String!
  message: String!
}}

""" Input type for creating {0} """
input Create{0}Input {{
{1}
}}

""" Input type for updating {0} """
input Update{0}Input {{
{1}
}}

""" Payload for create {0} mutation """
type Create{0}Payload {{
  success: Boolean!
  errors: [Error!]!
  {2}: {0}
}}

""" Payload for update {0} mutation """
type Update{0}Payload {{
  success: Boolean!
  errors: [Error!]!
  {2}: {0}
}}

""" Payload for delete {0} mutation """
type Delete{0}Payload {{
  success: Boolean!
  errors: [Error!]!
}}

""" Custom scalars """
scalar DateTime
scalar UUID
"#,
            config.entity_name,
            fields_str,
            config.entity_name.to_lowercase()
        )
    }

    /// Generate queries code
    fn generate_queries_code(
        &self,
        config: &GraphQLSchemaConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let entity_lower = config.entity_name.to_lowercase();
        let entity_lower_plural = config.entity_name_plural.to_lowercase();

        format!(
            r#"""
""" Query operations for {0} """
type Query {{
  """ Get a single {0} by ID """
  {1}(id: UUID!): {0}

  """ Get all {2} with pagination """
  {2}(
    page: Int
    limit: Int
    sort: String
    order: SortOrder
  ): {0}Connection!
}}

""" Sort order for queries """
enum SortOrder {{
  ASC
  DESC
}}
"#,
            config.entity_name, entity_lower, entity_lower_plural
        )
    }

    /// Generate mutations code
    fn generate_mutations_code(
        &self,
        _entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let _entity_lower = config.entity_name.to_lowercase();

        format!(
            r#"""
""" Mutation operations for {0} """
type Mutation {{
  """ Create a new {0} """
  create{0}(input: Create{0}Input!): Create{0}Payload!

  """ Update an existing {0} """
  update{0}(id: UUID!, input: Update{0}Input!): Update{0}Payload!

  """ Delete a {0} """
  delete{0}(id: UUID!): Delete{0}Payload!
}}
"#,
            config.entity_name
        )
    }

    /// Generate resolvers code
    fn generate_resolvers_code(
        &self,
        _entity: &dyn Entity,
        config: &GraphQLSchemaConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let entity_lower = config.entity_name.to_lowercase();
        let entity_lower_plural = config.entity_name_plural.to_lowercase();

        format!(
            r#"/// GraphQL resolvers for {0}

import {{ logger }} from '../utils/logger';
import {{ {1}Service }} from '../services/{1}.service';
import {{ validate{0}Input }} from '../validators/{1}.validator';

export const queryResolvers = {{
  /// Get a single {0} by ID
  {1}: async (parent: any, args: any, context: any) => {{
    try {{
      // Check authorization
      if (!context.user) {{
        throw new Error('Authentication required');
      }}

      // Log operation
      logger.info('Fetching {1}', {{ id: args.id }});

      // Fetch entity
      const entity = await {1}Service.findById(args.id);
      if (!entity) {{
        throw new Error('{0} not found');
      }}

      return entity;
    }} catch (error) {{
      logger.error('Failed to fetch {1}', error);
      throw error;
    }}
  }},

  /// Get all {2} with pagination
  {2}: async (parent: any, args: any, context: any) => {{
    try {{
      // Check authorization
      if (!context.user) {{
        throw new Error('Authentication required');
      }}

      // Log operation
      logger.info('Listing {2}', {{ query: args }});

      // Fetch entities
      const result = await {1}Service.list({{
        page: args.page || 1,
        limit: args.limit || 20,
        sort: args.sort || 'created_at',
        order: args.order || 'DESC'
      }});

      return {{
        edges: result.items.map((item: any) => ({{
          node: item,
          cursor: Buffer.from(item.id).toString('base64')
        }})),
        pageInfo: {{
          hasNextPage: result.page * result.limit < result.total,
          hasPreviousPage: result.page > 1,
          startCursor: result.items[0]?.id,
          endCursor: result.items[result.items.length - 1]?.id
        }}
      }};
    }} catch (error) {{
      logger.error('Failed to list {2}', error);
      throw error;
    }}
  }}
}};

export const mutationResolvers = {{
  /// Create a new {0}
  create{0}: async (parent: any, args: any, context: any) => {{
    try {{
      // Check authorization
      if (!context.user) {{
        throw new Error('Authentication required');
      }}

      // Validate input
      const validation = validate{0}Input(args.input);
      if (!validation.valid) {{
        return {{
          success: false,
          errors: validation.errors,
          {1}: null
        }};
      }}

      // Log operation
      logger.info('Creating {1}', {{ data: args.input }});

      // Create entity
      const entity = await {1}Service.create(args.input);

      return {{
        success: true,
        errors: [],
        {1}: entity
      }};
    }} catch (error) {{
      logger.error('Failed to create {1}', error);
      return {{
        success: false,
        errors: [{{ code: 'INTERNAL_ERROR', message: 'Failed to create {1}' }}],
        {1}: null
      }};
    }}
  }},

  /// Update an existing {0}
  update{0}: async (parent: any, args: any, context: any) => {{
    try {{
      // Check authorization
      if (!context.user) {{
        throw new Error('Authentication required');
      }}

      // Validate input
      const validation = validate{0}Input(args.input);
      if (!validation.valid) {{
        return {{
          success: false,
          errors: validation.errors,
          {1}: null
        }};
      }}

      // Log operation
      logger.info('Updating {1}', {{ id: args.id, data: args.input }});

      // Update entity
      const entity = await {1}Service.update(args.id, args.input);
      if (!entity) {{
        return {{
          success: false,
          errors: [{{ code: 'NOT_FOUND', message: '{0} not found' }}],
          {1}: null
        }};
      }}

      return {{
        success: true,
        errors: [],
        {1}: entity
      }};
    }} catch (error) {{
      logger.error('Failed to update {1}', error);
      return {{
        success: false,
        errors: [{{ code: 'INTERNAL_ERROR', message: 'Failed to update {1}' }}],
        {1}: null
      }};
    }}
  }},

  /// Delete a {0}
  delete{0}: async (parent: any, args: any, context: any) => {{
    try {{
      // Check authorization
      if (!context.user) {{
        throw new Error('Authentication required');
      }}

      // Log operation
      logger.info('Deleting {1}', {{ id: args.id }});

      // Delete entity
      const success = await {1}Service.delete(args.id);

      return {{
        success,
        errors: success ? [] : [{{ code: 'NOT_FOUND', message: '{0} not found' }}]
      }};
    }} catch (error) {{
      logger.error('Failed to delete {1}', error);
      return {{
        success: false,
        errors: [{{ code: 'INTERNAL_ERROR', message: 'Failed to delete {1}' }}]
      }};
    }}
  }}
}};
"#,
            config.entity_name, entity_lower, entity_lower_plural
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphql_operation_names() {
        assert_eq!(GraphQLOperation::Query.name(), "query");
        assert_eq!(GraphQLOperation::Mutation.name(), "mutation");
        assert_eq!(GraphQLOperation::Subscription.name(), "subscription");
    }

    #[test]
    fn test_graphql_schema_type_suffixes() {
        assert_eq!(GraphQLSchemaType::Types.file_suffix(), ".types.graphql");
        assert_eq!(GraphQLSchemaType::Queries.file_suffix(), ".queries.graphql");
        assert_eq!(
            GraphQLSchemaType::Mutations.file_suffix(),
            ".mutations.graphql"
        );
        assert_eq!(GraphQLSchemaType::Resolvers.file_suffix(), ".resolvers.ts");
    }

    #[test]
    fn test_graphql_schema_config_validation() {
        let config = GraphQLSchemaConfig::new("User", "Users");
        assert!(config.validate().is_ok());

        let mut invalid_config = GraphQLSchemaConfig::new("", "Users");
        assert!(invalid_config.validate().is_err());

        invalid_config = GraphQLSchemaConfig::new("User", "");
        assert!(invalid_config.validate().is_err());

        invalid_config.response_time_requirement_ms = 0;
        assert!(invalid_config.validate().is_err());

        invalid_config.min_test_coverage = 101;
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_graphql_quality_gate_checks() {
        let mut checks = GraphQLQualityGateChecks::default();
        assert!(!checks.all_pass());

        checks.has_valid_syntax = true;
        checks.has_input_validation = true;
        checks.has_error_handling = true;
        checks.has_authorization = true;
        checks.has_documentation = true;
        checks.has_tests = true;
        checks.follows_naming_conventions = true;
        checks.has_metrics = true;

        assert!(checks.all_pass());
        assert!(checks.failed_checks().is_empty());
    }

    #[test]
    fn test_schema_validator_syntax() {
        let code_with_syntax = "type User { id: UUID! }";
        let code_without_syntax = "const x = 5;";

        assert!(
            GraphQLSchemaValidator::validate(code_with_syntax, GraphQLSchemaType::Types)
                .has_valid_syntax
        );
        assert!(
            !GraphQLSchemaValidator::validate(code_without_syntax, GraphQLSchemaType::Types)
                .has_valid_syntax
        );
    }

    #[test]
    fn test_schema_validator_error_handling() {
        let code_with_error_handling = "throw new Error('test');";
        let code_without_error_handling = "const x = 5;";

        assert!(
            GraphQLSchemaValidator::validate(
                code_with_error_handling,
                GraphQLSchemaType::Resolvers
            )
            .has_error_handling
        );
        assert!(
            !GraphQLSchemaValidator::validate(
                code_without_error_handling,
                GraphQLSchemaType::Resolvers
            )
            .has_error_handling
        );
    }
}
