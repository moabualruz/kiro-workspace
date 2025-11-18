/// Template Activation System
/// 
/// Manages template activation workflow including approval and audit trail

use super::template_testing::{
    TemplateTestReport, ActivationApproval, ApprovalDecision, TemplateActivation,
};
use std::path::{Path, PathBuf};
use std::fs;
use chrono::Utc;
use serde::{Serialize, Deserialize};

/// Template activation manager
pub struct TemplateActivationManager;

impl TemplateActivationManager {
    /// Request template activation
    pub fn request_activation(
        template_name: &str,
        template_version: &str,
        test_report: TemplateTestReport,
    ) -> Result<ActivationApproval, String> {
        // Check if template is ready for activation
        if !test_report.activation_ready {
            return Err(format!(
                "Template not ready for activation: {}",
                test_report.readiness_reasons.join(", ")
            ));
        }
        
        // Create approval request
        let approval = ActivationApproval::new(
            template_name.to_string(),
            "system".to_string(),
        );
        
        Ok(approval)
    }
    
    /// Approve template activation
    pub fn approve_activation(
        mut approval: ActivationApproval,
        approved_by: &str,
        comments: &str,
    ) -> Result<ActivationApproval, String> {
        approval.approved_by = approved_by.to_string();
        approval.decision = ApprovalDecision::Approved;
        approval.comments = comments.to_string();
        approval.approved_at = std::time::SystemTime::now();
        
        Ok(approval)
    }
    
    /// Reject template activation
    pub fn reject_activation(
        mut approval: ActivationApproval,
        rejected_by: &str,
        reason: &str,
    ) -> Result<ActivationApproval, String> {
        approval.approved_by = rejected_by.to_string();
        approval.decision = ApprovalDecision::Rejected;
        approval.comments = reason.to_string();
        approval.approved_at = std::time::SystemTime::now();
        
        Ok(approval)
    }
    
    /// Execute template activation
    pub fn execute_activation(
        template_path: &Path,
        template_name: &str,
        template_version: &str,
        test_report: TemplateTestReport,
        approval: ActivationApproval,
        activated_by: &str,
    ) -> Result<TemplateActivation, String> {
        // Verify approval
        if approval.decision != ApprovalDecision::Approved {
            return Err("Template activation not approved".to_string());
        }
        
        // Verify template exists
        if !template_path.exists() {
            return Err(format!("Template not found: {:?}", template_path));
        }
        
        // Create activation record
        let activation = TemplateActivation {
            template_name: template_name.to_string(),
            template_version: template_version.to_string(),
            activated_at: std::time::SystemTime::now(),
            activated_by: activated_by.to_string(),
            test_report,
            approval,
        };
        
        Ok(activation)
    }
    
    /// Save activation record to audit trail
    pub fn save_activation_record(
        activation: &TemplateActivation,
        audit_path: &Path,
    ) -> Result<(), String> {
        // Create audit directory if needed
        fs::create_dir_all(audit_path)
            .map_err(|e| format!("Failed to create audit directory: {}", e))?;
        
        // Serialize activation record
        let json = serde_json::to_string_pretty(activation)
            .map_err(|e| format!("Failed to serialize activation record: {}", e))?;
        
        // Write to audit trail
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S").to_string();
        let filename = format!(
            "activation_{}_{}.json",
            activation.template_name.replace("/", "_"),
            timestamp
        );
        let file_path = audit_path.join(filename);
        
        fs::write(&file_path, json)
            .map_err(|e| format!("Failed to write activation record: {}", e))?;
        
        Ok(())
    }
    
    /// Load activation history for template
    pub fn load_activation_history(
        template_name: &str,
        audit_path: &Path,
    ) -> Result<Vec<TemplateActivation>, String> {
        let mut activations = Vec::new();
        
        if !audit_path.exists() {
            return Ok(activations);
        }
        
        // Read all activation records
        let entries = fs::read_dir(audit_path)
            .map_err(|e| format!("Failed to read audit directory: {}", e))?;
        
        for entry in entries {
            let entry = entry
                .map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();
            
            if path.is_file() && path.extension().map_or(false, |ext| ext == "json") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(activation) = serde_json::from_str::<TemplateActivation>(&content) {
                        if activation.template_name == template_name {
                            activations.push(activation);
                        }
                    }
                }
            }
        }
        
        // Sort by activation time (newest first)
        activations.sort_by(|a, b| b.activated_at.cmp(&a.activated_at));
        
        Ok(activations)
    }
    
    /// Get latest activation for template
    pub fn get_latest_activation(
        template_name: &str,
        audit_path: &Path,
    ) -> Result<Option<TemplateActivation>, String> {
        let history = Self::load_activation_history(template_name, audit_path)?;
        Ok(history.first().cloned())
    }
    
    /// Check if template is currently activated
    pub fn is_template_activated(
        template_name: &str,
        audit_path: &Path,
    ) -> Result<bool, String> {
        match Self::get_latest_activation(template_name, audit_path)? {
            Some(activation) => Ok(activation.approval.decision == ApprovalDecision::Approved),
            None => Ok(false),
        }
    }
}

