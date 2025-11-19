# M6-2: Interactive Workflows — Design Document

## Overview

The Interactive Workflows feature provides developers with an interactive command-line interface that guides them through complex automation workflows. Rather than requiring all parameters upfront, the system prompts for inputs, validates them in real-time, provides progress feedback during execution, and delivers a comprehensive summary upon completion.

This design enables a superior user experience compared to traditional batch-mode CLI tools, reducing errors and improving developer productivity.

## Architecture

### Component Structure

```
Interactive Workflows System
├── Input Prompt Engine
│   ├── Prompt Renderer
│   ├── Input Reader
│   └── Format Displayer
├── Input Validation Engine
│   ├── Constraint Validator
│   ├── Type Checker
│   ├── Format Validator
│   └── Error Message Generator
├── Progress Feedback Engine
│   ├── Step Tracker
│   ├── Progress Renderer
│   └── Status Updater
└── Workflow Summary Engine
    ├── Summary Collector
    ├── Summary Formatter
    └── Recommendation Generator
```

### Interaction Flow

```
1. Developer runs interactive command
   ↓
2. System loads workflow definition
   ↓
3. For each required input:
   a. Display prompt with description and format
   b. Read user input
   c. Validate against constraints
   d. If invalid: display error, re-prompt
   e. If valid: store and continue
   ↓
4. Begin workflow execution
   ↓
5. For each workflow step:
   a. Display current step
   b. Execute step
   c. Display status (success/failure)
   d. Update progress indicator
   ↓
6. Workflow completes
   ↓
7. Display comprehensive summary
   ↓
8. Provide next steps/recommendations
```

## Components and Interfaces

### 1. Input Prompt Engine

**Purpose**: Display prompts and collect user input

**Interface**:

```rust
pub trait InputPromptEngine {
    fn prompt_for_input(
        &self,
        field_name: &str,
        description: &str,
        format: &str,
        is_optional: bool,
        default_value: Option<&str>,
    ) -> Result<String, PromptError>;
    
    fn display_prompt(&self, prompt: &InputPrompt) -> Result<(), DisplayError>;
    fn read_input(&self) -> Result<String, InputError>;
}

pub struct InputPrompt {
    pub field_name: String,
    pub description: String,
    pub format: String,
    pub is_optional: bool,
    pub default_value: Option<String>,
}
```

**Responsibilities**:

- Display clear, formatted prompts
- Show field names and expected formats
- Indicate optional fields and defaults
- Handle user input reading
- Support different input types (text, choice, multiline)

### 2. Input Validation Engine

**Purpose**: Validate user input against constraints

**Interface**:

```rust
pub trait InputValidationEngine {
    fn validate_input(
        &self,
        input: &str,
        validation_rules: &ValidationRules,
    ) -> Result<String, ValidationError>;
    
    fn check_type(&self, input: &str, expected_type: &InputType) -> Result<(), TypeError>;
    fn check_constraints(&self, input: &str, constraints: &Constraints) -> Result<(), ConstraintError>;
    fn format_error_message(&self, error: &ValidationError) -> String;
}

pub struct ValidationRules {
    pub input_type: InputType,
    pub constraints: Constraints,
    pub format_pattern: Option<String>,
}

pub enum InputType {
    Text,
    Number,
    Path,
    Choice(Vec<String>),
    Email,
    Url,
}

pub struct Constraints {
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub pattern: Option<String>,
    pub allowed_values: Option<Vec<String>>,
}
```

**Responsibilities**:

- Validate input type (text, number, path, etc.)
- Check length constraints
- Verify format patterns
- Validate against allowed values
- Generate clear error messages
- Support re-prompting on validation failure

### 3. Progress Feedback Engine

**Purpose**: Provide real-time feedback during workflow execution

**Interface**:

```rust
pub trait ProgressFeedbackEngine {
    fn start_workflow(&self, workflow_name: &str, total_steps: usize) -> Result<(), Error>;
    fn start_step(&self, step_name: &str, step_number: usize) -> Result<(), Error>;
    fn update_step_status(&self, status: StepStatus) -> Result<(), Error>;
    fn complete_step(&self, step_number: usize) -> Result<(), Error>;
    fn complete_workflow(&self) -> Result<(), Error>;
}

pub enum StepStatus {
    Running,
    Success,
    Failure(String),
    Warning(String),
}

pub struct ProgressState {
    pub workflow_name: String,
    pub total_steps: usize,
    pub completed_steps: usize,
    pub current_step: Option<String>,
    pub current_step_number: usize,
}
```

**Responsibilities**:

- Display current step being executed
- Show progress indication (e.g., "Step 2 of 5")
- Display step status (success/failure)
- Provide periodic updates for long-running operations
- Maintain progress state

