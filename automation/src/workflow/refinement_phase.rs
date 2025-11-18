//! Refinement Phase Handler
//!
//! Implements the Refinement phase of the workflow where AI refines the domain model
//! based on clarification answers and validates against workspace rules.
//! This is the fourth phase in the 7-phase workflow.
//!
//! Implements Requirements:
//! - Requirement 20: Multi-Step AI-Automation Collaboration
//! - Requirement 68: AI Responsibilities
//! - Requirement 111: AI Transparency and Ethical Constraints

use crate::workflow::{
    DomainEntity, DomainLogic, EntityAttribute, EntityRelationship, PhaseContext, PhaseHandler,
    PhaseOutput, WorkflowError, WorkflowPhase, WorkflowResult,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// Refinement result containing refined domain logic and validation results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefinementResult {
    /// Unique identifier for this refinement
    pub refinement_id: String,

    /// Refined domain logic
    pub refined_domain_logic: DomainLogic,

    /// Validation results
    pub validation_results: ValidationResults,

    /// Detected conflicts
    pub conflicts: Vec<DomainConflict>,

    /// Updated confidence score
    pub confidence: f64,

    /// Transparency information
    pub transparency: TransparencyInfo,

    /// Whether approval is required
    pub requires_approval: bool,

    /// Approval reason if required
    pub approval_reason: Option<String>,
}

impl RefinementResult {
    /// Create a new refinement result
    pub fn new(refined_domain_logic: DomainLogic) -> Self {
        RefinementResult {
            refinement_id: Uuid::new_v4().to_string(),
            refined_domain_logic,
            validation_results: ValidationResults::new(),
            conflicts: Vec::new(),
            confidence: 0.5,
            transparency: TransparencyInfo::new(),
            requires_approval: false,
            approval_reason: None,
        }
    }

    /// Add validation result
    pub fn add_validation_result(mut self, result: ValidationResult) -> Self {
        self.validation_results = self.validation_results.add_result(result);
        self
    }

    /// Add conflict
    pub fn add_conflict(mut self, conflict: DomainConflict) -> Self {
        self.conflicts.push(conflict);
        self
    }

    /// Set confidence score
    pub fn with_confidence(mut self, confidence: f64) -> Self {
        self.confidence = confidence.clamp(0.0, 1.0);
        self
    }

    /// Mark as requiring approval
    pub fn with_approval_required(mut self, reason: String) -> Self {
        self.requires_approval = true;
        self.approval_reason = Some(reason);
        self
    }
}

/// Validation results for the refined domain logic
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResults {
    /// Passed validation rules
    pub passed_rules: Vec<String>,

    /// Failed validation rules
    pub failed_rules: Vec<ValidationError>,

    /// Validation warnings
    pub warnings: Vec<ValidationWarning>,

    /// Overall validation status
    pub status: ValidationStatus,
}

impl ValidationResults {
    /// Create new validation results
    pub fn new() -> Self {
        ValidationResults {
            passed_rules: Vec::new(),
            failed_rules: Vec::new(),
            warnings: Vec::new(),
            status: ValidationStatus::Pending,
        }
    }

    /// Add passed rule
    pub fn add_passed_rule(mut self, rule: String) -> Self {
        self.passed_rules.push(rule);
        self
    }

    /// Add failed rule
    pub fn add_failed_rule(mut self, error: ValidationError) -> Self {
        self.failed_rules.push(error);
        self.status = ValidationStatus::Failed;
        self
    }

    /// Add warning
    pub fn add_warning(mut self, warning: ValidationWarning) -> Self {
        self.warnings.push(warning);
        if self.status == ValidationStatus::Pending {
            self.status = ValidationStatus::WarningOnly;
        }
        self
    }

    /// Add result
    pub fn add_result(self, result: ValidationResult) -> Self {
        match result {
            ValidationResult::Passed(rule) => self.add_passed_rule(rule),
            ValidationResult::Failed(error) => self.add_failed_rule(error),
            ValidationResult::Warning(warning) => self.add_warning(warning),
        }
    }

    /// Check if validation passed
    pub fn is_valid(&self) -> bool {
        self.failed_rules.is_empty()
    }
}

impl Default for ValidationResults {
    fn default() -> Self {
        Self::new()
    }
}

/// Validation status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus {
    /// Validation pending
    Pending,

    /// Validation passed
    Passed,

    /// Validation has warnings only
    WarningOnly,

    /// Validation failed
    Failed,
}

/// Validation result enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationResult {
    /// Rule passed
    Passed(String),

    /// Rule failed
    Failed(ValidationError),

    /// Warning
    Warning(ValidationWarning),
}

/// Validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Error code
    pub code: String,

    /// Error message
    pub message: String,

    /// Affected entity or component
    pub affected_component: String,

    /// Suggested fix
    pub suggested_fix: Option<String>,
}

impl ValidationError {
    /// Create new validation error
    pub fn new(code: String, message: String, affected_component: String) -> Self {
        ValidationError {
            code,
            message,
            affected_component,
            suggested_fix: None,
        }
    }

    /// Set suggested fix
    pub fn with_suggested_fix(mut self, fix: String) -> Self {
        self.suggested_fix = Some(fix);
        self
    }
}

/// Validation warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationWarning {
    /// Warning code
    pub code: String,

    /// Warning message
    pub message: String,

    /// Affected entity or component
    pub affected_component: String,

    /// Severity level (1-5, where 1 is lowest)
    pub severity: u8,
}

