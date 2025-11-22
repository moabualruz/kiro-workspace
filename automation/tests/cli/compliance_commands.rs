#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_commands_enum() {
        // Verify that all compliance commands are defined
        let _cmd = ComplianceCommands::Report {
            projects: None,
            standards: None,
            start_date: None,
            end_date: None,
            format: "text".to_string(),
            output: None,
        };
    }
}

