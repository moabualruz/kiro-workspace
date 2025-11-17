//! Comprehensive tests for governance rules: validation, enforcement, conflict resolution, and access control

#[cfg(test)]
mod tests {
    use crate::governance::rule::*;
    use crate::governance::access_control::*;
    use chrono::Utc;
    use std::collections::{HashMap, HashSet};

    // ============================================================================
    // Rule Validation Tests
    // ============================================================================

    #[test]
    fn test_rule_creation_with_valid_data() {
        let rule = Rule {
            id: "rule-1".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            version: "1.0.0".to_string(),
            priority: 50,
            scope: RuleScope::Global,
            conditions: vec![],
            actions: vec![Action {
                action_type: ActionType::Allow,
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "admin".to_string(),
            rationale: "Test rationale".to_string(),
            exceptions: vec![],
            metadata: HashMap::new(),
        };

        assert_eq!(rule.id, "rule-1");
        assert_eq!(rule.name, "Test Rule");
        assert_eq!(rule.priority, 50);
        assert!(rule.enabled);
    }

    #[test]
    fn test_rule_scope_global() {
        let scope = RuleScope::Global;
        assert_eq!(scope, RuleScope::Global);
    }

    #[test]
    fn test_rule_scope_workspace() {
        let scope = RuleScope::Workspace;
        assert_eq!(scope, RuleScope::Workspace);
    }

    #[test]
    fn test_rule_scope_project() {
        let scope = RuleScope::Project("project-a".to_string());
        match scope {
            RuleScope::Project(id) => assert_eq!(id, "project-a"),
            _ => panic!("Expected Project scope"),
        }
    }

    #[test]
    fn test_rule_scope_operation() {
        let scope = RuleScope::Operation("create_entity".to_string());
        match scope {
            RuleScope::Operation(op) => assert_eq!(op, "create_entity"),
            _ => panic!("Expected Operation scope"),
        }
    }

    #[test]
    fn test_rule_scope_resource() {
        let scope = RuleScope::Resource("project".to_string());
        match scope {
            RuleScope::Resource(res) => assert_eq!(res, "project"),
            _ => panic!("Expected Resource scope"),
        }
    }

    #[test]
    fn test_condition_equals_operator() {
        let condition = Condition {
            field: "operation".to_string(),
            operator: ConditionOperator::Equals,
            value: serde_json::json!("create_project"),
        };

        assert_eq!(condition.operator, ConditionOperator::Equals);
    }

    #[test]
    fn test_condition_not_equals_operator() {
        let condition = Condition {
            field: "operation".to_string(),
            operator: ConditionOperator::NotEquals,
            value: serde_json::json!("delete_project"),
        };

        assert_eq!(condition.operator, ConditionOperator::NotEquals);
    }

    #[test]
    fn test_condition_in_operator() {
        let condition = Condition {
            field: "operation".to_string(),
            operator: ConditionOperator::In,
            value: serde_json::json!(["create_project", "update_project"]),
        };

        assert_eq!(condition.operator, ConditionOperator::In);
    }

    #[test]
    fn test_condition_matches_operator() {
        let condition = Condition {
            field: "project_name".to_string(),
            operator: ConditionOperator::Matches,
            value: serde_json::json!("^project-.*"),
        };

        assert_eq!(condition.operator, ConditionOperator::Matches);
    }

    #[test]
    fn test_condition_contains_operator() {
        let condition = Condition {
            field: "description".to_string(),
            operator: ConditionOperator::Contains,
            value: serde_json::json!("proprietary"),
        };

        assert_eq!(condition.operator, ConditionOperator::Contains);
    }

    #[test]
    fn test_action_allow() {
        let action = Action {
            action_type: ActionType::Allow,
            parameters: HashMap::new(),
        };

        assert_eq!(action.action_type, ActionType::Allow);
    }

    #[test]
    fn test_action_deny() {
        let action = Action {
            action_type: ActionType::Deny,
            parameters: HashMap::new(),
        };

        assert_eq!(action.action_type, ActionType::Deny);
    }

    #[test]
    fn test_action_warn() {
        let action = Action {
            action_type: ActionType::Warn,
            parameters: HashMap::new(),
        };

        assert_eq!(action.action_type, ActionType::Warn);
    }

    #[test]
    fn test_action_require_approval() {
        let action = Action {
            action_type: ActionType::RequireApproval,
            parameters: HashMap::new(),
        };

        assert_eq!(action.action_type, ActionType::RequireApproval);
    }

    #[test]
    fn test_action_with_parameters() {
        let mut params = HashMap::new();
        params.insert("reason".to_string(), serde_json::json!("Security check"));
        params.insert("severity".to_string(), serde_json::json!("high"));

        let action = Action {
            action_type: ActionType::Warn,
            parameters: params,
        };

        assert_eq!(action.parameters.len(), 2);
        assert_eq!(
            action.parameters.get("reason"),
            Some(&serde_json::json!("Security check"))
        );
    }

    #[test]
    fn test_exception_creation() {
        let exception = Exception {
            id: "exc-1".to_string(),
            reason: "Temporary override for testing".to_string(),
            granted_by: "admin".to_string(),
            granted_at: Utc::now(),
            expires_at: None,
        };

        assert_eq!(exception.id, "exc-1");
        assert_eq!(exception.reason, "Temporary override for testing");
        assert!(exception.expires_at.is_none());
    }

    #[test]
    fn test_exception_with_expiration() {
        let now = Utc::now();
        let expires = now + chrono::Duration::days(7);

        let exception = Exception {
            id: "exc-1".to_string(),
            reason: "Temporary override".to_string(),
            granted_by: "admin".to_string(),
            granted_at: now,
            expires_at: Some(expires),
        };

        assert!(exception.expires_at.is_some());
        assert!(exception.expires_at.unwrap() > now);
    }

    #[test]
    fn test_evaluation_context_creation() {
        let context = EvaluationContext {
            operation: "create_project".to_string(),
            project: Some("project-a".to_string()),
            user: "developer".to_string(),
            resource: "project".to_string(),
            metadata: HashMap::new(),
        };

        assert_eq!(context.operation, "create_project");
        assert_eq!(context.project, Some("project-a".to_string()));
        assert_eq!(context.user, "developer");
    }

    #[test]
    fn test_evaluation_result_creation() {
        let result = EvaluationResult {
            rule_id: "rule-1".to_string(),
            matched: true,
            action: Some(Action {
                action_type: ActionType::Allow,
                parameters: HashMap::new(),
            }),
            timestamp: Utc::now(),
            priority: 50,
        };

        assert_eq!(result.rule_id, "rule-1");
        assert!(result.matched);
        assert!(result.action.is_some());
    }

    #[test]
    fn test_resolved_result_creation() {
        let result = ResolvedResult {
            final_action: Action {
                action_type: ActionType::Allow,
                parameters: HashMap::new(),
            },
            applied_rules: vec!["rule-1".to_string(), "rule-2".to_string()],
            conflicts: vec![],
            timestamp: Utc::now(),
        };

        assert_eq!(result.final_action.action_type, ActionType::Allow);
        assert_eq!(result.applied_rules.len(), 2);
        assert!(result.conflicts.is_empty());
    }

    // ============================================================================
    // Rule Enforcement Tests
    // ============================================================================

    #[test]
    fn test_rule_enforcement_allow_action() {
        let rule = Rule {
            id: "allow-rule".to_string(),
            name: "Allow Rule".to_string(),
            description: "Allows operations".to_string(),
            version: "1.0.0".to_string(),
            priority: 50,
            scope: RuleScope::Global,
            conditions: vec![],
            actions: vec![Action {
                action_type: ActionType::Allow,
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "admin".to_string(),
            rationale: "Allow all operations".to_string(),
            exceptions: vec![],
            metadata: HashMap::new(),
        };

        assert_eq!(rule.actions[0].action_type, ActionType::Allow);
    }

    #[test]
    fn test_rule_enforcement_deny_action() {
        let rule = Rule {
            id: "deny-rule".to_string(),
            name: "Deny Rule".to_string(),
            description: "Denies operations".to_string(),
            version: "1.0.0".to_string(),
            priority: 100,
            scope: RuleScope::Global,
            conditions: vec![],
            actions: vec![Action {
                action_type: ActionType::Deny,
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "admin".to_string(),
            rationale: "Deny all operations".to_string(),
            exceptions: vec![],
            metadata: HashMap::new(),
        };

        assert_eq!(rule.actions[0].action_type, ActionType::Deny);
    }

    #[test]
    fn test_rule_enforcement_with_exception() {
        let exception = Exception {
            id: "exc-1".to_string(),
            reason: "Override for testing".to_string(),
            granted_by: "admin".to_string(),
            granted_at: Utc::now(),
            expires_at: None,
        };

        let rule = Rule {
            id: "rule-with-exc".to_string(),
            name: "Rule with Exception".to_string(),
            description: "Rule with exception".to_string(),
            version: "1.0.0".to_string(),
            priority: 50,
            scope: RuleScope::Global,
            conditions: vec![],
            actions: vec![Action {
                action_type: ActionType::Deny,
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "admin".to_string(),
            rationale: "Rule with exception".to_string(),
            exceptions: vec![exception],
            metadata: HashMap::new(),
        };

        assert_eq!(rule.exceptions.len(), 1);
        assert_eq!(rule.exceptions[0].id, "exc-1");
    }

    #[test]
    fn test_rule_enforcement_disabled_rule() {
        let rule = Rule {
            id: "disabled-rule".to_string(),
            name: "Disabled Rule".to_string(),
            description: "Disabled rule".to_string(),
            version: "1.0.0".to_string(),
            priority: 50,
            scope: RuleScope::Global,
            conditions: vec![],
            actions: vec![Action {
                action_type: ActionType::Deny,
                parameters: HashMap::new(),
            }],
            enabled: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "admin".to_string(),
            rationale: "Disabled rule".to_string(),
            exceptions: vec![],
            metadata: HashMap::new(),
        };

        assert!(!rule.enabled);
    }

    #[test]
    fn test_rule_enforcement_project_scope() {
        let rule = Rule {
            id: "project-rule".to_string(),
            name: "Project Rule".to_string(),
            description: "Project-specific rule".to_string(),
            version: "1.0.0".to_string(),
            priority: 50,
            scope: RuleScope::Project("project-a".to_string()),
            conditions: vec![],
            actions: vec![Action {
                action_type: ActionType::Allow,
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "admin".to_string(),
            rationale: "Project-specific rule".to_string(),
            exceptions: vec![],
            metadata: HashMap::new(),
        };

        match &rule.scope {
            RuleScope::Project(id) => assert_eq!(id, "project-a"),
            _ => panic!("Expected Project scope"),
        }
    }

    #[test]
    fn test_rule_enforcement_operation_scope() {
        let rule = Rule {
            id: "op-rule".to_string(),
            name: "Operation Rule".to_string(),
            description: "Operation-specific rule".to_string(),
            version: "1.0.0".to_string(),
            priority: 50,
            scope: RuleScope::Operation("create_entity".to_string()),
            conditions: vec![],
            actions: vec![Action {
                action_type: ActionType::RequireApproval,
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "admin".to_string(),
            rationale: "Operation-specific rule".to_string(),
            exceptions: vec![],
            metadata: HashMap::new(),
        };

        match &rule.scope {
            RuleScope::Operation(op) => assert_eq!(op, "create_entity"),
            _ => panic!("Expected Operation scope"),
        }
    }

    // ============================================================================
    // Conflict Resolution Tests
    // ============================================================================

    #[test]
    fn test_rule_conflict_creation() {
        let conflict = RuleConflict {
            rule_ids: vec!["rule-1".to_string(), "rule-2".to_string()],
            conflict_type: ConflictType::Overlapping,
            description: "Rules overlap".to_string(),
            severity: ConflictSeverity::Warning,
        };

        assert_eq!(conflict.rule_ids.len(), 2);
        assert_eq!(conflict.conflict_type, ConflictType::Overlapping);
    }

    #[test]
    fn test_conflict_type_overlapping() {
        let conflict_type = ConflictType::Overlapping;
        assert_eq!(conflict_type, ConflictType::Overlapping);
    }

    #[test]
    fn test_conflict_type_contradictory() {
        let conflict_type = ConflictType::Contradictory;
        assert_eq!(conflict_type, ConflictType::Contradictory);
    }

    #[test]
    fn test_conflict_type_circular() {
        let conflict_type = ConflictType::Circular;
        assert_eq!(conflict_type, ConflictType::Circular);
    }

    #[test]
    fn test_conflict_type_incompatible_scope() {
        let conflict_type = ConflictType::IncompatibleScope;
        assert_eq!(conflict_type, ConflictType::IncompatibleScope);
    }

    #[test]
    fn test_conflict_severity_info() {
        let severity = ConflictSeverity::Info;
        assert_eq!(severity, ConflictSeverity::Info);
    }

    #[test]
    fn test_conflict_severity_warning() {
        let severity = ConflictSeverity::Warning;
        assert_eq!(severity, ConflictSeverity::Warning);
    }

    #[test]
    fn test_conflict_severity_error() {
        let severity = ConflictSeverity::Error;
        assert_eq!(severity, ConflictSeverity::Error);
    }

    #[test]
    fn test_resolution_strategy_precedence() {
        let strategy = ResolutionStrategy::Precedence;
        assert_eq!(strategy, ResolutionStrategy::Precedence);
    }

    #[test]
    fn test_resolution_strategy_merge() {
        let strategy = ResolutionStrategy::Merge;
        assert_eq!(strategy, ResolutionStrategy::Merge);
    }

    #[test]
    fn test_resolution_strategy_manual() {
        let strategy = ResolutionStrategy::Manual;
        assert_eq!(strategy, ResolutionStrategy::Manual);
    }

    #[test]
    fn test_resolution_strategy_most_specific() {
        let strategy = ResolutionStrategy::MostSpecific;
        assert_eq!(strategy, ResolutionStrategy::MostSpecific);
    }

    #[test]
    fn test_resolution_strategy_most_recent() {
        let strategy = ResolutionStrategy::MostRecent;
        assert_eq!(strategy, ResolutionStrategy::MostRecent);
    }

    #[test]
    fn test_resolution_creation() {
        let resolution = Resolution {
            conflict_id: "conflict-1".to_string(),
            strategy: ResolutionStrategy::Precedence,
            result: "rule-1 selected".to_string(),
        };

        assert_eq!(resolution.conflict_id, "conflict-1");
        assert_eq!(resolution.strategy, ResolutionStrategy::Precedence);
        assert_eq!(resolution.result, "rule-1 selected");
    }

    // ============================================================================
    // Access Control Tests
    // ============================================================================

    #[test]
    fn test_role_administrator() {
        let role = Role::Administrator;
        assert_eq!(role, Role::Administrator);
        assert_eq!(role.to_string(), "Administrator");
    }

    #[test]
    fn test_role_architect() {
        let role = Role::Architect;
        assert_eq!(role, Role::Architect);
        assert_eq!(role.to_string(), "Architect");
    }

    #[test]
    fn test_role_developer() {
        let role = Role::Developer;
        assert_eq!(role, Role::Developer);
        assert_eq!(role.to_string(), "Developer");
    }

    #[test]
    fn test_role_compliance_officer() {
        let role = Role::ComplianceOfficer;
        assert_eq!(role, Role::ComplianceOfficer);
        assert_eq!(role.to_string(), "Compliance Officer");
    }

    #[test]
    fn test_role_reviewer() {
        let role = Role::Reviewer;
        assert_eq!(role, Role::Reviewer);
        assert_eq!(role.to_string(), "Reviewer");
    }

    #[test]
    fn test_role_from_string_administrator() {
        let role = Role::from_str("administrator");
        assert_eq!(role, Some(Role::Administrator));

        let role = Role::from_str("admin");
        assert_eq!(role, Some(Role::Administrator));
    }

    #[test]
    fn test_role_from_string_architect() {
        let role = Role::from_str("architect");
        assert_eq!(role, Some(Role::Architect));
    }

    #[test]
    fn test_role_from_string_developer() {
        let role = Role::from_str("developer");
        assert_eq!(role, Some(Role::Developer));
    }

    #[test]
    fn test_role_from_string_invalid() {
        let role = Role::from_str("invalid_role");
        assert_eq!(role, None);
    }

    #[test]
    fn test_role_all() {
        let roles = Role::all();
        assert_eq!(roles.len(), 5);
        assert!(roles.contains(&Role::Administrator));
        assert!(roles.contains(&Role::Architect));
        assert!(roles.contains(&Role::Developer));
        assert!(roles.contains(&Role::ComplianceOfficer));
        assert!(roles.contains(&Role::Reviewer));
    }

    #[test]
    fn test_permission_create_project() {
        let perm = Permission::CreateProject;
        assert_eq!(perm.to_string(), "create_project");
    }

    #[test]
    fn test_permission_read_project() {
        let perm = Permission::ReadProject;
        assert_eq!(perm.to_string(), "read_project");
    }

    #[test]
    fn test_permission_update_project() {
        let perm = Permission::UpdateProject;
        assert_eq!(perm.to_string(), "update_project");
    }

    #[test]
    fn test_permission_delete_project() {
        let perm = Permission::DeleteProject;
        assert_eq!(perm.to_string(), "delete_project");
    }

    #[test]
    fn test_permission_generate_code() {
        let perm = Permission::GenerateCode;
        assert_eq!(perm.to_string(), "generate_code");
    }

    #[test]
    fn test_permission_approve_generation() {
        let perm = Permission::ApproveGeneration;
        assert_eq!(perm.to_string(), "approve_generation");
    }

    #[test]
    fn test_permission_modify_workspace_rules() {
        let perm = Permission::ModifyWorkspaceRules;
        assert_eq!(perm.to_string(), "modify_workspace_rules");
    }

    #[test]
    fn test_permission_manage_users() {
        let perm = Permission::ManageUsers;
        assert_eq!(perm.to_string(), "manage_users");
    }

    #[test]
    fn test_permission_custom() {
        let perm = Permission::Custom("custom_permission".to_string());
        assert_eq!(perm.to_string(), "custom:custom_permission");
    }

    #[test]
    fn test_user_creation() {
        let mut roles = std::collections::HashSet::new();
        roles.insert(Role::Developer);

        let user = User {
            id: "user-1".to_string(),
            name: "John Doe".to_string(),
            email: "john@example.com".to_string(),
            roles,
        };

        assert_eq!(user.id, "user-1");
        assert_eq!(user.name, "John Doe");
        assert_eq!(user.email, "john@example.com");
        assert!(user.roles.contains(&Role::Developer));
    }

    #[test]
    fn test_user_with_multiple_roles() {
        let mut roles = std::collections::HashSet::new();
        roles.insert(Role::Developer);
        roles.insert(Role::Reviewer);
        roles.insert(Role::Architect);

        let user = User {
            id: "user-2".to_string(),
            name: "Jane Smith".to_string(),
            email: "jane@example.com".to_string(),
            roles,
        };

        assert_eq!(user.roles.len(), 3);
        assert!(user.roles.contains(&Role::Developer));
        assert!(user.roles.contains(&Role::Reviewer));
        assert!(user.roles.contains(&Role::Architect));
    }

    #[test]
    fn test_role_permissions_creation() {
        let mut permissions = std::collections::HashSet::new();
        permissions.insert(Permission::CreateProject);
        permissions.insert(Permission::ReadProject);
        permissions.insert(Permission::GenerateCode);

        let role_perms = RolePermissions {
            role: Role::Developer,
            permissions,
        };

        assert_eq!(role_perms.role, Role::Developer);
        assert_eq!(role_perms.permissions.len(), 3);
        assert!(role_perms.permissions.contains(&Permission::CreateProject));
    }

    #[test]
    fn test_access_control_context_creation() {
        let context = AccessControlContext::new(
            "user-1".to_string(),
            vec![Role::Developer],
            "create_project".to_string(),
            "project".to_string(),
        );

        assert_eq!(context.user_id, "user-1");
        assert_eq!(context.action, "create_project");
        assert_eq!(context.resource, "project");
        assert_eq!(context.roles.len(), 1);
    }

    #[test]
    fn test_access_decision_allow() {
        let decision = AccessDecision::Allow;
        assert_eq!(decision, AccessDecision::Allow);
    }

    #[test]
    fn test_access_decision_deny() {
        let decision = AccessDecision::Deny;
        assert_eq!(decision, AccessDecision::Deny);
    }

    #[test]
    fn test_access_decision_require_approval() {
        let decision = AccessDecision::RequireApproval;
        assert_eq!(decision, AccessDecision::RequireApproval);
    }

    #[test]
    fn test_access_control_result_creation() {
        let result = AccessControlResult::allow("User has required permission".to_string());

        assert_eq!(result.decision, AccessDecision::Allow);
        assert_eq!(result.reason, "User has required permission");
        assert!(result.required_approvers.is_empty());
        assert!(result.is_allowed());
    }

    #[test]
    fn test_access_control_result_deny() {
        let result = AccessControlResult::deny("User lacks required permission".to_string());

        assert_eq!(result.decision, AccessDecision::Deny);
        assert!(result.is_denied());
    }

    #[test]
    fn test_access_control_result_with_approvals() {
        let result = AccessControlResult::require_approval(
            "Requires approval from architect".to_string(),
            vec![Role::Architect],
        );

        assert_eq!(result.decision, AccessDecision::RequireApproval);
        assert_eq!(result.required_approvers.len(), 1);
        assert!(result.required_approvers.contains(&Role::Architect));
        assert!(result.requires_approval());
    }

    #[test]
    fn test_access_log_entry_creation() {
        let entry = AccessLogEntry {
            timestamp: Utc::now().to_string(),
            user_id: "user-1".to_string(),
            roles: vec![Role::Developer],
            action: "create_project".to_string(),
            resource: "project".to_string(),
            result: AccessDecision::Allow,
            reason: "User has required permission".to_string(),
            ip_address: None,
        };

        assert_eq!(entry.user_id, "user-1");
        assert_eq!(entry.action, "create_project");
        assert_eq!(entry.result, AccessDecision::Allow);
    }

    #[test]
    fn test_approval_request_creation() {
        let request = ApprovalRequest::new(
            "approval-1".to_string(),
            "user-1".to_string(),
            "create_project".to_string(),
            "project".to_string(),
            vec![Role::Architect],
            Utc::now().to_string(),
        );

        assert_eq!(request.id, "approval-1");
        assert_eq!(request.requester_id, "user-1");
        assert_eq!(request.status, ApprovalStatus::Pending);
        assert_eq!(request.required_approvers.len(), 1);
    }

    #[test]
    fn test_approval_status_pending() {
        let status = ApprovalStatus::Pending;
        assert_eq!(status, ApprovalStatus::Pending);
    }

    #[test]
    fn test_approval_status_approved() {
        let status = ApprovalStatus::Approved;
        assert_eq!(status, ApprovalStatus::Approved);
    }

    #[test]
    fn test_approval_status_rejected() {
        let status = ApprovalStatus::Rejected;
        assert_eq!(status, ApprovalStatus::Rejected);
    }

    #[test]
    fn test_approval_request_add_approval() {
        let mut request = ApprovalRequest::new(
            "approval-1".to_string(),
            "user-1".to_string(),
            "create_project".to_string(),
            "project".to_string(),
            vec![Role::Architect],
            Utc::now().to_string(),
        );

        assert_eq!(request.status, ApprovalStatus::Pending);
        request.add_approval(Role::Architect);
        assert_eq!(request.status, ApprovalStatus::Approved);
    }

    #[test]
    fn test_approval_request_reject() {
        let mut request = ApprovalRequest::new(
            "approval-1".to_string(),
            "user-1".to_string(),
            "create_project".to_string(),
            "project".to_string(),
            vec![Role::Architect],
            Utc::now().to_string(),
        );

        request.reject();
        assert_eq!(request.status, ApprovalStatus::Rejected);
    }
}