impl ValidationWarning {
    /// Create new validation warning
    pub fn new(code: String, message: String, affected_component: String) -> Self {
        ValidationWarning {
            code,
            message,
            affected_component,
            severity: 3,
        }
    }

    /// Set severity level
    pub fn with_severity(mut self, severity: u8) -> Self {
        self.severity = severity.clamp(1, 5);
        self
    }
}

/// Domain conflict detected during refinement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainConflict {
    /// Conflict type
    pub conflict_type: ConflictType,

    /// Description of the conflict
    pub description: String,

    /// Affected entities or components
    pub affected_components: Vec<String>,

    /// Suggested resolution
    pub suggested_resolution: Option<String>,

    /// Severity level (1-5, where 1 is lowest)
    pub severity: u8,
}

impl DomainConflict {
    /// Create new domain conflict
    pub fn new(conflict_type: ConflictType, description: String) -> Self {
        DomainConflict {
            conflict_type,
            description,
            affected_components: Vec::new(),
            suggested_resolution: None,
            severity: 3,
        }
    }

    /// Add affected component
    pub fn add_affected_component(mut self, component: String) -> Self {
        self.affected_components.push(component);
        self
    }

    /// Set suggested resolution
    pub fn with_suggested_resolution(mut self, resolution: String) -> Self {
        self.suggested_resolution = Some(resolution);
        self
    }

    /// Set severity level
    pub fn with_severity(mut self, severity: u8) -> Self {
        self.severity = severity.clamp(1, 5);
        self
    }
}

/// Conflict type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictType {
    /// Naming conflict
    NamingConflict,

    /// Relationship conflict
    RelationshipConflict,

    /// Attribute conflict
    AttributeConflict,

    /// Operation conflict
    OperationConflict,

    /// Assumption conflict
    AssumptionConflict,

    /// Circular dependency
    CircularDependency,

    /// Type mismatch
    TypeMismatch,
}

impl std::fmt::Display for ConflictType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConflictType::NamingConflict => write!(f, "NamingConflict"),
            ConflictType::RelationshipConflict => write!(f, "RelationshipConflict"),
            ConflictType::AttributeConflict => write!(f, "AttributeConflict"),
            ConflictType::OperationConflict => write!(f, "OperationConflict"),
            ConflictType::AssumptionConflict => write!(f, "AssumptionConflict"),
            ConflictType::CircularDependency => write!(f, "CircularDependency"),
            ConflictType::TypeMismatch => write!(f, "TypeMismatch"),
        }
    }
}

/// Transparency information about refinement decisions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransparencyInfo {
    /// What was inferred and why
    pub inferences: Vec<Inference>,

    /// What assumptions were validated
    pub validated_assumptions: Vec<String>,

    /// What assumptions were invalidated
    pub invalidated_assumptions: Vec<String>,

    /// What new information was discovered
    pub new_discoveries: Vec<String>,

    /// What rules were applied
    pub applied_rules: Vec<String>,

    /// Recommendations for next steps
    pub recommendations: Vec<String>,
}

impl TransparencyInfo {
    /// Create new transparency info
    pub fn new() -> Self {
        TransparencyInfo {
            inferences: Vec::new(),
            validated_assumptions: Vec::new(),
            invalidated_assumptions: Vec::new(),
            new_discoveries: Vec::new(),
            applied_rules: Vec::new(),
            recommendations: Vec::new(),
        }
    }

    /// Add inference
    pub fn add_inference(mut self, inference: Inference) -> Self {
        self.inferences.push(inference);
        self
    }

    /// Add validated assumption
    pub fn add_validated_assumption(mut self, assumption: String) -> Self {
        self.validated_assumptions.push(assumption);
        self
    }

    /// Add invalidated assumption
    pub fn add_invalidated_assumption(mut self, assumption: String) -> Self {
        self.invalidated_assumptions.push(assumption);
        self
    }

    /// Add new discovery
    pub fn add_new_discovery(mut self, discovery: String) -> Self {
        self.new_discoveries.push(discovery);
        self
    }

    /// Add applied rule
    pub fn add_applied_rule(mut self, rule: String) -> Self {
        self.applied_rules.push(rule);
        self
    }

    /// Add recommendation
    pub fn add_recommendation(mut self, recommendation: String) -> Self {
        self.recommendations.push(recommendation);
        self
    }
}

impl Default for TransparencyInfo {
    fn default() -> Self {
        Self::new()
    }
}

/// Inference made during refinement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inference {
    /// What was inferred
    pub what: String,

    /// Why it was inferred
    pub why: String,

    /// Confidence in the inference (0.0 to 1.0)
    pub confidence: f64,
}

impl Inference {
    /// Create new inference
    pub fn new(what: String, why: String, confidence: f64) -> Self {
        Inference {
            what,
            why,
            confidence: confidence.clamp(0.0, 1.0),
        }
    }
}

/// Refinement Phase Handler
pub struct RefinementPhaseHandler {
    /// Current refinement result
    current_refinement: Option<RefinementResult>,

    /// Workspace rules for validation
    workspace_rules: HashMap<String, String>,

    /// Architectural rules for validation
    architectural_rules: HashMap<String, String>,
}

