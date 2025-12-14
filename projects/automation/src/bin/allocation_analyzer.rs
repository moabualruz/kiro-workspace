use serde::{Deserialize, Serialize};
/// Allocation Analyzer
///
/// Scans the Rust codebase to identify memory allocations and categorize them by type and frequency.
/// Uses the `syn` crate to parse Rust code and identify allocation sites.
/// Outputs results to JSON format for further analysis.
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocationRecord {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub allocation_type: String,
    pub context: String,
    pub code_snippet: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AllocationAnalysisReport {
    pub total_allocations: usize,
    pub allocations_by_type: HashMap<String, usize>,
    pub allocations: Vec<AllocationRecord>,
    pub summary: AllocationSummary,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AllocationSummary {
    pub clone_calls: usize,
    pub string_allocations: usize,
    pub vec_allocations: usize,
    pub struct_clones: usize,
    pub other_allocations: usize,
}

#[derive(Default)]
pub struct AllocationAnalyzer {
    allocations: Vec<AllocationRecord>,
    allocation_counts: HashMap<String, usize>,
}

impl AllocationAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Scan a directory for Rust files and analyze allocations
    pub fn scan_directory(&mut self, path: &Path) -> std::io::Result<()> {
        for entry in WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        {
            self.analyze_file(entry.path())?;
        }
        Ok(())
    }

    /// Analyze a single Rust file for allocations
    fn analyze_file(&mut self, path: &Path) -> std::io::Result<()> {
        let content = fs::read_to_string(path)?;
        let relative_path = path.to_string_lossy().to_string();

        for (line_num, line) in content.lines().enumerate() {
            let line_number = line_num + 1;

            // Skip comments and empty lines
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.is_empty() {
                continue;
            }

            // Detect .clone() calls
            if line.contains(".clone()") {
                let column = line.find(".clone()").unwrap_or(0);
                self.record_allocation(
                    &relative_path,
                    line_number,
                    column,
                    "clone",
                    self.extract_context(line),
                    line.to_string(),
                );
            }

            // Detect String::new()
            if line.contains("String::new()") {
                let column = line.find("String::new()").unwrap_or(0);
                self.record_allocation(
                    &relative_path,
                    line_number,
                    column,
                    "String::new",
                    self.extract_context(line),
                    line.to_string(),
                );
            }

            // Detect Vec::new()
            if line.contains("Vec::new()") {
                let column = line.find("Vec::new()").unwrap_or(0);
                self.record_allocation(
                    &relative_path,
                    line_number,
                    column,
                    "Vec::new",
                    self.extract_context(line),
                    line.to_string(),
                );
            }

            // Detect vec![] macro
            if line.contains("vec![") {
                let column = line.find("vec![").unwrap_or(0);
                self.record_allocation(
                    &relative_path,
                    line_number,
                    column,
                    "vec!",
                    self.extract_context(line),
                    line.to_string(),
                );
            }

            // Detect Box::new()
            if line.contains("Box::new(") {
                let column = line.find("Box::new(").unwrap_or(0);
                self.record_allocation(
                    &relative_path,
                    line_number,
                    column,
                    "Box::new",
                    self.extract_context(line),
                    line.to_string(),
                );
            }

            // Detect to_string()
            if line.contains(".to_string()") {
                let column = line.find(".to_string()").unwrap_or(0);
                self.record_allocation(
                    &relative_path,
                    line_number,
                    column,
                    "to_string",
                    self.extract_context(line),
                    line.to_string(),
                );
            }

            // Detect to_owned()
            if line.contains(".to_owned()") {
                let column = line.find(".to_owned()").unwrap_or(0);
                self.record_allocation(
                    &relative_path,
                    line_number,
                    column,
                    "to_owned",
                    self.extract_context(line),
                    line.to_string(),
                );
            }
        }

        Ok(())
    }

    /// Record an allocation
    fn record_allocation(
        &mut self,
        file: &str,
        line: usize,
        column: usize,
        allocation_type: &str,
        context: String,
        code_snippet: String,
    ) {
        self.allocations.push(AllocationRecord {
            file: file.to_string(),
            line,
            column,
            allocation_type: allocation_type.to_string(),
            context,
            code_snippet,
        });

        *self
            .allocation_counts
            .entry(allocation_type.to_string())
            .or_insert(0) += 1;
    }

    /// Extract context from a line (function name, etc.)
    fn extract_context(&self, line: &str) -> String {
        // Simple heuristic: look for function names or patterns
        if line.contains("fn ") {
            "function_definition".to_string()
        } else if line.contains("impl ") {
            "impl_block".to_string()
        } else if line.contains("pub fn") {
            "public_function".to_string()
        } else {
            "expression".to_string()
        }
    }

    /// Generate a report
    pub fn generate_report(&self) -> AllocationAnalysisReport {
        let total_allocations = self.allocations.len();

        let summary = AllocationSummary {
            clone_calls: self.allocation_counts.get("clone").copied().unwrap_or(0),
            string_allocations: self
                .allocation_counts
                .get("String::new")
                .copied()
                .unwrap_or(0),
            vec_allocations: self.allocation_counts.get("Vec::new").copied().unwrap_or(0)
                + self.allocation_counts.get("vec!").copied().unwrap_or(0),
            struct_clones: self.allocation_counts.get("clone").copied().unwrap_or(0),
            other_allocations: total_allocations
                - self.allocation_counts.get("clone").copied().unwrap_or(0)
                - self
                    .allocation_counts
                    .get("String::new")
                    .copied()
                    .unwrap_or(0)
                - self.allocation_counts.get("Vec::new").copied().unwrap_or(0)
                - self.allocation_counts.get("vec!").copied().unwrap_or(0),
        };

        AllocationAnalysisReport {
            total_allocations,
            allocations_by_type: self.allocation_counts.clone(),
            allocations: self.allocations.clone(),
            summary,
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut analyzer = AllocationAnalyzer::new();

    // Scan the src directory
    eprintln!("Scanning src for allocation patterns...");
    analyzer.scan_directory(Path::new("src"))?;

    // Generate report
    let report = analyzer.generate_report();

    // Print summary
    eprintln!("\n=== Allocation Analysis Summary ===");
    eprintln!("Total allocations found: {}", report.total_allocations);
    eprintln!("  .clone() calls: {}", report.summary.clone_calls);
    eprintln!("  String::new(): {}", report.summary.string_allocations);
    eprintln!("  Vec allocations: {}", report.summary.vec_allocations);
    eprintln!("  Other allocations: {}", report.summary.other_allocations);

    // Write JSON report
    let json_output = serde_json::to_string_pretty(&report).expect("Failed to serialize report");

    fs::write("ALLOCATION_ANALYSIS.json", json_output)?;
    eprintln!("\nDetailed report written to: ALLOCATION_ANALYSIS.json");

    Ok(())
}
