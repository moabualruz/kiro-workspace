use std::collections::HashMap;

/// Represents a single research finding
#[derive(Debug, Clone)]
pub struct ResearchFinding {
    pub topic: String,
    pub finding: String,
    pub sources: Vec<String>,
    pub rationale: String,
    pub alignment_with_standards: String,
    pub gaps_identified: Vec<String>,
    pub recommendations: Vec<String>,
}

/// Represents the complete research findings documentation
#[derive(Debug, Clone)]
pub struct ResearchFindingsDocumentation {
    pub findings: Vec<ResearchFinding>,
    pub total_findings: usize,
    pub topics_researched: usize,
    pub total_sources_cited: usize,
    pub reference_guide: ReferenceGuide,
}

/// Reference guide for research findings
#[derive(Debug, Clone)]
pub struct ReferenceGuide {
    pub sources_by_topic: HashMap<String, Vec<String>>,
    pub topics_by_source: HashMap<String, Vec<String>>,
    pub gaps_summary: HashMap<String, usize>,
    pub recommendations_summary: HashMap<String, usize>,
}

/// Result of research findings documentation creation
#[derive(Debug, Clone)]
pub struct ResearchFindingsDocumentationResult {
    pub success: bool,
    pub documentation: Option<ResearchFindingsDocumentation>,
    pub total_findings_documented: usize,
    pub total_sources_cited: usize,
    pub errors: Vec<String>,
}

/// Documenter for research findings
pub struct ResearchFindingsDocumenter;

impl ResearchFindingsDocumenter {
    /// Creates documentation for all research findings
    pub fn create_documentation(
        findings: Vec<ResearchFinding>,
    ) -> ResearchFindingsDocumentationResult {
        if findings.is_empty() {
            return ResearchFindingsDocumentationResult {
                success: false,
                documentation: None,
                total_findings_documented: 0,
                total_sources_cited: 0,
                errors: vec!["No findings provided".to_string()],
            };
        }

        // Count unique topics
        let mut topics_set = std::collections::HashSet::new();
        let mut all_sources = std::collections::HashSet::new();

        for finding in &findings {
            topics_set.insert(finding.topic.clone());
            for source in &finding.sources {
                all_sources.insert(source.clone());
            }
        }

        // Build reference guide
        let mut sources_by_topic: HashMap<String, Vec<String>> = HashMap::new();
        let mut topics_by_source: HashMap<String, Vec<String>> = HashMap::new();
        let mut gaps_summary: HashMap<String, usize> = HashMap::new();
        let mut recommendations_summary: HashMap<String, usize> = HashMap::new();

        for finding in &findings {
            // Index sources by topic
            sources_by_topic
                .entry(finding.topic.clone())
                .or_insert_with(Vec::new)
                .extend(finding.sources.clone());

            // Index topics by source
            for source in &finding.sources {
                topics_by_source
                    .entry(source.clone())
                    .or_insert_with(Vec::new)
                    .push(finding.topic.clone());
            }

            // Count gaps
            for gap in &finding.gaps_identified {
                *gaps_summary.entry(gap.clone()).or_insert(0) += 1;
            }

            // Count recommendations
            for rec in &finding.recommendations {
                *recommendations_summary.entry(rec.clone()).or_insert(0) += 1;
            }
        }

        let reference_guide = ReferenceGuide {
            sources_by_topic,
            topics_by_source,
            gaps_summary,
            recommendations_summary,
        };

        let total_findings = findings.len();
        let total_sources = all_sources.len();
        let documentation = ResearchFindingsDocumentation {
            total_findings,
            topics_researched: topics_set.len(),
            total_sources_cited: total_sources,
            findings,
            reference_guide,
        };

        ResearchFindingsDocumentationResult {
            success: true,
            documentation: Some(documentation),
            total_findings_documented: total_findings,
            total_sources_cited: total_sources,
            errors: vec![],
        }
    }