impl RefinementPhaseHandler {
    /// Create a new refinement phase handler
    pub fn new() -> Self {
        RefinementPhaseHandler {
            current_refinement: None,
            workspace_rules: HashMap::new(),
            architectural_rules: HashMap::new(),
        }
    }

    /// Add workspace rule
    pub fn add_workspace_rule(mut self, rule_name: String, rule_description: String) -> Self {
        self.workspace_rules.insert(rule_name, rule_description);
        self
    }

    /// Add architectural rule
    pub fn add_architectural_rule(mut self, rule_name: String, rule_description: String) -> Self {
        self.architectural_rules.insert(rule_name, rule_description);
        self
    }
}

impl Default for RefinementPhaseHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl PhaseHandler for RefinementPhaseHandler {
    fn phase(&self) -> WorkflowPhase {
        WorkflowPhase::Refinement
    }

    fn execute(&mut self, context: &PhaseContext) -> WorkflowResult<PhaseOutput> {
        // Get domain logic from previous phase output
        let domain_logic = context
            .previous_output
            .as_ref()
            .and_then(|output| {
                output
                    .data
                    .get("domain_logic")
                    .and_then(|v| serde_json::from_value::<DomainLogic>(v.clone()).ok())
            })
            .ok_or_else(|| WorkflowError::PhaseExecutionFailed {
                phase: "Refinement".to_string(),
                reason: "No domain logic found in previous phase output".to_string(),
            })?;

        // Get clarification answers if available
        let clarification_answers = context
            .previous_output
            .as_ref()
            .and_then(|output| {
                output
                    .data
                    .get("clarification_answers")
                    .and_then(|v| serde_json::from_value::<HashMap<String, String>>(v.clone()).ok())
            })
            .unwrap_or_default();

        // Get original confidence from analysis phase
        let original_confidence = context
            .previous_output
            .as_ref()
            .and_then(|output| output.data.get("confidence").and_then(|v| v.as_f64()))
            .unwrap_or(0.5);

        // Step 1: Refine domain model based on clarification answers
        let (refined_domain_logic, refinements_made) =
            DomainModelRefiner::refine(domain_logic, &clarification_answers);

        // Step 2: Validate refined domain logic against workspace rules
        let validation_results =
            RuleValidator::validate(&refined_domain_logic, &self.workspace_rules);

        // Step 3: Detect conflicts
        let conflicts = ConflictDetector::detect(&refined_domain_logic, None);

        // Step 4: Calculate updated confidence
        let updated_confidence = ConfidenceCalculator::calculate(
            original_confidence,
            &validation_results,
            &conflicts,
            refinements_made.len(),
        );

        // Step 5: Build transparency information
        let mut transparency = TransparencyInfo::new();

        // Add inferences
        for refinement in &refinements_made {
            transparency = transparency.add_inference(Inference::new(
                refinement.clone(),
                "Based on clarification answers".to_string(),
                0.85,
            ));
        }

        // Add validated assumptions
        for rule in &validation_results.passed_rules {
            transparency = transparency.add_validated_assumption(rule.clone());
        }

        // Add recommendations
        if !validation_results.failed_rules.is_empty() {
            transparency = transparency.add_recommendation(
                "Review and fix validation errors before proceeding to generation".to_string(),
            );
        }

        if !conflicts.is_empty() {
            transparency = transparency.add_recommendation(
                "Resolve detected conflicts to improve model quality".to_string(),
            );
        }

        // Step 6: Create refinement result
        let mut refinement = RefinementResult::new(refined_domain_logic);
        refinement.validation_results = validation_results;
        refinement.conflicts = conflicts;
        refinement.confidence = updated_confidence;
        refinement.transparency = transparency;

        // Determine if approval is required
        if !refinement.validation_results.failed_rules.is_empty()
            || refinement.conflicts.iter().any(|c| c.severity >= 4)
        {
            refinement = refinement.with_approval_required(
                "Refinement has validation errors or high-severity conflicts".to_string(),
            );
        }

        // Store refinement result
        self.current_refinement = Some(refinement.clone());

        // Create phase output
        let mut output = PhaseOutput::new(WorkflowPhase::Refinement);

        // Add refinement data to output
        output = output.with_data(
            "refinement_id".to_string(),
            Value::String(refinement.refinement_id.clone()),
        );
        output = output.with_data(
            "refined_domain_logic".to_string(),
            serde_json::to_value(&refinement.refined_domain_logic).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "validation_results".to_string(),
            serde_json::to_value(&refinement.validation_results).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "conflicts".to_string(),
            serde_json::to_value(&refinement.conflicts).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "confidence".to_string(),
            Value::Number(
                serde_json::Number::from_f64(refinement.confidence)
                    .unwrap_or(serde_json::Number::from(0)),
            ),
        );
        output = output.with_data(
            "transparency".to_string(),
            serde_json::to_value(&refinement.transparency).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "requires_approval".to_string(),
            Value::Bool(refinement.requires_approval),
        );

        // Add messages
        output = output.with_message(format!(
            "Refinement complete with confidence: {:.1}%",
            refinement.confidence * 100.0
        ));

        if !refinements_made.is_empty() {
            output = output.with_message(format!(
                "Made {} refinements based on clarifications",
                refinements_made.len()
            ));
        }

        if !refinement.validation_results.passed_rules.is_empty() {
            output = output.with_message(format!(
                "Passed {} validation rules",
                refinement.validation_results.passed_rules.len()
            ));
        }

        if !refinement.validation_results.failed_rules.is_empty() {
            output = output.with_message(format!(
                "⚠ {} validation errors detected",
                refinement.validation_results.failed_rules.len()
            ));
        }

        if !refinement.conflicts.is_empty() {
            output = output.with_message(format!(
                "⚠ Detected {} conflicts during refinement",
                refinement.conflicts.len()
            ));
        }

        if refinement.requires_approval {
            output = output.with_message("⚠ Approval required before proceeding".to_string());
        }

        Ok(output)
    }

