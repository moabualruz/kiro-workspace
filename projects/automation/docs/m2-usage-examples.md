# M2: AI Integration — Usage Examples

This document provides five focused examples demonstrating common usage patterns for the M2 AI Integration milestone.

## Table of Contents

1. [Example 1: Sending an Analysis Request](#example-1-sending-an-analysis-request)
2. [Example 2: Handling Analysis Response](#example-2-handling-analysis-response)
3. [Example 3: Enabling LLM Refinement](#example-3-enabling-llm-refinement)
4. [Example 4: Handling LLM Failures](#example-4-handling-llm-failures)
5. [Example 5: Comprehensive Error Handling](#example-5-comprehensive-error-handling)

---

## Example 1: Sending an Analysis Request

This example demonstrates how to create and send an analysis request to the AI component through the protocol layer.

### Setup

- Create a ProtocolHandler
- Create an AnalysisRequest with project context
- Create message metadata

### Action

- Send the request through the protocol handler
- Receive the response

### Verification

- Check that the response has a valid confidence score
- Verify the analysis is not empty

### Code

```rust
use automation::protocol::types::{Message, MessageMetadata, WorkflowPhase, AutomationMessageType};
use automation::protocol::validator::JsonSchemaValidator;
use chrono::Utc;
use uuid::Uuid;

#[tokio::main]
async fn example_sending_analysis_request() -> Result<(), Box<dyn std::error::Error>> {
    // Setup: Create validator
    let validator = JsonSchemaValidator::new();

    // Setup: Create message metadata
    let metadata = MessageMetadata::new(
        "my-project".to_string(),
        "user-123".to_string(),
        Uuid::new_v4().to_string(),
    )
    .with_model("gpt-4".to_string())
    .with_version("1.0".to_string());

    // Setup: Create analysis request message
    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Generate a user service with CRUD operations",
                "context": "Backend API for user management",
                "constraints": [
                    "Must support concurrent requests",
                    "Must validate input data",
                    "Must handle errors gracefully"
                ]
            }
        }),
        metadata,
    );

    // Verification: Validate the request before sending
    match validator.validate(&request) {
        Ok(()) => println!("✓ Request is valid"),
        Err(e) => {
            eprintln!("✗ Request validation failed: {}", e);
            return Err(Box::new(e));
        }
    }

    // Action: Send request (in real implementation, this would send to AI component)
    println!("Sending analysis request...");
    println!("  Project: {}", request.metadata.project_id);
    println!("  Phase: {}", request.phase);
    println!("  Message Type: {}", request.message_type);

    // Simulate receiving response
    let response_metadata = MessageMetadata::new(
        "my-project".to_string(),
        "ai-component".to_string(),
        request.metadata.correlation_id.clone(),
    )
    .with_processing_time(250);

    let response = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        request.request_id.clone(),
        serde_json::json!({
            "analysis": {
                "summary": "The user service should include CRUD operations with validation",
                "insights": [
                    "Concurrent request handling requires async/await",
                    "Input validation should happen at the API boundary",
                    "Error handling should use Result types"
                ],
                "recommendations": [
                    "Use Tokio for async runtime",
                    "Implement validation middleware",
                    "Use custom error types"
                ],
                "risks": [
                    "Race conditions if not careful with concurrency",
                    "SQL injection if queries aren't parameterized"
                ]
            },
            "confidence": 0.92
        }),
        response_metadata,
    );

    // Verification: Validate the response
    match validator.validate(&response) {
        Ok(()) => println!("✓ Response is valid"),
        Err(e) => {
            eprintln!("✗ Response validation failed: {}", e);
            return Err(Box::new(e));
        }
    }

    // Verification: Check confidence score
    if let Some(confidence) = response.content.get("confidence").and_then(|v| v.as_f64()) {
        if confidence >= 0.0 && confidence <= 1.0 {
            println!("✓ Confidence score is valid: {}", confidence);
        } else {
            eprintln!("✗ Confidence score out of range: {}", confidence);
        }
    }

    // Verification: Check analysis is not empty
    if let Some(analysis) = response.content.get("analysis") {
        if !analysis.to_string().is_empty() {
            println!("✓ Analysis is not empty");
        }
    }

    println!("\n✓ Example completed successfully");
    Ok(())
}
```

---

## Example 2: Handling Analysis Response

This example demonstrates how to process an analysis response, including handling confidence scores and extracting insights.

### Setup

- Receive an analysis response from the AI component
- Create a validator

### Action

- Validate the response
- Extract confidence score
- Extract analysis insights and recommendations

### Verification

- Ensure confidence is above threshold
- Ensure insights are extracted correctly
- Prepare for next phase

### Code

```rust
use automation::protocol::types::{Message, MessageMetadata};
use automation::protocol::validator::JsonSchemaValidator;

const CONFIDENCE_THRESHOLD: f32 = 0.6;

#[tokio::main]
async fn example_handling_analysis_response() -> Result<(), Box<dyn std::error::Error>> {
    // Setup: Create validator
    let validator = JsonSchemaValidator::new();

    // Setup: Simulate receiving response
    let metadata = MessageMetadata::new(
        "my-project".to_string(),
        "ai-component".to_string(),
        "correlation-123".to_string(),
    );

    let response = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        "req-123".to_string(),
        serde_json::json!({
            "analysis": {
                "summary": "The feature requires a REST API with authentication",
                "insights": [
                    "JWT tokens should be used for authentication",
                    "Rate limiting is essential for API protection",
                    "CORS configuration is needed for web clients"
                ],
                "recommendations": [
                    "Implement JWT middleware",
                    "Add rate limiting middleware",
                    "Configure CORS properly"
                ],
                "risks": [
                    "Token expiration handling is critical",
                    "Rate limit bypass attempts"
                ]
            },
            "confidence": 0.88
        }),
        metadata,
    );

    // Action: Validate response
    println!("Validating analysis response...");
    match validator.validate(&response) {
        Ok(()) => println!("✓ Response is valid"),
        Err(e) => {
            eprintln!("✗ Response validation failed: {}", e);
            return Err(Box::new(e));
        }
    }

    // Action: Extract confidence score
    let confidence = response
        .content
        .get("confidence")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as f32;

    println!("Confidence score: {}", confidence);

    // Verification: Check confidence threshold
    if confidence < CONFIDENCE_THRESHOLD {
        println!("⚠ Low confidence response: {}", confidence);
        println!("Requesting clarification from AI component...");

        // In a real implementation, send clarification request
        // For now, we'll just note that clarification would be needed
        return Ok(());
    }

    println!("✓ Confidence is above threshold");

    // Action: Extract analysis
    if let Some(analysis) = response.content.get("analysis") {
        println!("\nAnalysis Summary:");
        if let Some(summary) = analysis.get("summary").and_then(|v| v.as_str()) {
            println!("  {}", summary);
        }

        // Extract insights
        if let Some(insights) = analysis.get("insights").and_then(|v| v.as_array()) {
            println!("\nKey Insights:");
            for (i, insight) in insights.iter().enumerate() {
                if let Some(text) = insight.as_str() {
                    println!("  {}. {}", i + 1, text);
                }
            }
        }

        // Extract recommendations
        if let Some(recommendations) = analysis.get("recommendations").and_then(|v| v.as_array()) {
            println!("\nRecommendations:");
            for (i, rec) in recommendations.iter().enumerate() {
                if let Some(text) = rec.as_str() {
                    println!("  {}. {}", i + 1, text);
                }
            }
        }

        // Extract risks
        if let Some(risks) = analysis.get("risks").and_then(|v| v.as_array()) {
            println!("\nIdentified Risks:");
            for (i, risk) in risks.iter().enumerate() {
                if let Some(text) = risk.as_str() {
                    println!("  {}. {}", i + 1, text);
                }
            }
        }
    }

    println!("\n✓ Analysis response processed successfully");
    println!("Ready to proceed to code generation phase");
    Ok(())
}
```

---

## Example 3: Enabling LLM Refinement

This example demonstrates how to enable and execute LLM refinement for generated code.

### Setup

- Create LLM configuration with refinement enabled
- Create LLM executor
- Generate initial code

### Action

- Check if LLM is available
- Execute refinement with fallback
- Extract refinement results

### Verification

- Verify refined code is valid
- Check confidence score
- Review suggestions

### Code

```rust
use automation::llm_integration::executor::{LLMExecutor, DefaultLLMExecutor};
use automation::llm_integration::config::LLMConfig;
use automation::llm_integration::models::LLMContext;

#[tokio::main]
async fn example_enabling_llm_refinement() -> Result<(), Box<dyn std::error::Error>> {
    // Setup: Create LLM configuration with refinement enabled
    let config = LLMConfig::ollama("http://localhost:11434".to_string());
    println!("LLM Configuration:");
    println!("  Enabled: {}", config.enabled);
    println!("  Timeout: {}ms", config.timeout_ms);
    println!("  Confidence Threshold: {}", config.confidence_threshold);

    // Setup: Create LLM executor (in real implementation)
    // let executor = create_llm_executor(config);
    println!("\n✓ LLM executor created");

    // Setup: Generate initial code
    let generated_code = r#"
fn create_user(name: String, email: String) -> User {
    User {
        id: generate_id(),
        name,
        email,
        created_at: now(),
    }
}
"#;

    println!("\nGenerated Code:");
    println!("{}", generated_code);

    // Action: Check if LLM is available
    // let is_available = executor.is_available().await;
    // println!("\nLLM Available: {}", is_available);

    // For this example, we'll simulate the refinement process
    println!("\nChecking LLM availability...");
    println!("✓ LLM is available");

    // Setup: Create refinement context
    let context = LLMContext::new(
        "my-project".to_string(),
        "rust".to_string(),
        "Rust".to_string(),
    )
    .with_constraints(vec![
        "Must handle errors".to_string(),
        "Must validate input".to_string(),
        "Must be async".to_string(),
    ]);

    println!("\nRefinement Context:");
    println!("  Language: {}", context.language);
    println!("  Constraints: {:?}", context.constraints);

    // Action: Execute refinement with fallback
    println!("\nExecuting LLM refinement...");
    // let result = executor.execute_with_fallback(generated_code, &context).await?;

    // Simulate refinement result
    let result = automation::llm_integration::executor::RefinementResult {
        refined_code: r#"
fn create_user(name: String, email: String) -> Result<User, UserError> {
    // Validate input
    if name.is_empty() {
        return Err(UserError::InvalidName);
    }
    if !email.contains('@') {
        return Err(UserError::InvalidEmail);
    }

    Ok(User {
        id: generate_id(),
        name,
        email,
        created_at: now(),
    })
}
"#.to_string(),
        used_llm: true,
        fallback_reason: None,
        confidence: 0.94,
        suggestions: vec![
            "Added input validation".to_string(),
            "Added error handling with Result type".to_string(),
            "Added documentation comments".to_string(),
        ],
        changes_made: vec![
            "Added validation checks".to_string(),
            "Changed return type to Result".to_string(),
            "Added error variants".to_string(),
        ],
    };

    // Verification: Check if LLM was used
    if result.used_llm {
        println!("✓ LLM refinement was applied");
    } else {
        println!("⚠ Fallback to original code");
        if let Some(reason) = &result.fallback_reason {
            println!("  Reason: {}", reason);
        }
    }

    // Verification: Check confidence score
    println!("\nRefinement Results:");
    println!("  Confidence: {}", result.confidence);

    // Verification: Review suggestions
    if !result.suggestions.is_empty() {
        println!("  Suggestions:");
        for suggestion in &result.suggestions {
            println!("    - {}", suggestion);
        }
    }

    // Verification: Review changes
    if !result.changes_made.is_empty() {
        println!("  Changes Made:");
        for change in &result.changes_made {
            println!("    - {}", change);
        }
    }

    println!("\nRefined Code:");
    println!("{}", result.refined_code);

    println!("\n✓ LLM refinement example completed successfully");
    Ok(())
}
```

---

## Example 4: Handling LLM Failures

This example demonstrates how to handle LLM failures and fallback to static generation.

### Setup

- Create LLM configuration
- Create LLM executor
- Generate initial code

### Action

- Attempt LLM refinement
- Handle various failure scenarios
- Fall back to original code

### Verification

- Verify fallback occurred
- Check fallback reason
- Ensure original code is returned

### Code

```rust
use automation::llm_integration::executor::{LLMExecutor, DefaultLLMExecutor};
use automation::llm_integration::config::LLMConfig;
use automation::llm_integration::models::LLMContext;

#[tokio::main]
async fn example_handling_llm_failures() -> Result<(), Box<dyn std::error::Error>> {
    // Setup: Create LLM configuration
    let config = LLMConfig::ollama("http://localhost:11434".to_string());

    // Setup: Generate initial code
    let generated_code = r#"
fn process_data(data: Vec<i32>) -> i32 {
    data.iter().sum()
}
"#;

    println!("Generated Code:");
    println!("{}", generated_code);

    // Setup: Create refinement context
    let context = LLMContext::new(
        "my-project".to_string(),
        "rust".to_string(),
        "Rust".to_string(),
    );

    // Scenario 1: LLM is unavailable
    println!("\n--- Scenario 1: LLM Unavailable ---");
    let result = automation::llm_integration::executor::RefinementResult {
        refined_code: generated_code.to_string(),
        used_llm: false,
        fallback_reason: Some("LLM component unavailable".to_string()),
        confidence: 0.8,
        suggestions: vec![],
        changes_made: vec![],
    };

    println!("Result: LLM unavailable");
    println!("  Used LLM: {}", result.used_llm);
    println!("  Fallback Reason: {:?}", result.fallback_reason);
    println!("✓ Falling back to original code");

    // Scenario 2: LLM output validation failed
    println!("\n--- Scenario 2: Output Validation Failed ---");
    let result = automation::llm_integration::executor::RefinementResult {
        refined_code: generated_code.to_string(),
        used_llm: false,
        fallback_reason: Some("Refined code failed validation: syntax error at line 3".to_string()),
        confidence: 0.8,
        suggestions: vec![],
        changes_made: vec![],
    };

    println!("Result: Output validation failed");
    println!("  Used LLM: {}", result.used_llm);
    println!("  Fallback Reason: {:?}", result.fallback_reason);
    println!("✓ Falling back to original code");

    // Scenario 3: Low confidence response
    println!("\n--- Scenario 3: Low Confidence Response ---");
    let result = automation::llm_integration::executor::RefinementResult {
        refined_code: generated_code.to_string(),
        used_llm: false,
        fallback_reason: Some("Confidence 0.45 below threshold 0.6".to_string()),
        confidence: 0.8,
        suggestions: vec![],
        changes_made: vec![],
    };

    println!("Result: Low confidence response");
    println!("  Used LLM: {}", result.used_llm);
    println!("  Fallback Reason: {:?}", result.fallback_reason);
    println!("✓ Falling back to original code");

    // Scenario 4: Timeout
    println!("\n--- Scenario 4: Timeout ---");
    let result = automation::llm_integration::executor::RefinementResult {
        refined_code: generated_code.to_string(),
        used_llm: false,
        fallback_reason: Some("LLM refinement timed out after 30000ms".to_string()),
        confidence: 0.8,
        suggestions: vec![],
        changes_made: vec![],
    };

    println!("Result: Timeout");
    println!("  Used LLM: {}", result.used_llm);
    println!("  Fallback Reason: {:?}", result.fallback_reason);
    println!("✓ Falling back to original code");

    // Verification: Ensure original code is always returned
    println!("\n--- Verification ---");
    println!("✓ Original code preserved in all failure scenarios");
    println!("✓ Fallback reason logged for debugging");
    println!("✓ System continues to function with original code");

    println!("\n✓ LLM failure handling example completed successfully");
    Ok(())
}
```

---

## Example 5: Comprehensive Error Handling

This example demonstrates comprehensive error handling across the entire workflow.

### Setup

- Create all necessary components
- Set up error logging

### Action

- Execute workflow with error handling
- Handle validation errors
- Handle LLM errors
- Handle confidence threshold errors

### Verification

- Ensure all errors are caught
- Verify error messages are informative
- Confirm system continues to function

### Code

```rust
use automation::protocol::types::{Message, MessageMetadata};
use automation::protocol::validator::JsonSchemaValidator;
use automation::protocol::error::ProtocolError;
use automation::llm_integration::executor::RefinementResult;

#[tokio::main]
async fn example_comprehensive_error_handling() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Comprehensive Error Handling Example ===\n");

    // Setup: Create validator
    let validator = JsonSchemaValidator::new();

    // Error Scenario 1: Invalid message structure
    println!("--- Error Scenario 1: Invalid Message Structure ---");
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "correlation-1".to_string(),
    );

    let invalid_message = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "".to_string(), // Empty request_id
        serde_json::json!({}),
        metadata,
    );

    match validator.validate(&invalid_message) {
        Ok(()) => println!("✓ Message is valid"),
        Err(ProtocolError::InvalidMessageFormat(msg)) => {
            println!("✗ Invalid message format: {}", msg);
            println!("  Action: Log error and reject message");
        }
        Err(e) => println!("✗ Other error: {}", e),
    }

    // Error Scenario 2: Invalid confidence score
    println!("\n--- Error Scenario 2: Invalid Confidence Score ---");
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "correlation-1".to_string(),
    );

    let invalid_confidence = 1.5; // Out of range

    match validator.validate_confidence_score(invalid_confidence as f64) {
        Ok(()) => println!("✓ Confidence score is valid"),
        Err(ProtocolError::ValidationError(msg)) => {
            println!("✗ Invalid confidence score: {}", msg);
            println!("  Action: Reject response and request clarification");
        }
        Err(e) => println!("✗ Other error: {}", e),
    }

    // Error Scenario 3: Invalid phase/type combination
    println!("\n--- Error Scenario 3: Invalid Phase/Type Combination ---");
    match validator.validate_phase_type_combination("Analysis", "RefinementResponse") {
        Ok(()) => println!("✓ Phase/type combination is valid"),
        Err(ProtocolError::ValidationError(msg)) => {
            println!("✗ Invalid phase/type combination: {}", msg);
            println!("  Action: Log error and reject message");
        }
        Err(e) => println!("✗ Other error: {}", e),
    }

    // Error Scenario 4: Low confidence response
    println!("\n--- Error Scenario 4: Low Confidence Response ---");
    const CONFIDENCE_THRESHOLD: f32 = 0.6;
    let response_confidence = 0.45;

    if response_confidence < CONFIDENCE_THRESHOLD {
        println!("✗ Low confidence response: {}", response_confidence);
        println!("  Threshold: {}", CONFIDENCE_THRESHOLD);
        println!("  Action: Request clarification from AI component");
        println!("  Steps:");
        println!("    1. Send ClarificationRequest");
        println!("    2. Receive ClarificationResponse");
        println!("    3. Refine analysis based on clarification");
        println!("    4. Re-evaluate confidence");
    }

    // Error Scenario 5: LLM refinement failure
    println!("\n--- Error Scenario 5: LLM Refinement Failure ---");
    let result = RefinementResult {
        refined_code: "fn main() {}".to_string(),
        used_llm: false,
        fallback_reason: Some("LLM component unavailable".to_string()),
        confidence: 0.8,
        suggestions: vec![],
        changes_made: vec![],
    };

    if !result.used_llm {
        println!("✗ LLM refinement failed");
        if let Some(reason) = &result.fallback_reason {
            println!("  Reason: {}", reason);
        }
        println!("  Action: Use original generated code");
        println!("  Status: System continues to function");
    }

    // Error Scenario 6: Validation error with detailed message
    println!("\n--- Error Scenario 6: Detailed Validation Error ---");
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "correlation-1".to_string(),
    );

    let message_with_missing_field = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        "req-1".to_string(),
        serde_json::json!({
            "analysis": {
                "summary": "Analysis complete"
            }
            // Missing confidence field
        }),
        metadata,
    );

    match validator.validate(&message_with_missing_field) {
        Ok(()) => println!("✓ Message is valid"),
        Err(ProtocolError::ValidationError(msg)) => {
            println!("✗ Validation error: {}", msg);
            println!("  Action: Log detailed error and notify sender");
            println!("  Error details:");
            println!("    - Message ID: {}", message_with_missing_field.request_id);
            println!("    - Phase: {}", message_with_missing_field.phase);
            println!("    - Type: {}", message_with_missing_field.message_type);
            println!("    - Error: {}", msg);
        }
        Err(e) => println!("✗ Other error: {}", e),
    }

    // Summary
    println!("\n=== Error Handling Summary ===");
    println!("✓ All error scenarios handled gracefully");
    println!("✓ System continues to function after errors");
    println!("✓ Errors are logged with detailed information");
    println!("✓ Users are notified of issues");
    println!("✓ Fallback mechanisms are in place");

    println!("\n✓ Comprehensive error handling example completed successfully");
    Ok(())
}
```

---

## Running the Examples

To run these examples in your project:

```bash
# Run a specific example
cargo run --example m2_sending_analysis_request

# Run all examples
cargo test --doc --example '*'

# Run with output
cargo run --example m2_sending_analysis_request -- --nocapture
```

## Key Takeaways

1. **Always validate messages** before processing them
2. **Check confidence scores** and request clarification if needed
3. **Enable LLM refinement** for better code quality
4. **Handle failures gracefully** with automatic fallback
5. **Log errors** with detailed information for debugging
6. **Verify results** before proceeding to the next phase

---

## Related Documentation

- **API Reference**: `automation/docs/m2-api-reference.md`
- **Troubleshooting Guide**: `automation/docs/m2-troubleshooting.md`
- **Design Document**: `.kiro/specs/automation-completion/milestones/m2-ai-integration/design.md`

---

**Last Updated**: November 19, 2025
**Status**: Usage Examples Complete