/// Activation audit trail
pub struct ActivationAuditTrail;

impl ActivationAuditTrail {
    /// Log activation event
    pub fn log_event(
        event_type: &str,
        template_name: &str,
        details: &str,
        audit_path: &Path,
    ) -> Result<(), String> {
        // Create audit directory if needed
        fs::create_dir_all(audit_path)
            .map_err(|e| format!("Failed to create audit directory: {}", e))?;
        
        // Create audit entry
        let entry = serde_json::json!({
            "timestamp": Utc::now().to_rfc3339(),
            "event_type": event_type,
            "template_name": template_name,
            "details": details,
        });
        
        // Append to audit log
        let log_path = audit_path.join("activation_audit.log");
        let log_entry = format!("{}\n", entry.to_string());
        
        if log_path.exists() {
            let mut content = fs::read_to_string(&log_path)
                .map_err(|e| format!("Failed to read audit log: {}", e))?;
            content.push_str(&log_entry);
            fs::write(&log_path, content)
                .map_err(|e| format!("Failed to write audit log: {}", e))?;
        } else {
            fs::write(&log_path, log_entry)
                .map_err(|e| format!("Failed to create audit log: {}", e))?;
        }
        
        Ok(())
    }
    
    /// Get audit trail for template
    pub fn get_audit_trail(
        template_name: &str,
        audit_path: &Path,
    ) -> Result<Vec<String>, String> {
        let log_path = audit_path.join("activation_audit.log");
        
        if !log_path.exists() {
            return Ok(Vec::new());
        }
        
        let content = fs::read_to_string(&log_path)
            .map_err(|e| format!("Failed to read audit log: {}", e))?;
        
        let entries: Vec<String> = content
            .lines()
            .filter(|line| line.contains(template_name))
            .map(|line| line.to_string())
            .collect();
        
        Ok(entries)
    }
    
    /// Get all audit entries
    pub fn get_all_entries(audit_path: &Path) -> Result<Vec<String>, String> {
        let log_path = audit_path.join("activation_audit.log");
        
        if !log_path.exists() {
            return Ok(Vec::new());
        }
        
        let content = fs::read_to_string(&log_path)
            .map_err(|e| format!("Failed to read audit log: {}", e))?;
        
        let entries: Vec<String> = content
            .lines()
            .map(|line| line.to_string())
            .collect();
        
        Ok(entries)
    }
    
    /// Export audit trail to file
    pub fn export_audit_trail(
        audit_path: &Path,
        export_path: &Path,
    ) -> Result<(), String> {
        let entries = Self::get_all_entries(audit_path)?;
        
        let content = entries.join("\n");
        fs::write(export_path, content)
            .map_err(|e| format!("Failed to export audit trail: {}", e))?;
        
        Ok(())
    }
}

/// Template activation workflow orchestrator
pub struct TemplateActivationWorkflow;

impl TemplateActivationWorkflow {
    /// Execute complete activation workflow
    pub fn execute_workflow(
        template_path: &Path,
        template_name: &str,
        template_version: &str,
        test_report: TemplateTestReport,
        audit_path: &Path,
    ) -> Result<TemplateActivation, String> {
        // Step 1: Request activation
        let approval = TemplateActivationManager::request_activation(
            template_name,
            template_version,
            test_report.clone(),
        )?;
        
        // Step 2: Log activation request
        ActivationAuditTrail::log_event(
            "activation_requested",
            template_name,
            &format!("Coverage: {:.1}%", test_report.coverage.overall_coverage),
            audit_path,
        )?;
        
        // Step 3: Approve activation (in real system, this would be manual)
        let approved = TemplateActivationManager::approve_activation(
            approval,
            "system",
            "Automatic approval - meets all criteria",
        )?;
        
        // Step 4: Log approval
        ActivationAuditTrail::log_event(
            "activation_approved",
            template_name,
            "Template approved for activation",
            audit_path,
        )?;
        
        // Step 5: Execute activation
        let activation = TemplateActivationManager::execute_activation(
            template_path,
            template_name,
            template_version,
            test_report,
            approved,
            "system",
        )?;
        
        // Step 6: Save activation record
        TemplateActivationManager::save_activation_record(&activation, audit_path)?;
        
        // Step 7: Log activation completion
        ActivationAuditTrail::log_event(
            "activation_completed",
            template_name,
            "Template successfully activated",
            audit_path,
        )?;
        
        Ok(activation)
    }
    