    fn description(&self) -> String {
        "Refinement Phase: Refine domain logic based on clarifications and validate against workspace rules".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_refinement_result_creation() {
        let domain_logic = DomainLogic::new();
        let refinement = RefinementResult::new(domain_logic)
            .with_confidence(0.85)
            .with_approval_required("Refinement requires approval".to_string());

        assert_eq!(refinement.confidence, 0.85);
        assert!(refinement.requires_approval);
    }

    #[test]
    fn test_validation_results() {
        let mut results = ValidationResults::new();
        results = results.add_passed_rule("naming_convention".to_string());
        results = results.add_passed_rule("entity_structure".to_string());

        assert_eq!(results.passed_rules.len(), 2);
        assert!(results.is_valid());
    }

    #[test]
    fn test_domain_conflict_creation() {
        let conflict = DomainConflict::new(
            ConflictType::NamingConflict,
            "Entity name conflicts with existing entity".to_string(),
        )
        .add_affected_component("User".to_string())
        .with_severity(4);

        assert_eq!(conflict.conflict_type, ConflictType::NamingConflict);
        assert_eq!(conflict.severity, 4);
    }

    #[test]
    fn test_transparency_info() {
        let mut transparency = TransparencyInfo::new();
        transparency = transparency.add_inference(Inference::new(
            "User entity has email attribute".to_string(),
            "Clarification mentioned user email".to_string(),
            0.95,
        ));
        transparency =
            transparency.add_validated_assumption("Database storage is required".to_string());

        assert_eq!(transparency.inferences.len(), 1);
        assert_eq!(transparency.validated_assumptions.len(), 1);
    }

    #[test]
    fn test_refinement_phase_handler() {
        let handler = RefinementPhaseHandler::new()
            .add_workspace_rule(
                "naming_convention".to_string(),
                "Entities must use PascalCase".to_string(),
            )
            .add_architectural_rule(
                "entity_structure".to_string(),
                "Entities must have id attribute".to_string(),
            );

        assert_eq!(handler.phase(), WorkflowPhase::Refinement);
        assert_eq!(handler.workspace_rules.len(), 1);
        assert_eq!(handler.architectural_rules.len(), 1);
    }
}

/// Domain model refiner for updating domain logic based on clarifications
pub struct DomainModelRefiner;

impl DomainModelRefiner {
    /// Refine domain logic based on clarification answers
    pub fn refine(
        mut domain_logic: DomainLogic,
        clarification_answers: &HashMap<String, String>,
    ) -> (DomainLogic, Vec<String>) {
        let mut refinements = Vec::new();

        // Process each clarification answer
        for (_question_id, answer) in clarification_answers {
            let answer_lower = answer.to_lowercase();

            // Extract entity names from answer
            let entities_to_add = Self::extract_entity_names(&answer_lower);
            for entity_name in entities_to_add {
                if !domain_logic.entities.iter().any(|e| e.name == entity_name) {
                    domain_logic = domain_logic.add_entity(
                        DomainEntity::new(entity_name.clone(), format!("{} entity", entity_name))
                            .as_aggregate_root(),
                    );
                    refinements.push(format!(
                        "Added {} entity based on clarification",
                        entity_name
                    ));
                }
            }

            // Extract relationships from answer
            let relationships = Self::extract_relationships(&answer_lower, &domain_logic);
            for (from, to, rel_type) in relationships {
                if !domain_logic
                    .relationships
                    .iter()
                    .any(|r| r.from_entity == from && r.to_entity == to)
                {
                    domain_logic = domain_logic.add_relationship(
                        EntityRelationship::new(
                            from.clone(),
                            to.clone(),
                            rel_type.clone(),
                            "1:N".to_string(),
                        )
                        .with_description(format!("{} {} {}", from, rel_type, to)),
                    );
                    refinements.push(format!(
                        "Added {}-{} relationship based on clarification",
                        from, to
                    ));
                }
            }

            // Extract attributes from answer
            let attributes = Self::extract_attributes(&answer_lower);
            for (entity_name, attr_name, attr_type) in attributes {
                if let Some(entity) = domain_logic
                    .entities
                    .iter_mut()
                    .find(|e| e.name == entity_name)
                {
                    if !entity.attributes.iter().any(|a| a.name == attr_name) {
                        entity.attributes.push(EntityAttribute::new(
                            attr_name.clone(),
                            attr_type.clone(),
                            false,
                        ));
                        refinements.push(format!(
                            "Added {} attribute to {} entity",
                            attr_name, entity_name
                        ));
                    }
                }
            }
        }

        (domain_logic, refinements)
    }

