#[cfg(test)]
mod cli_integration_tests;

#[cfg(test)]
mod orchestrator_tests;

#[cfg(test)]
mod property_based_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_exports() {
        // Verify all public types are exported
        let _: InputType = InputType::Text;
        let _: StepStatus = StepStatus::Success;
        let _: WorkflowStatus = WorkflowStatus::Success;
    }
}