### 4. Workflow Summary Engine

**Purpose**: Collect and display workflow execution summary

**Interface**:

```rust
pub trait WorkflowSummaryEngine {
    fn record_step_result(&self, step: &str, result: StepResult) -> Result<(), Error>;
    fn generate_summary(&self) -> Result<WorkflowSummary, Error>;
    fn format_summary(&self, summary: &WorkflowSummary) -> String;
    fn generate_recommendations(&self, summary: &WorkflowSummary) -> Vec<String>;
}

pub struct WorkflowSummary {
    pub workflow_name: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub total_steps: usize,
    pub successful_steps: usize,
    pub failed_steps: usize,
    pub step_results: Vec<StepResult>,
    pub overall_status: SummaryStatus,
}

pub struct StepResult {
    pub step_name: String,
    pub status: StepStatus,
    pub duration: Duration,
    pub details: Option<String>,
}

pub enum SummaryStatus {
    Success,
    PartialSuccess,
    Failure,
}
```

**Responsibilities**:

- Collect results from each workflow step
- Calculate success/failure counts
- Format summary for display
- Generate next steps and recommendations
- Handle both successful and failed workflows

## Data Models

### Input Prompt Model

```rust
pub struct InputPromptDefinition {
    pub id: String,
    pub field_name: String,
    pub description: String,
    pub format: String,
    pub is_optional: bool,
    pub default_value: Option<String>,
    pub validation_rules: ValidationRules,
    pub help_text: Option<String>,
}
```

### Workflow Definition Model

```rust
pub struct InteractiveWorkflowDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub input_prompts: Vec<InputPromptDefinition>,
    pub steps: Vec<WorkflowStep>,
    pub error_handling: ErrorHandlingStrategy,
}

pub struct WorkflowStep {
    pub id: String,
    pub name: String,
    pub description: String,
    pub action: WorkflowAction,
    pub timeout: Option<Duration>,
    pub retry_policy: Option<RetryPolicy>,
}

pub enum WorkflowAction {
    Execute(String),
    Conditional(Box<ConditionalAction>),
    Parallel(Vec<WorkflowAction>),
}

pub struct RetryPolicy {
    pub max_attempts: usize,
    pub backoff_strategy: BackoffStrategy,
}

pub enum BackoffStrategy {
    Immediate,
    Linear(Duration),
    Exponential(Duration),
}
```

### Validation Rules Model

```rust
pub struct ValidationRulesDefinition {
    pub input_type: InputType,
    pub constraints: Constraints,
    pub format_pattern: Option<String>,
    pub custom_validators: Vec<String>,
}
```

## Error Handling

### Input Validation Errors

**Error Types**:

- `InvalidType`: Input doesn't match expected type
- `ConstraintViolation`: Input violates length, pattern, or value constraints
- `FormatMismatch`: Input doesn't match required format
- `RequiredFieldMissing`: Required field was not provided

**Error Response**:

```rust
pub struct ValidationError {
    pub error_type: ValidationErrorType,
    pub field_name: String,
    pub user_message: String,
    pub suggestion: Option<String>,
}
```

**User Experience**:

- Display clear, actionable error message
- Suggest correct format or valid values
- Re-prompt for corrected input
- Allow up to 3 attempts before aborting

### Workflow Execution Errors

**Error Types**:

- `StepFailed`: Individual step execution failed
- `StepTimeout`: Step exceeded timeout duration
- `DependencyFailed`: Required dependency step failed
- `WorkflowAborted`: User cancelled workflow

**Error Response**:

- Display which step failed and why
- Show partial summary of completed steps
- Offer options to retry, skip, or abort
- Provide troubleshooting suggestions

## Testing Strategy

### Unit Testing

**Test Coverage**:

- Input prompt rendering with various field types
- Input validation against all constraint types
- Progress state tracking and updates
- Summary generation and formatting
- Error message generation

**Example Tests**:

```rust
#[test]
fn test_validate_text_input_with_length_constraint() {
    let validator = InputValidationEngine::new();
    let rules = ValidationRules {
        input_type: InputType::Text,
        constraints: Constraints {
            min_length: Some(3),
            max_length: Some(50),
            ..Default::default()
        },
        ..Default::default()
    };
    
    assert!(validator.validate_input("ab", &rules).is_err());
    assert!(validator.validate_input("abc", &rules).is_ok());
    assert!(validator.validate_input("a".repeat(51), &rules).is_err());
}

#[test]
fn test_progress_tracking() {
    let engine = ProgressFeedbackEngine::new();
    engine.start_workflow("test", 3).unwrap();
    
    engine.start_step("step1", 1).unwrap();
    engine.complete_step(1).unwrap();
    
    assert_eq!(engine.get_progress().completed_steps, 1);
}
```