    /// Extract entity names from clarification answer
    fn extract_entity_names(answer: &str) -> Vec<String> {
        let mut entities = Vec::new();

        // Common entity patterns
        let patterns = vec![
            ("user", "User"),
            ("order", "Order"),
            ("product", "Product"),
            ("customer", "Customer"),
            ("payment", "Payment"),
            ("invoice", "Invoice"),
            ("account", "Account"),
            ("transaction", "Transaction"),
            ("category", "Category"),
            ("tag", "Tag"),
        ];

        for (pattern, entity_name) in patterns {
            if answer.contains(pattern) {
                entities.push(entity_name.to_string());
            }
        }

        entities
    }

    /// Extract relationships from clarification answer
    fn extract_relationships(
        answer: &str,
        domain_logic: &DomainLogic,
    ) -> Vec<(String, String, String)> {
        let mut relationships = Vec::new();

        // Common relationship patterns
        if answer.contains("has many") || answer.contains("has_many") {
            // Find entities and create has_many relationship
            for entity in &domain_logic.entities {
                if answer.contains(&entity.name.to_lowercase()) {
                    for other in &domain_logic.entities {
                        if entity.name != other.name && answer.contains(&other.name.to_lowercase())
                        {
                            relationships.push((
                                entity.name.clone(),
                                other.name.clone(),
                                "has_many".to_string(),
                            ));
                        }
                    }
                }
            }
        }

        if answer.contains("belongs to") || answer.contains("belongs_to") {
            // Find entities and create belongs_to relationship
            for entity in &domain_logic.entities {
                if answer.contains(&entity.name.to_lowercase()) {
                    for other in &domain_logic.entities {
                        if entity.name != other.name && answer.contains(&other.name.to_lowercase())
                        {
                            relationships.push((
                                entity.name.clone(),
                                other.name.clone(),
                                "belongs_to".to_string(),
                            ));
                        }
                    }
                }
            }
        }

        relationships
    }

    /// Extract attributes from clarification answer
    fn extract_attributes(answer: &str) -> Vec<(String, String, String)> {
        let mut attributes = Vec::new();

        // Common attribute patterns
        let patterns = vec![
            ("email", "email", "String"),
            ("name", "name", "String"),
            ("price", "price", "Decimal"),
            ("quantity", "quantity", "Integer"),
            ("date", "date", "DateTime"),
            ("status", "status", "String"),
            ("description", "description", "String"),
            ("amount", "amount", "Decimal"),
        ];

        for (pattern, attr_name, attr_type) in patterns {
            if answer.contains(pattern) {
                // Try to find which entity this belongs to
                if answer.contains("user") {
                    attributes.push((
                        "User".to_string(),
                        attr_name.to_string(),
                        attr_type.to_string(),
                    ));
                } else if answer.contains("order") {
                    attributes.push((
                        "Order".to_string(),
                        attr_name.to_string(),
                        attr_type.to_string(),
                    ));
                } else if answer.contains("product") {
                    attributes.push((
                        "Product".to_string(),
                        attr_name.to_string(),
                        attr_type.to_string(),
                    ));
                }
            }
        }

        attributes
    }
}

/// Rule validator for validating domain logic against workspace rules
pub struct RuleValidator;

impl RuleValidator {
    /// Validate domain logic against workspace rules
    pub fn validate(
        domain_logic: &DomainLogic,
        workspace_rules: &HashMap<String, String>,
    ) -> ValidationResults {
        let mut results = ValidationResults::new();

        // Validate entity naming conventions
        results = Self::validate_entity_naming(domain_logic, results);

        // Validate entity structure
        results = Self::validate_entity_structure(domain_logic, results);

        // Validate relationships
        results = Self::validate_relationships(domain_logic, results);

        // Validate against workspace rules
        results = Self::validate_workspace_rules(domain_logic, workspace_rules, results);

        // Check for circular dependencies
        if Self::has_circular_dependency(domain_logic) {
            results = results.add_failed_rule(
                ValidationError::new(
                    "circular_dependency".to_string(),
                    "Circular dependency detected in entity relationships".to_string(),
                    "relationships".to_string(),
                )
                .with_suggested_fix(
                    "Review and restructure relationships to eliminate cycles".to_string(),
                ),
            );
        } else {
            results = results.add_passed_rule("no_circular_dependencies".to_string());
        }

        // Set overall status
        results.status = if results.failed_rules.is_empty() {
            if results.warnings.is_empty() {
                ValidationStatus::Passed
            } else {
                ValidationStatus::WarningOnly
            }
        } else {
            ValidationStatus::Failed
        };

        results
    }

    /// Validate entity naming conventions
    fn validate_entity_naming(
        domain_logic: &DomainLogic,
        mut results: ValidationResults,
    ) -> ValidationResults {
        for entity in &domain_logic.entities {
            // Check PascalCase naming
            if entity.name.chars().next().unwrap_or('a').is_lowercase() {
                results = results.add_failed_rule(
                    ValidationError::new(
                        "naming_convention_violation".to_string(),
                        format!("Entity '{}' should use PascalCase", entity.name),
                        entity.name.clone(),
                    )
                    .with_suggested_fix(format!("Rename to {}", capitalize_first(&entity.name))),
                );
            } else if entity.name.contains('_') {
                results = results.add_warning(
                    ValidationWarning::new(
                        "naming_convention_warning".to_string(),
                        format!(
                            "Entity '{}' uses snake_case instead of PascalCase",
                            entity.name
                        ),
                        entity.name.clone(),
                    )
                    .with_severity(2),
                );
            } else {
                results = results.add_passed_rule(format!("entity_{}_naming_valid", entity.name));
            }
        }

        results
    }