    /// Generates markdown documentation for research findings
    pub fn generate_markdown(documentation: &ResearchFindingsDocumentation) -> String {
        let mut markdown = String::new();

        markdown.push_str("# Research Findings Documentation\n\n");
        markdown.push_str(&format!(
            "**Total Findings**: {}\n",
            documentation.total_findings
        ));
        markdown.push_str(&format!(
            "**Topics Researched**: {}\n",
            documentation.topics_researched
        ));
        markdown.push_str(&format!(
            "**Sources Cited**: {}\n\n",
            documentation.total_sources_cited
        ));

        // Findings by topic
        markdown.push_str("## Findings by Topic\n\n");
        let mut topics: Vec<_> = documentation
            .findings
            .iter()
            .map(|f| f.topic.clone())
            .collect();
        topics.sort();
        topics.dedup();

        for topic in topics {
            markdown.push_str(&format!("### {}\n\n", topic));

            let topic_findings: Vec<_> = documentation
                .findings
                .iter()
                .filter(|f| f.topic == topic)
                .collect();

            for finding in topic_findings {
                markdown.push_str(&format!("**Finding**: {}\n\n", finding.finding));
                markdown.push_str(&format!("**Rationale**: {}\n\n", finding.rationale));
                markdown.push_str(&format!(
                    "**Alignment with Standards**: {}\n\n",
                    finding.alignment_with_standards
                ));

                if !finding.sources.is_empty() {
                    markdown.push_str("**Sources**:\n");
                    for source in &finding.sources {
                        markdown.push_str(&format!("- {}\n", source));
                    }
                    markdown.push_str("\n");
                }

                if !finding.gaps_identified.is_empty() {
                    markdown.push_str("**Gaps Identified**:\n");
                    for gap in &finding.gaps_identified {
                        markdown.push_str(&format!("- {}\n", gap));
                    }
                    markdown.push_str("\n");
                }

                if !finding.recommendations.is_empty() {
                    markdown.push_str("**Recommendations**:\n");
                    for rec in &finding.recommendations {
                        markdown.push_str(&format!("- {}\n", rec));
                    }
                    markdown.push_str("\n");
                }
            }
        }

        // Reference guide
        markdown.push_str("## Reference Guide\n\n");
        markdown.push_str("### Sources by Topic\n\n");
        let mut sorted_topics: Vec<_> = documentation.reference_guide.sources_by_topic.keys().collect();
        sorted_topics.sort();
        for topic in sorted_topics {
            let sources = &documentation.reference_guide.sources_by_topic[topic];
            markdown.push_str(&format!("**{}**: {} sources\n", topic, sources.len()));
        }

        markdown.push_str("\n### Gaps Summary\n\n");
        let mut sorted_gaps: Vec<_> = documentation.reference_guide.gaps_summary.iter().collect();
        sorted_gaps.sort_by_key(|&(_, count)| std::cmp::Reverse(*count));
        for (gap, count) in sorted_gaps {
            markdown.push_str(&format!("- {}: {} occurrences\n", gap, count));
        }

        markdown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_documentation_with_findings() {
        let findings = vec![
            ResearchFinding {
                topic: "Rust Traits".to_string(),
                finding: "Trait-based polymorphism is the idiomatic way".to_string(),
                sources: vec!["https://doc.rust-lang.org/book/".to_string()],
                rationale: "Rust's type system supports traits natively".to_string(),
                alignment_with_standards: "Aligns with workspace standards".to_string(),
                gaps_identified: vec!["Advanced trait patterns".to_string()],
                recommendations: vec!["Document advanced patterns".to_string()],
            },
        ];

        let result = ResearchFindingsDocumenter::create_documentation(findings);

        assert!(result.success);
        assert_eq!(result.total_findings_documented, 1);
        assert_eq!(result.total_sources_cited, 1);
        assert!(result.documentation.is_some());
    }

    #[test]
    fn test_create_documentation_empty_findings() {
        let result = ResearchFindingsDocumenter::create_documentation(vec![]);

        assert!(!result.success);
        assert_eq!(result.total_findings_documented, 0);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_reference_guide_sources_by_topic() {
        let findings = vec![
            ResearchFinding {
                topic: "Topic A".to_string(),
                finding: "Finding A".to_string(),
                sources: vec!["Source 1".to_string(), "Source 2".to_string()],
                rationale: "Rationale".to_string(),
                alignment_with_standards: "Aligned".to_string(),
                gaps_identified: vec![],
                recommendations: vec![],
            },
        ];

        let result = ResearchFindingsDocumenter::create_documentation(findings);
        let doc = result.documentation.unwrap();

        let sources = doc.reference_guide.sources_by_topic.get("Topic A").unwrap();
        assert_eq!(sources.len(), 2);
    }

    #[test]
    fn test_markdown_generation() {
        let findings = vec![
            ResearchFinding {
                topic: "Rust Traits".to_string(),
                finding: "Traits are idiomatic".to_string(),
                sources: vec!["source1.md".to_string()],
                rationale: "Type system support".to_string(),
                alignment_with_standards: "Aligned".to_string(),
                gaps_identified: vec!["Advanced patterns".to_string()],
                recommendations: vec!["Document more".to_string()],
            },
        ];

        let result = ResearchFindingsDocumenter::create_documentation(findings);
        let doc = result.documentation.unwrap();
        let markdown = ResearchFindingsDocumenter::generate_markdown(&doc);

        assert!(markdown.contains("# Research Findings Documentation"));
        assert!(markdown.contains("Rust Traits"));
        assert!(markdown.contains("Traits are idiomatic"));
    }
}