    /// Rollback template activation
    pub fn rollback_activation(
        template_name: &str,
        audit_path: &Path,
    ) -> Result<(), String> {
        // Log rollback event
        ActivationAuditTrail::log_event(
            "activation_rollback",
            template_name,
            "Template activation rolled back",
            audit_path,
        )?;
        
        Ok(())
    }
}

/// Template activation status tracker
pub struct ActivationStatusTracker;

impl ActivationStatusTracker {
    /// Get activation status for template
    pub fn get_status(
        template_name: &str,
        audit_path: &Path,
    ) -> Result<ActivationStatus, String> {
        match TemplateActivationManager::get_latest_activation(template_name, audit_path)? {
            Some(activation) => {
                Ok(ActivationStatus {
                    template_name: template_name.to_string(),
                    is_activated: activation.approval.decision == ApprovalDecision::Approved,
                    activated_at: activation.activated_at,
                    activated_by: activation.activated_by,
                    coverage: activation.test_report.coverage.overall_coverage,
                    test_passed: activation.test_report.test_results.iter().all(|r| r.passed),
                })
            }
            None => {
                Ok(ActivationStatus {
                    template_name: template_name.to_string(),
                    is_activated: false,
                    activated_at: std::time::UNIX_EPOCH,
                    activated_by: String::new(),
                    coverage: 0.0,
                    test_passed: false,
                })
            }
        }
    }
    
    /// Get activation history
    pub fn get_history(
        template_name: &str,
        audit_path: &Path,
    ) -> Result<Vec<ActivationStatus>, String> {
        let activations = TemplateActivationManager::load_activation_history(template_name, audit_path)?;
        
        let statuses = activations.into_iter().map(|activation| {
            ActivationStatus {
                template_name: activation.template_name,
                is_activated: activation.approval.decision == ApprovalDecision::Approved,
                activated_at: activation.activated_at,
                activated_by: activation.activated_by,
                coverage: activation.test_report.coverage.overall_coverage,
                test_passed: activation.test_report.test_results.iter().all(|r| r.passed),
            }
        }).collect();
        
        Ok(statuses)
    }
}

/// Activation status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationStatus {
    /// Template name
    pub template_name: String,
    /// Whether template is currently activated
    pub is_activated: bool,
    /// When template was activated
    pub activated_at: std::time::SystemTime,
    /// Who activated the template
    pub activated_by: String,
    /// Test coverage percentage
    pub coverage: f64,
    /// Whether all tests passed
    pub test_passed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_activation_approval() {
        let mut approval = ActivationApproval::new(
            "test-template".to_string(),
            "system".to_string(),
        );
        
        assert_eq!(approval.decision, ApprovalDecision::Pending);
        
        approval = TemplateActivationManager::approve_activation(
            approval,
            "architect",
            "Looks good",
        ).unwrap();
        
        assert_eq!(approval.decision, ApprovalDecision::Approved);
        assert_eq!(approval.approved_by, "architect");
    }
    
    #[test]
    fn test_activation_rejection() {
        let approval = ActivationApproval::new(
            "test-template".to_string(),
            "system".to_string(),
        );
        
        let rejected = TemplateActivationManager::reject_activation(
            approval,
            "architect",
            "Coverage too low",
        ).unwrap();
        
        assert_eq!(rejected.decision, ApprovalDecision::Rejected);
    }
    
    #[test]
    fn test_audit_trail_logging() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();
        
        let result = ActivationAuditTrail::log_event(
            "activation_requested",
            "test-template",
            "Template activation requested",
            audit_path,
        );
        
        assert!(result.is_ok());
        assert!(audit_path.join("activation_audit.log").exists());
    }
    
    #[test]
    fn test_audit_trail_retrieval() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();
        
        // Log multiple events
        ActivationAuditTrail::log_event(
            "activation_requested",
            "test-template",
            "Request 1",
            audit_path,
        ).unwrap();
        
        ActivationAuditTrail::log_event(
            "activation_approved",
            "test-template",
            "Approved",
            audit_path,
        ).unwrap();
        
        // Retrieve audit trail
        let trail = ActivationAuditTrail::get_audit_trail("test-template", audit_path).unwrap();
        assert_eq!(trail.len(), 2);
    }
    
    #[test]
    fn test_activation_status_tracker() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();
        
        // Initially not activated
        let status = ActivationStatusTracker::get_status("test-template", audit_path).unwrap();
        assert!(!status.is_activated);
    }
    
    #[test]
    fn test_audit_trail_export() {
        let temp_dir = TempDir::new().unwrap();
        let audit_path = temp_dir.path();
        let export_path = temp_dir.path().join("export.log");
        
        // Log events
        ActivationAuditTrail::log_event(
            "activation_requested",
            "test-template",
            "Request",
            audit_path,
        ).unwrap();
        
        // Export
        let result = ActivationAuditTrail::export_audit_trail(audit_path, &export_path);
        assert!(result.is_ok());
        assert!(export_path.exists());
    }
}