    /// Validate entity structure
    fn validate_entity_structure(
        domain_logic: &DomainLogic,
        mut results: ValidationResults,
    ) -> ValidationResults {
        for entity in &domain_logic.entities {
            // Check for required attributes in aggregate roots
            if entity.is_aggregate_root {
                if !entity.attributes.iter().any(|a| a.name == "id") {
                    results = results.add_failed_rule(
                        ValidationError::new(
                            "missing_id_attribute".to_string(),
                            format!(
                                "Aggregate root '{}' must have an 'id' attribute",
                                entity.name
                            ),
                            entity.name.clone(),
                        )
                        .with_suggested_fix(
                            "Add 'id' attribute of type UUID or String".to_string(),
                        ),
                    );
                } else {
                    results = results.add_passed_rule(format!("entity_{}_has_id", entity.name));
                }

                // Check for timestamp attributes
                let has_timestamps = entity
                    .attributes
                    .iter()
                    .any(|a| a.name == "created_at" || a.name == "updated_at");
                if !has_timestamps {
                    results = results.add_warning(
                        ValidationWarning::new(
                            "missing_timestamps".to_string(),
                            format!(
                                "Aggregate root '{}' should have created_at and updated_at",
                                entity.name
                            ),
                            entity.name.clone(),
                        )
                        .with_severity(2),
                    );
                }
            }

            // Check for empty entities
            if entity.attributes.is_empty() {
                results = results.add_warning(
                    ValidationWarning::new(
                        "empty_entity".to_string(),
                        format!("Entity '{}' has no attributes", entity.name),
                        entity.name.clone(),
                    )
                    .with_severity(3),
                );
            }
        }

        results
    }

    /// Validate relationships
    fn validate_relationships(
        domain_logic: &DomainLogic,
        mut results: ValidationResults,
    ) -> ValidationResults {
        for rel in &domain_logic.relationships {
            // Check that both entities exist
            let from_exists = domain_logic
                .entities
                .iter()
                .any(|e| e.name == rel.from_entity);
            let to_exists = domain_logic
                .entities
                .iter()
                .any(|e| e.name == rel.to_entity);

            if !from_exists {
                results = results.add_failed_rule(
                    ValidationError::new(
                        "missing_entity".to_string(),
                        format!(
                            "Relationship references non-existent entity '{}'",
                            rel.from_entity
                        ),
                        format!("{}->{}", rel.from_entity, rel.to_entity),
                    )
                    .with_suggested_fix(format!("Create entity '{}'", rel.from_entity)),
                );
            }

            if !to_exists {
                results = results.add_failed_rule(
                    ValidationError::new(
                        "missing_entity".to_string(),
                        format!(
                            "Relationship references non-existent entity '{}'",
                            rel.to_entity
                        ),
                        format!("{}->{}", rel.from_entity, rel.to_entity),
                    )
                    .with_suggested_fix(format!("Create entity '{}'", rel.to_entity)),
                );
            }

            if from_exists && to_exists {
                results = results.add_passed_rule(format!(
                    "relationship_{}_to_{}_valid",
                    rel.from_entity, rel.to_entity
                ));
            }
        }

        results
    }

    /// Validate against workspace rules
    fn validate_workspace_rules(
        domain_logic: &DomainLogic,
        workspace_rules: &HashMap<String, String>,
        mut results: ValidationResults,
    ) -> ValidationResults {
        // Check each workspace rule
        for (rule_name, _rule_description) in workspace_rules {
            match rule_name.as_str() {
                "require_aggregate_roots" => {
                    if domain_logic.entities.iter().any(|e| e.is_aggregate_root) {
                        results = results.add_passed_rule("has_aggregate_roots".to_string());
                    } else {
                        results = results.add_warning(
                            ValidationWarning::new(
                                "no_aggregate_roots".to_string(),
                                "No aggregate roots defined in domain logic".to_string(),
                                "entities".to_string(),
                            )
                            .with_severity(2),
                        );
                    }
                }
                "require_events" => {
                    if !domain_logic.events.is_empty() {
                        results = results.add_passed_rule("has_events".to_string());
                    } else {
                        results = results.add_warning(
                            ValidationWarning::new(
                                "no_events".to_string(),
                                "No domain events defined".to_string(),
                                "events".to_string(),
                            )
                            .with_severity(2),
                        );
                    }
                }
                _ => {
                    results =
                        results.add_passed_rule(format!("workspace_rule_{}_checked", rule_name));
                }
            }
        }

        results
    }

    /// Check if domain logic has circular dependencies using depth-first search
    fn has_circular_dependency(domain_logic: &DomainLogic) -> bool {
        let mut visited = std::collections::HashSet::new();
        let mut rec_stack = std::collections::HashSet::new();

        for entity in &domain_logic.entities {
            if !visited.contains(&entity.name) {
                if Self::has_cycle_dfs(&entity.name, domain_logic, &mut visited, &mut rec_stack) {
                    return true;
                }
            }
        }

        false
    }

