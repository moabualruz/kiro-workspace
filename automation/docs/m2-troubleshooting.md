# M2: AI Integration — Troubleshooting Guide

This guide helps you diagnose and resolve common issues with the M2 AI Integration milestone.

## Table of Contents

1. [Common Validation Errors](#common-validation-errors)
2. [LLM Unavailability Troubleshooting](#llm-unavailability-troubleshooting)
3. [Low Confidence Response Handling](#low-confidence-response-handling)
4. [Performance Optimization Tips](#performance-optimization-tips)

---

## Common Validation Errors

### Error: "Missing required field: requirements"

**Symptom**: Validation fails with message about missing required field

**Cause**: The message payload doesn't include all required fields for the message type

**Diagnosis**:

1. Check the message type (e.g., "AnalysisRequest")
2. Verify the payload includes all required fields
3. Check the JSON schema for the message type

**Solution**:

```rust
// ❌ Wrong - missing required field
let message = Message::new(
    "AnalysisRequest".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({}), // Empty payload
    metadata,
);

// ✅ Correct - includes all required fields
let message = Message::new(
    "AnalysisRequest".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({
        "requirements": {
            "description": "Analyze this feature",
            "context": "Backend API",
            "constraints": []
        }
    }),
    metadata,
);
```

**Prevention**:

- Always validate messages before sending
- Use the API reference to check required fields
- Test with the validator before production

---

### Error: "Confidence score must be between 0.0 and 1.0, got 1.5"

**Symptom**: Validation fails with confidence score out of range

**Cause**: The confidence score is outside the valid range [0.0, 1.0]

**Diagnosis**:

1. Check the confidence value in the response
2. Verify it's a valid floating-point number
3. Ensure it's between 0.0 and 1.0

**Solution**:

```rust
// ❌ Wrong - confidence out of range
let response = Message::new(
    "AnalysisResponse".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({
        "analysis": { "summary": "..." },
        "confidence": 1.5 // Out of range
    }),
    metadata,
);

// ✅ Correct - confidence in valid range
let response = Message::new(
    "AnalysisResponse".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({
        "analysis": { "summary": "..." },
        "confidence": 0.85 // Valid range
    }),
    metadata,
);
```

**Prevention**:

- Clamp confidence scores: `confidence.clamp(0.0, 1.0)`
- Validate before sending
- Use type system to enforce constraints

---

### Error: "Message type 'RefinementResponse' is not valid for phase 'Analysis'"

**Symptom**: Validation fails with invalid phase/type combination

**Cause**: The message type is not valid for the specified phase

**Diagnosis**:

1. Check the phase (e.g., "Analysis", "Refinement")
2. Check the message type (e.g., "RefinementResponse")
3. Verify the combination is valid

**Valid Combinations**:

| Phase | AI Message Types | Automation Message Types |
|-------|------------------|--------------------------|
| Analysis | AnalysisResponse | AnalysisRequest |
| Generation | AnalysisResponse | ApprovalRequest |
| Refinement | RefinementResponse | RefinementRequest |
| Validation | ValidationResponse | ValidationRequest |

**Solution**:

```rust
// ❌ Wrong - invalid phase/type combination
let message = Message::new(
    "RefinementResponse".to_string(),
    "analysis".to_string(), // Wrong phase
    "req-1".to_string(),
    serde_json::json!({...}),
    metadata,
);

// ✅ Correct - valid phase/type combination
let message = Message::new(
    "RefinementResponse".to_string(),
    "refinement".to_string(), // Correct phase
    "req-1".to_string(),
    serde_json::json!({...}),
    metadata,
);
```

**Prevention**:

- Use the API reference to check valid combinations
- Validate before sending
- Use type system to enforce constraints

---

### Error: "Field 'confidence' has invalid type. Expected: number"

**Symptom**: Validation fails with type mismatch

**Cause**: A field has the wrong type (e.g., string instead of number)

**Diagnosis**:

1. Check the field type in the payload
2. Verify it matches the schema
3. Check for type conversion issues

**Solution**:

```rust
// ❌ Wrong - confidence is string
let response = Message::new(
    "AnalysisResponse".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({
        "analysis": { "summary": "..." },
        "confidence": "high" // String instead of number
    }),
    metadata,
);

// ✅ Correct - confidence is number
let response = Message::new(
    "AnalysisResponse".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({
        "analysis": { "summary": "..." },
        "confidence": 0.85 // Number
    }),
    metadata,
);
```

**Prevention**:

- Use type-safe JSON builders
- Validate JSON before sending
- Use serialization frameworks that enforce types

---

## LLM Unavailability Troubleshooting

### Problem: "LLM component unavailable"

**Symptom**: Refinement falls back to original code with "LLM component unavailable" message

**Cause**: The LLM component is not running or not accessible

**Diagnosis**:

1. Check if LLM service is running
2. Verify network connectivity
3. Check LLM configuration

**For Ollama**:

```bash
# Check if Ollama is running
curl http://localhost:11434/api/tags

# If not running, start Ollama
ollama serve

# Check available models
ollama list
```

**For LM Studio**:

```bash
# Check if LM Studio is running
curl http://localhost:1234/api/models

# If not running, start LM Studio
# (Usually runs as a GUI application)
```

**Solution**:

1. Start the LLM service
2. Verify it's accessible at the configured URL
3. Check firewall settings
4. Verify network connectivity

**Configuration Check**:

```rust
use automation::llm_integration::config::LLMConfig;

// Verify configuration
let config = LLMConfig::ollama("http://localhost:11434".to_string());
println!("LLM URL: {}", config.base_url);
println!("Timeout: {}ms", config.timeout_ms);
println!("Enabled: {}", config.enabled);
```

**Prevention**:

- Monitor LLM service health
- Set up automatic restart
- Use health checks before refinement
- Implement fallback strategies

---

### Problem: "LLM refinement timed out after 30000ms"

**Symptom**: Refinement times out and falls back to original code

**Cause**: LLM is taking too long to respond

**Diagnosis**:

1. Check LLM service performance
2. Check network latency
3. Check code size (very large code takes longer)
4. Check LLM model size

**Solution**:

1. **Increase timeout** (if appropriate):

```rust
let mut config = LLMConfig::ollama("http://localhost:11434".to_string());
config.timeout_ms = 60000; // 60 seconds instead of 30
```

2. **Optimize code size**:
   - Split large files into smaller chunks
   - Refine only the changed parts
   - Use incremental refinement

3. **Improve LLM performance**:
   - Use a faster model
   - Increase LLM resources (GPU, memory)
   - Reduce concurrent requests

4. **Check network**:
   - Verify network connectivity
   - Check for network congestion
   - Use local LLM instead of remote

**Prevention**:

- Monitor refinement times
- Set appropriate timeouts
- Optimize code size
- Use performance monitoring

---

### Problem: "LLM output validation failed: syntax error at line 42"

**Symptom**: LLM produces invalid code and falls back to original

**Cause**: LLM generated syntactically invalid code

**Diagnosis**:

1. Check the generated code
2. Identify the syntax error
3. Check LLM model quality
4. Check refinement constraints

**Solution**:

1. **Review LLM output**:
   - Check what the LLM generated
   - Identify the specific error
   - Report to LLM provider if needed

2. **Improve constraints**:
   - Add more specific constraints
   - Include syntax rules
   - Provide examples

3. **Use different model**:
   - Try a different LLM model
   - Use a model trained on your language
   - Use a larger model

4. **Disable refinement temporarily**:
   - Use static generation
   - Investigate the issue
   - Re-enable when resolved

**Prevention**:

- Validate LLM output before using
- Use syntax checking
- Monitor LLM quality
- Report issues to LLM provider

---

## Low Confidence Response Handling

### Problem: "Low confidence response: 0.45"

**Symptom**: AI component returns response with confidence below threshold

**Cause**: AI is uncertain about the analysis

**Diagnosis**:

1. Check the confidence score
2. Review the analysis
3. Check if requirements are clear
4. Check if context is sufficient

**Solution**:

1. **Request clarification**:

```rust
const CONFIDENCE_THRESHOLD: f32 = 0.6;

if response.confidence < CONFIDENCE_THRESHOLD {
    println!("Low confidence: {}", response.confidence);
    
    // Send clarification request
    let clarification_request = Message::new(
        "ClarificationRequest".to_string(),
        "analysis".to_string(),
        request_id.clone(),
        serde_json::json!({
            "ambiguities": [
                {
                    "topic": "Authentication",
                    "description": "Should we use JWT or OAuth?",
                    "options": ["JWT", "OAuth", "Both"]
                }
            ]
        }),
        metadata,
    );
    
    // Send and receive clarification response
    // Process clarification and re-analyze
}
```

2. **Improve requirements**:
   - Provide more context
   - Clarify ambiguities
   - Add examples
   - Specify constraints

3. **Adjust threshold**:
   - Lower threshold if appropriate
   - Accept lower confidence for some tasks
   - Use confidence for decision-making

**Prevention**:

- Provide clear requirements
- Include sufficient context
- Clarify ambiguities upfront
- Use examples

---

## Performance Optimization Tips

### Tip 1: Reduce Code Size for Refinement

**Problem**: Large code takes too long to refine

**Solution**:

```rust
// ❌ Wrong - refining entire file
let large_code = read_entire_file("src/main.rs");
let result = executor.execute_with_fallback(&large_code, &context).await?;

// ✅ Correct - refining specific function
let function_code = extract_function("create_user", &large_code);
let result = executor.execute_with_fallback(&function_code, &context).await?;
```

### Tip 2: Cache Refinement Results

**Problem**: Same code is refined multiple times

**Solution**:

```rust
use std::collections::HashMap;

struct RefinementCache {
    cache: HashMap<String, RefinementResult>,
}

impl RefinementCache {
    fn get_or_refine(
        &mut self,
        code: &str,
        executor: &LLMExecutor,
        context: &LLMContext,
    ) -> Result<RefinementResult> {
        let key = hash_code(code);
        
        if let Some(cached) = self.cache.get(&key) {
            return Ok(cached.clone());
        }
        
        let result = executor.execute_with_fallback(code, context).await?;
        self.cache.insert(key, result.clone());
        Ok(result)
    }
}
```

### Tip 3: Batch Refinement Requests

**Problem**: Refining many small pieces is slow

**Solution**:

```rust
// ❌ Wrong - refining one at a time
for function in functions {
    let result = executor.execute_with_fallback(&function, &context).await?;
    // Process result
}

// ✅ Correct - batch refinement
let futures: Vec<_> = functions
    .iter()
    .map(|f| executor.execute_with_fallback(f, &context))
    .collect();

let results = futures::future::join_all(futures).await;
for result in results {
    // Process result
}
```

### Tip 4: Use Appropriate Confidence Threshold

**Problem**: Too many low-confidence responses

**Solution**:

```rust
// Adjust threshold based on use case
const CRITICAL_THRESHOLD: f32 = 0.8;  // For critical code
const NORMAL_THRESHOLD: f32 = 0.6;    // For normal code
const LENIENT_THRESHOLD: f32 = 0.4;   // For exploratory code

fn get_threshold(code_type: CodeType) -> f32 {
    match code_type {
        CodeType::Critical => CRITICAL_THRESHOLD,
        CodeType::Normal => NORMAL_THRESHOLD,
        CodeType::Exploratory => LENIENT_THRESHOLD,
    }
}
```

### Tip 5: Monitor and Log Performance

**Problem**: Can't identify performance bottlenecks

**Solution**:

```rust
use std::time::Instant;

let start = Instant::now();

let result = executor.execute_with_fallback(code, &context).await?;

let elapsed = start.elapsed();
println!("Refinement took: {:?}", elapsed);
println!("Used LLM: {}", result.used_llm);
println!("Confidence: {}", result.confidence);

// Log to monitoring system
log_performance_metric("llm_refinement_time", elapsed.as_millis() as f64);
```

---

## Getting Help

If you encounter issues not covered in this guide:

1. **Check the API Reference**: `automation/docs/m2-api-reference.md`
2. **Review Usage Examples**: `automation/docs/m2-usage-examples.md`
3. **Check the Design Document**: `.kiro/specs/automation-completion/milestones/m2-ai-integration/design.md`
4. **Review Requirements**: `.kiro/specs/automation-completion/milestones/m2-ai-integration/requirements.md`
5. **Enable Debug Logging**: Set `RUST_LOG=debug` environment variable
6. **Check LLM Logs**: Review logs from Ollama or LM Studio

---

## Quick Reference

| Issue | Cause | Solution |
|-------|-------|----------|
| Validation error | Invalid message | Check required fields and types |
| Confidence out of range | Invalid score | Ensure score is between 0.0 and 1.0 |
| Invalid phase/type | Wrong combination | Check valid combinations table |
| LLM unavailable | Service not running | Start LLM service |
| Timeout | LLM too slow | Increase timeout or optimize code |
| Invalid output | Bad LLM generation | Use different model or improve constraints |
| Low confidence | Uncertain analysis | Request clarification |
| Slow performance | Large code | Reduce code size or batch requests |

---

**Last Updated**: November 19, 2025
**Status**: Troubleshooting Guide Complete
