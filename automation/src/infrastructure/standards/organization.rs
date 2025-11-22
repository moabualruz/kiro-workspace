use crate::infrastructure::standards::enforcement_types::{StandardViolation, ViolationSeverity};
use std::collections::{HashMap, BTreeMap};

/// Statistics about violations
#[derive(Clone, Debug)]
pub struct ViolationStatistics {
    pub total_violations: usize,
    pub critical_count: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub affected_files: usize,
    pub affected_standards: usize,
    pub violations_by_standard: HashMap<String, usize>,
    pub violations_by_severity: HashMap<ViolationSeverity, usize>,
    pub violations_by_file: HashMap<String, usize>,
}

impl ViolationStatistics {
    /// Calculate statistics from a list of violations
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let mut critical_count = 0;
        let mut error_count = 0;
        let mut warning_count = 0;
        let mut info_count = 0;
        let mut affected_files = std::collections::HashSet::new();
        let mut affected_standards = std::collections::HashSet::new();
        let mut violations_by_standard: HashMap<String, usize> = HashMap::new();
        let mut violations_by_severity: HashMap<ViolationSeverity, usize> = HashMap::new();
        let mut violations_by_file: HashMap<String, usize> = HashMap::new();

        for violation in violations {
            match violation.severity {
                ViolationSeverity::Critical => critical_count += 1,
                ViolationSeverity::Error => error_count += 1,
                ViolationSeverity::Warning => warning_count += 1,
                ViolationSeverity::Info => info_count += 1,
            }

            affected_files.insert(violation.location.file.clone());
            affected_standards.insert(violation.standard_id.clone());

            *violations_by_standard
                .entry(violation.standard_id.clone())
                .or_insert(0) += 1;

            *violations_by_severity
                .entry(violation.severity)
                .or_insert(0) += 1;

            *violations_by_file
                .entry(violation.location.file.clone())
                .or_insert(0) += 1;
        }

        Self {
            total_violations: violations.len(),
            critical_count,
            error_count,
            warning_count,
            info_count,
            affected_files: affected_files.len(),
            affected_standards: affected_standards.len(),
            violations_by_standard,
            violations_by_severity,
            violations_by_file,
        }
    }
}

/// Organized violations grouped by standard
#[derive(Clone, Debug)]
pub struct ViolationsByStandard {
    pub groups: Vec<(String, Vec<StandardViolation>)>,
}

impl ViolationsByStandard {
    /// Group violations by standard ID
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let mut groups: HashMap<String, Vec<StandardViolation>> = HashMap::new();

        for violation in violations {
            groups
                .entry(violation.standard_id.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());
        }

        let mut result: Vec<_> = groups.into_iter().collect();
        result.sort_by(|a, b| a.0.cmp(&b.0));

        Self { groups: result }
    }

    /// Get violations for a specific standard
    pub fn get_standard(&self, standard_id: &str) -> Option<&Vec<StandardViolation>> {
        self.groups
            .iter()
            .find(|(id, _)| id == standard_id)
            .map(|(_, violations)| violations)
    }

    /// Get count of violations for a specific standard
    pub fn count_for_standard(&self, standard_id: &str) -> usize {
        self.get_standard(standard_id)
            .map(|v| v.len())
            .unwrap_or(0)
    }
}

/// Organized violations grouped by severity
#[derive(Clone, Debug)]
pub struct ViolationsBySeverity {
    pub groups: BTreeMap<ViolationSeverity, Vec<StandardViolation>>,
}

impl ViolationsBySeverity {
    /// Group violations by severity
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let mut groups: BTreeMap<ViolationSeverity, Vec<StandardViolation>> = BTreeMap::new();

        for violation in violations {
            groups
                .entry(violation.severity)
                .or_insert_with(Vec::new)
                .push(violation.clone());
        }

        Self { groups }
    }

    /// Get violations for a specific severity
    pub fn get_severity(&self, severity: ViolationSeverity) -> Option<&Vec<StandardViolation>> {
        self.groups.get(&severity)
    }

    /// Get count of violations for a specific severity
    pub fn count_for_severity(&self, severity: ViolationSeverity) -> usize {
        self.get_severity(severity)
            .map(|v| v.len())
            .unwrap_or(0)
    }

    /// Get violations in severity order (critical first)
    pub fn in_severity_order(&self) -> Vec<(ViolationSeverity, &Vec<StandardViolation>)> {
        let severity_order = vec![
            ViolationSeverity::Critical,
            ViolationSeverity::Error,
            ViolationSeverity::Warning,
            ViolationSeverity::Info,
        ];

        severity_order
            .into_iter()
            .filter_map(|severity| {
                self.groups
                    .get(&severity)
                    .map(|violations| (severity, violations))
            })
            .collect()
    }
}