    /// Depth-first search for cycle detection
    fn has_cycle_dfs(
        entity: &str,
        domain_logic: &DomainLogic,
        visited: &mut std::collections::HashSet<String>,
        rec_stack: &mut std::collections::HashSet<String>,
    ) -> bool {
        visited.insert(entity.to_string());
        rec_stack.insert(entity.to_string());

        // Find all relationships from this entity
        for rel in &domain_logic.relationships {
            if rel.from_entity == entity {
                if !visited.contains(&rel.to_entity) {
                    if Self::has_cycle_dfs(&rel.to_entity, domain_logic, visited, rec_stack) {
                        return true;
                    }
                } else if rec_stack.contains(&rel.to_entity) {
                    return true;
                }
            }
        }

        rec_stack.remove(entity);
        false
    }
}

/// Conflict detector for identifying conflicts in domain logic
pub struct ConflictDetector;

impl ConflictDetector {
    /// Detect conflicts in domain logic
    pub fn detect(
        domain_logic: &DomainLogic,
        existing_metadata: Option<&DomainLogic>,
    ) -> Vec<DomainConflict> {
        let mut conflicts = Vec::new();

        // Check for internal conflicts first
        conflicts.extend(Self::detect_internal_conflicts(domain_logic));

        // Check for conflicts with existing metadata
        if let Some(existing) = existing_metadata {
            conflicts.extend(Self::detect_naming_conflicts(domain_logic, existing));
            conflicts.extend(Self::detect_attribute_conflicts(domain_logic, existing));
            conflicts.extend(Self::detect_relationship_conflicts(domain_logic, existing));
            conflicts.extend(Self::detect_type_conflicts(domain_logic, existing));
        }

        conflicts
    }

    /// Detect internal conflicts within domain logic
    fn detect_internal_conflicts(domain_logic: &DomainLogic) -> Vec<DomainConflict> {
        let mut conflicts = Vec::new();

        // Check for duplicate entity names
        let mut entity_names = std::collections::HashSet::new();
        for entity in &domain_logic.entities {
            if !entity_names.insert(&entity.name) {
                conflicts.push(
                    DomainConflict::new(
                        ConflictType::NamingConflict,
                        format!("Duplicate entity name: '{}'", entity.name),
                    )
                    .add_affected_component(entity.name.clone())
                    .with_suggested_resolution("Remove or rename duplicate entity".to_string())
                    .with_severity(5),
                );
            }
        }

        // Check for duplicate attribute names within entities
        for entity in &domain_logic.entities {
            let mut attr_names = std::collections::HashSet::new();
            for attr in &entity.attributes {
                if !attr_names.insert(&attr.name) {
                    conflicts.push(
                        DomainConflict::new(
                            ConflictType::AttributeConflict,
                            format!(
                                "Duplicate attribute '{}' in entity '{}'",
                                attr.name, entity.name
                            ),
                        )
                        .add_affected_component(format!("{}.{}", entity.name, attr.name))
                        .with_severity(4),
                    );
                }
            }
        }

        // Check for self-referential relationships
        for rel in &domain_logic.relationships {
            if rel.from_entity == rel.to_entity {
                conflicts.push(
                    DomainConflict::new(
                        ConflictType::RelationshipConflict,
                        format!(
                            "Self-referential relationship detected for entity '{}'",
                            rel.from_entity
                        ),
                    )
                    .add_affected_component(rel.from_entity.clone())
                    .with_suggested_resolution(
                        "Review if self-reference is intentional".to_string(),
                    )
                    .with_severity(2),
                );
            }
        }

        conflicts
    }

    /// Detect naming conflicts with existing metadata
    fn detect_naming_conflicts(
        domain_logic: &DomainLogic,
        existing: &DomainLogic,
    ) -> Vec<DomainConflict> {
        let mut conflicts = Vec::new();

        for entity in &domain_logic.entities {
            if existing.entities.iter().any(|e| e.name == entity.name) {
                conflicts.push(
                    DomainConflict::new(
                        ConflictType::NamingConflict,
                        format!("Entity '{}' already exists in metadata", entity.name),
                    )
                    .add_affected_component(entity.name.clone())
                    .with_suggested_resolution(format!(
                        "Rename to '{}New' or merge with existing entity",
                        entity.name
                    ))
                    .with_severity(4),
                );
            }
        }

        conflicts
    }

    /// Detect attribute conflicts with existing metadata
    fn detect_attribute_conflicts(
        domain_logic: &DomainLogic,
        existing: &DomainLogic,
    ) -> Vec<DomainConflict> {
        let mut conflicts = Vec::new();

        for entity in &domain_logic.entities {
            if let Some(existing_entity) = existing.entities.iter().find(|e| e.name == entity.name)
            {
                for attr in &entity.attributes {
                    if let Some(existing_attr) = existing_entity
                        .attributes
                        .iter()
                        .find(|a| a.name == attr.name)
                    {
                        if existing_attr.attribute_type != attr.attribute_type {
                            conflicts.push(
                                DomainConflict::new(
                                    ConflictType::AttributeConflict,
                                    format!(
                                        "Attribute '{}' type mismatch: {} vs {}",
                                        attr.name,
                                        attr.attribute_type,
                                        existing_attr.attribute_type
                                    ),
                                )
                                .add_affected_component(format!("{}.{}", entity.name, attr.name))
                                .with_suggested_resolution(format!(
                                    "Align type to {} or rename attribute",
                                    existing_attr.attribute_type
                                ))
                                .with_severity(3),
                            );
                        }
                    }
                }
            }
        }

        conflicts
    }