### Property-Based Testing

**Properties to Test**:

- **Input Validation Idempotence**: Validating the same input twice produces the same result
- **Progress Monotonicity**: Progress only increases, never decreases
- **Summary Consistency**: Summary counts match actual step results
- **Error Message Clarity**: All error messages are non-empty and actionable

**Example Properties**:

```rust
#[test]
fn prop_validation_idempotent(input: String, rules: ValidationRules) {
    let validator = InputValidationEngine::new();
    let result1 = validator.validate_input(&input, &rules);
    let result2 = validator.validate_input(&input, &rules);
    assert_eq!(result1, result2);
}

#[test]
fn prop_progress_monotonic(steps: Vec<WorkflowStep>) {
    let engine = ProgressFeedbackEngine::new();
    engine.start_workflow("test", steps.len()).unwrap();
    
    let mut prev_completed = 0;
    for (i, _) in steps.iter().enumerate() {
        engine.complete_step(i).unwrap();
        let current = engine.get_progress().completed_steps;
        assert!(current >= prev_completed);
        prev_completed = current;
    }
}
```

### Integration Testing

**Test Scenarios**:

- Complete interactive workflow with valid inputs
- Workflow with input validation failures and re-prompting
- Workflow with step failures and error handling
- Long-running workflow with periodic progress updates
- Workflow summary generation and display

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Input Validation Consistency

*For any* input and validation rules, validating the input produces the same result regardless of how many times validation is performed.

**Validates: Requirements F6-2-2.1, F6-2-2.4**

### Property 2: Validation Error Clarity

*For any* validation failure, the system generates a non-empty, actionable error message that explains what is wrong and suggests correction.

**Validates: Requirements F6-2-2.2**

### Property 3: Re-prompt on Validation Failure

*For any* invalid input, the system re-prompts the user to provide a corrected value rather than aborting.

**Validates: Requirements F6-2-2.3**

### Property 4: Progress Monotonicity

*For any* workflow execution, the number of completed steps never decreases and only increases as steps complete.

**Validates: Requirements F6-2-3.1, F6-2-3.2**

### Property 5: Step Status Accuracy

*For any* workflow step, the displayed status (success/failure) matches the actual execution result.

**Validates: Requirements F6-2-3.3**

### Property 6: Summary Completeness

*For any* completed workflow, the summary includes all executed steps and their results.

**Validates: Requirements F6-2-4.1, F6-2-4.2**

### Property 7: Failure Summary Accuracy

*For any* failed workflow, the summary correctly identifies which step failed and provides the failure reason.

**Validates: Requirements F6-2-4.3**

### Property 8: Prompt Format Display

*For any* input prompt, the system displays the field name and expected format before requesting input.

**Validates: Requirements F6-2-1.1, F6-2-1.2**

## Security Considerations

### Input Sanitization

- Sanitize all user input to prevent injection attacks
- Validate input against whitelist of allowed characters
- Escape special characters in error messages
- Prevent path traversal in file path inputs

### Sensitive Data Handling

- Never log user input containing passwords or secrets
- Mask sensitive fields in progress feedback
- Clear input buffers after validation
- Don't display sensitive data in error messages

### Error Information Disclosure

- Provide helpful error messages without revealing system internals
- Don't expose file paths or system details in errors
- Log detailed errors server-side, show generic messages to user
- Sanitize error messages before display

## Performance Considerations

### Input Validation Performance

- Validate input synchronously for immediate feedback
- Cache compiled regex patterns for format validation
- Use efficient string matching for constraint checking
- Limit validation attempts to prevent DoS

### Progress Feedback Performance

- Update progress asynchronously to avoid blocking
- Batch progress updates for high-frequency operations
- Use efficient rendering to minimize terminal I/O
- Implement progress throttling for very fast operations

### Summary Generation Performance

- Collect results incrementally during execution
- Generate summary in O(n) time where n = number of steps
- Format summary asynchronously if needed
- Cache formatted summary for re-display

## Future Enhancements

- **Input History**: Remember previous inputs for quick re-entry
- **Workflow Templates**: Pre-defined workflows for common tasks
- **Conditional Prompts**: Show/hide prompts based on previous inputs
- **Parallel Workflows**: Execute multiple workflows concurrently
- **Workflow Scheduling**: Schedule workflows to run at specific times
- **Workflow Logging**: Detailed logs of all workflow executions
- **Workflow Rollback**: Undo workflow actions if needed

---

**Last Updated**: November 19, 2025