/// Organized violations grouped by file
#[derive(Clone, Debug)]
pub struct ViolationsByFile {
    pub groups: Vec<(String, Vec<StandardViolation>)>,
}

impl ViolationsByFile {
    /// Group violations by file path
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let mut groups: HashMap<String, Vec<StandardViolation>> = HashMap::new();

        for violation in violations {
            groups
                .entry(violation.location.file.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());
        }

        let mut result: Vec<_> = groups.into_iter().collect();
        result.sort_by(|a, b| a.0.cmp(&b.0));

        Self { groups: result }
    }

    /// Get violations for a specific file
    pub fn get_file(&self, file_path: &str) -> Option<&Vec<StandardViolation>> {
        self.groups
            .iter()
            .find(|(path, _)| path == file_path)
            .map(|(_, violations)| violations)
    }

    /// Get count of violations for a specific file
    pub fn count_for_file(&self, file_path: &str) -> usize {
        self.get_file(file_path)
            .map(|v| v.len())
            .unwrap_or(0)
    }
}

/// Trait for organizing violations
pub trait ViolationOrganizer: Send + Sync {
    /// Calculate statistics from violations
    fn calculate_statistics(&self, violations: &[StandardViolation]) -> ViolationStatistics;

    /// Group violations by standard
    fn group_by_standard(&self, violations: &[StandardViolation]) -> ViolationsByStandard;

    /// Group violations by severity
    fn group_by_severity(&self, violations: &[StandardViolation]) -> ViolationsBySeverity;

    /// Group violations by file
    fn group_by_file(&self, violations: &[StandardViolation]) -> ViolationsByFile;

    /// Sort violations by severity (critical first)
    fn sort_by_severity(&self, violations: &mut Vec<StandardViolation>);

    /// Sort violations by file path
    fn sort_by_file(&self, violations: &mut Vec<StandardViolation>);

    /// Sort violations by line number within each file
    fn sort_by_location(&self, violations: &mut Vec<StandardViolation>);
}

/// Default implementation of ViolationOrganizer
pub struct DefaultViolationOrganizer;

impl DefaultViolationOrganizer {
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultViolationOrganizer {
    fn default() -> Self {
        Self::new()
    }
}

impl ViolationOrganizer for DefaultViolationOrganizer {
    fn calculate_statistics(&self, violations: &[StandardViolation]) -> ViolationStatistics {
        ViolationStatistics::from_violations(violations)
    }

    fn group_by_standard(&self, violations: &[StandardViolation]) -> ViolationsByStandard {
        ViolationsByStandard::from_violations(violations)
    }

    fn group_by_severity(&self, violations: &[StandardViolation]) -> ViolationsBySeverity {
        ViolationsBySeverity::from_violations(violations)
    }

    fn group_by_file(&self, violations: &[StandardViolation]) -> ViolationsByFile {
        ViolationsByFile::from_violations(violations)
    }

    fn sort_by_severity(&self, violations: &mut Vec<StandardViolation>) {
        violations.sort_by(|a, b| {
            // Sort by severity (critical first), then by standard ID
            match b.severity.cmp(&a.severity) {
                std::cmp::Ordering::Equal => a.standard_id.cmp(&b.standard_id),
                other => other,
            }
        });
    }

    fn sort_by_file(&self, violations: &mut Vec<StandardViolation>) {
        violations.sort_by(|a, b| {
            // Sort by file path, then by line number
            match a.location.file.cmp(&b.location.file) {
                std::cmp::Ordering::Equal => a.location.line.cmp(&b.location.line),
                other => other,
            }
        });
    }

    fn sort_by_location(&self, violations: &mut Vec<StandardViolation>) {
        violations.sort_by(|a, b| {
            // Sort by file, then line, then column
            match a.location.file.cmp(&b.location.file) {
                std::cmp::Ordering::Equal => match a.location.line.cmp(&b.location.line) {
                    std::cmp::Ordering::Equal => a.location.column.cmp(&b.location.column),
                    other => other,
                },
                other => other,
            }
        });
    }
}