    /// Detect relationship conflicts with existing metadata
    fn detect_relationship_conflicts(
        domain_logic: &DomainLogic,
        existing: &DomainLogic,
    ) -> Vec<DomainConflict> {
        let mut conflicts = Vec::new();

        for rel in &domain_logic.relationships {
            if let Some(existing_rel) = existing
                .relationships
                .iter()
                .find(|r| r.from_entity == rel.from_entity && r.to_entity == rel.to_entity)
            {
                if existing_rel.relationship_type != rel.relationship_type {
                    conflicts.push(
                        DomainConflict::new(
                            ConflictType::RelationshipConflict,
                            format!(
                                "Relationship type mismatch between {} and {}: {} vs {}",
                                rel.from_entity,
                                rel.to_entity,
                                rel.relationship_type,
                                existing_rel.relationship_type
                            ),
                        )
                        .add_affected_component(format!("{}->{}", rel.from_entity, rel.to_entity))
                        .with_severity(3),
                    );
                }
            }
        }

        conflicts
    }

    /// Detect type conflicts
    fn detect_type_conflicts(
        domain_logic: &DomainLogic,
        _existing: &DomainLogic,
    ) -> Vec<DomainConflict> {
        let mut conflicts = Vec::new();

        // Check for invalid attribute types
        let valid_types = vec![
            "String", "Integer", "Decimal", "Boolean", "DateTime", "Date", "UUID", "JSON", "Array",
            "Object",
        ];

        for entity in &domain_logic.entities {
            for attr in &entity.attributes {
                if !valid_types.contains(&attr.attribute_type.as_str()) {
                    conflicts.push(
                        DomainConflict::new(
                            ConflictType::TypeMismatch,
                            format!(
                                "Invalid attribute type '{}' for {}.{}",
                                attr.attribute_type, entity.name, attr.name
                            ),
                        )
                        .add_affected_component(format!("{}.{}", entity.name, attr.name))
                        .with_suggested_resolution(format!(
                            "Use one of: {}",
                            valid_types.join(", ")
                        ))
                        .with_severity(4),
                    );
                }
            }
        }

        conflicts
    }
}

/// Confidence calculator for updating confidence score after refinement
pub struct ConfidenceCalculator;

impl ConfidenceCalculator {
    /// Calculate updated confidence score
    pub fn calculate(
        original_confidence: f64,
        validation_results: &ValidationResults,
        conflicts: &[DomainConflict],
        refinements_made: usize,
    ) -> f64 {
        let mut confidence = original_confidence;

        // Increase confidence for successful validations
        let passed_count = validation_results.passed_rules.len() as f64;
        let validation_boost = (passed_count / 10.0).min(0.25);
        confidence += validation_boost;

        // Decrease confidence for validation failures
        let failed_count = validation_results.failed_rules.len() as f64;
        let validation_penalty = (failed_count / 3.0).min(0.4);
        confidence -= validation_penalty;

        // Decrease confidence for warnings
        let warning_count = validation_results.warnings.len() as f64;
        let warning_penalty = (warning_count / 10.0).min(0.15);
        confidence -= warning_penalty;

        // Decrease confidence for conflicts, weighted by severity
        let conflict_penalty = Self::calculate_conflict_penalty(conflicts);
        confidence -= conflict_penalty;

        // Increase confidence for refinements made
        let refinement_boost = (refinements_made as f64 / 5.0).min(0.2);
        confidence += refinement_boost;

        // Bonus for no critical issues
        if validation_results.failed_rules.is_empty() && conflicts.is_empty() {
            confidence += 0.1;
        }

        // Normalize to 0.0-1.0 range
        confidence.clamp(0.0, 1.0)
    }

    /// Calculate penalty based on conflict severity
    fn calculate_conflict_penalty(conflicts: &[DomainConflict]) -> f64 {
        let mut penalty = 0.0;

        for conflict in conflicts {
            // Weight penalty by severity (1-5)
            let severity_weight = conflict.severity as f64 / 5.0;
            penalty += severity_weight * 0.05;
        }

        penalty.min(0.3)
    }
}

/// Helper function to capitalize first letter
fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

#[cfg(test)]
mod refinement_tests {
    use super::*;

    #[test]
    fn test_domain_model_refiner() {
        let domain_logic = DomainLogic::new();
        let mut answers = HashMap::new();
        answers.insert("q1".to_string(), "user management".to_string());

        let (refined, refinements) = DomainModelRefiner::refine(domain_logic, &answers);

        assert!(!refined.entities.is_empty());
        assert!(!refinements.is_empty());
    }

    #[test]
    fn test_rule_validator() {
        let mut domain_logic = DomainLogic::new();
        domain_logic = domain_logic.add_entity(
            DomainEntity::new("User".to_string(), "User entity".to_string())
                .add_attribute(EntityAttribute::new(
                    "id".to_string(),
                    "UUID".to_string(),
                    true,
                ))
                .as_aggregate_root(),
        );

        let workspace_rules = HashMap::new();
        let results = RuleValidator::validate(&domain_logic, &workspace_rules);

        assert!(results.is_valid());
    }

    #[test]
    fn test_conflict_detector() {
        let domain_logic = DomainLogic::new();
        let conflicts = ConflictDetector::detect(&domain_logic, None);

        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_confidence_calculator() {
        let validation_results = ValidationResults::new();
        let conflicts = vec![];

        let confidence = ConfidenceCalculator::calculate(0.7, &validation_results, &conflicts, 2);

        assert!(confidence > 0.0 && confidence <= 1.0);
    }
}
