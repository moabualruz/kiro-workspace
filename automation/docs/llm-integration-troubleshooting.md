# LLM Integration Troubleshooting Guide

This guide helps you diagnose and resolve common issues with the LLM Integration feature.

## Table of Contents

1. [Common Issues and Solutions](#common-issues-and-solutions)
2. [LLM Platform Setup Guide](#llm-platform-setup-guide)
3. [Configuration Troubleshooting](#configuration-troubleshooting)
4. [Performance Optimization Tips](#performance-optimization-tips)
5. [Debugging](#debugging)

## Common Issues and Solutions

### Issue: LLM Component Unavailable

**Symptoms:**

- Refinement always falls back to static generation
- Error message: "LLM component unavailable"
- Health check returns `Unavailable` status

**Diagnosis:**

1. Check if the LLM platform is running
2. Verify the endpoint URL is correct
3. Check network connectivity
4. Verify firewall rules

**Solutions:**

**For Ollama:**

```bash
# Check if Ollama is running
curl http://localhost:11434/api/tags

# If not running, start Ollama
ollama serve

# Verify the endpoint
curl -X POST http://localhost:11434/api/generate \
  -H "Content-Type: application/json" \
  -d '{"model": "mistral", "prompt": "test"}'
```

**For LM Studio:**

```bash
# Check if LM Studio is running
curl http://localhost:8000/api/status

# If not running, start LM Studio
# Open LM Studio application and start the server
```

**Configuration Check:**

```rust
use automation::llm_integration::LLMIntegrationAPI;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMIntegrationAPI::load_config_from_env();
    println!("Endpoint: {}", config.endpoint);
    println!("Platform: {:?}", config.platform);
    
    // Test connectivity
    let client = reqwest::Client::new();
    match client.get(&config.endpoint).send().await {
        Ok(response) => println!("Connected: {}", response.status()),
        Err(e) => println!("Connection failed: {}", e),
    }
    
    Ok(())
}
```

### Issue: Refinement Timeout

**Symptoms:**

- Error message: "LLM refinement timed out"
- Refinement takes longer than expected
- Falls back to static generation after timeout

**Diagnosis:**

1. Check LLM platform performance
2. Verify code size is reasonable
3. Check system resources (CPU, memory)
4. Check network latency

**Solutions:**

**Increase Timeout:**

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform};

let config = LLMConfig {
    enabled: true,
    platform: LLMPlatform::Ollama,
    endpoint: "http://localhost:11434".to_string(),
    timeout_ms: 60000,  // Increase from 30000 to 60000
    confidence_threshold: 0.6,
    max_retries: 3,
};

let api = LLMIntegrationAPI::new(config).await?;
```

**Check LLM Performance:**

```bash
# For Ollama
time curl -X POST http://localhost:11434/api/generate \
  -H "Content-Type: application/json" \
  -d '{"model": "mistral", "prompt": "test", "stream": false}'

# For LM Studio
time curl -X POST http://localhost:8000/api/generate \
  -H "Content-Type: application/json" \
  -d '{"model": "default", "prompt": "test"}'
```

**Reduce Code Size:**

```rust
// If code is very large, consider splitting it
let code = "...very large code...";

if code.len() > 10000 {
    println!("Code is large, consider splitting");
    // Split into smaller chunks
    let chunks: Vec<&str> = code.split("\n\n").collect();
    for chunk in chunks {
        let result = api.refine_code(chunk, &context).await?;
        // Process each chunk
    }
} else {
    let result = api.refine_code(code, &context).await?;
}
```

### Issue: Invalid Output from LLM

**Symptoms:**

- Error message: "Refined code failed validation"
- Refinement always falls back to static generation
- Validation errors in logs

**Diagnosis:**

1. Check LLM model quality
2. Verify refinement context is correct
3. Check output validator configuration
4. Review LLM suggestions

**Solutions:**

**Verify LLM Output:**

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform, LLMContext};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMConfig::ollama("http://localhost:11434".to_string());
    let api = LLMIntegrationAPI::new(config).await?;

    let code = "fn main() {}";
    let context = LLMContext::new(
        "test".to_string(),
        "main.rs".to_string(),
        "Rust".to_string(),
    );

    let result = api.refine_code(code, &context).await?;

    if !result.used_llm {
        println!("Fallback reason: {:?}", result.fallback_reason);
        println!("Suggestions: {:?}", result.suggestions);
    }

    Ok(())
}
```

**Check Validator Configuration:**

```rust
use automation::llm_integration::validators::DefaultOutputValidator;

let validator = DefaultOutputValidator::new();

// Test validation directly
let original = "fn main() {}";
let refined = "fn main() { println!(\"Hello\"); }";

match validator.validate_syntax(refined) {
    Ok(_) => println!("Syntax is valid"),
    Err(e) => println!("Syntax error: {}", e),
}
```

**Lower Confidence Threshold:**

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform};

let config = LLMConfig {
    enabled: true,
    platform: LLMPlatform::Ollama,
    endpoint: "http://localhost:11434".to_string(),
    timeout_ms: 30000,
    confidence_threshold: 0.4,  // Lower from 0.6 to 0.4
    max_retries: 3,
};

let api = LLMIntegrationAPI::new(config).await?;
```

### Issue: High Memory Usage

**Symptoms:**

- System memory usage increases during refinement
- Refinement becomes slow over time
- Out of memory errors

**Diagnosis:**

1. Check code size being refined
2. Monitor LLM platform memory usage
3. Check for memory leaks in feedback handlers
4. Verify system resources

**Solutions:**

**Limit Code Size:**

```rust
const MAX_CODE_SIZE: usize = 50000;

let code = "...";

if code.len() > MAX_CODE_SIZE {
    eprintln!("Code size {} exceeds limit {}", code.len(), MAX_CODE_SIZE);
    return Ok(code.to_string());
}

let result = api.refine_code(code, &context).await?;
```

**Monitor Memory Usage:**

```bash
# On Linux
watch -n 1 'ps aux | grep ollama'

# On macOS
top -p $(pgrep ollama)

# On Windows
tasklist | findstr ollama
```

**Restart LLM Platform:**

```bash
# For Ollama
pkill ollama
sleep 2
ollama serve

# For LM Studio
# Restart the application
```

### Issue: Network Connectivity Problems

**Symptoms:**

- Error message: "Network error"
- Connection refused errors
- DNS resolution failures

**Diagnosis:**

1. Check network connectivity
2. Verify endpoint URL
3. Check firewall rules
4. Verify DNS resolution

**Solutions:**

**Test Network Connectivity:**

```bash
# Test basic connectivity
ping localhost

# Test endpoint
curl -v http://localhost:11434/api/tags

# Test with timeout
curl --max-time 5 http://localhost:11434/api/tags
```

**Verify Endpoint Configuration:**

```rust
use automation::llm_integration::LLMIntegrationAPI;

let config = LLMIntegrationAPI::load_config_from_env();
println!("Endpoint: {}", config.endpoint);

// Test endpoint
let client = reqwest::Client::new();
match client.get(&config.endpoint).send().await {
    Ok(response) => println!("Status: {}", response.status()),
    Err(e) => println!("Error: {}", e),
}
```

**Check Firewall Rules:**

```bash
# On Linux
sudo ufw status
sudo ufw allow 11434/tcp  # For Ollama
sudo ufw allow 8000/tcp   # For LM Studio

# On macOS
# Check System Preferences > Security & Privacy > Firewall

# On Windows
# Check Windows Defender Firewall
```

## LLM Platform Setup Guide

### Ollama Setup

**Installation:**

```bash
# macOS
brew install ollama

# Linux
curl https://ollama.ai/install.sh | sh

# Windows
# Download from https://ollama.ai/download
```

**Starting Ollama:**

```bash
# Start the server
ollama serve

# In another terminal, pull a model
ollama pull mistral
ollama pull neural-chat
ollama pull dolphin-mixtral
```

**Verifying Installation:**

```bash
# Check if Ollama is running
curl http://localhost:11434/api/tags

# Test refinement
curl -X POST http://localhost:11434/api/generate \
  -H "Content-Type: application/json" \
  -d '{
    "model": "mistral",
    "prompt": "Refine this code: fn main() {}",
    "stream": false
  }'
```

**Configuration for Ollama:**

```toml
[llm]
enabled = true
platform = "ollama"
endpoint = "http://localhost:11434"
timeout_ms = 30000
confidence_threshold = 0.6
max_retries = 3
```

### LM Studio Setup

**Installation:**

```bash
# Download from https://lmstudio.ai/
# Install and run the application
```

**Starting LM Studio:**

1. Open LM Studio application
2. Download a model (e.g., Mistral, Neural Chat)
3. Click "Start Server"
4. Server will run on `http://localhost:8000`

**Verifying Installation:**

```bash
# Check if LM Studio is running
curl http://localhost:8000/api/status

# Test refinement
curl -X POST http://localhost:8000/api/generate \
  -H "Content-Type: application/json" \
  -d '{
    "model": "default",
    "prompt": "Refine this code: fn main() {}",
    "stream": false
  }'
```

**Configuration for LM Studio:**

```toml
[llm]
enabled = true
platform = "lm_studio"
endpoint = "http://localhost:8000"
timeout_ms = 30000
confidence_threshold = 0.6
max_retries = 3
```

## Configuration Troubleshooting

### Issue: Configuration Not Loading

**Symptoms:**

- Configuration values are defaults
- Environment variables are ignored
- Configuration file not found

**Diagnosis:**

1. Check environment variables are set
2. Verify configuration file path
3. Check file permissions
4. Verify TOML syntax

**Solutions:**

**Verify Environment Variables:**

```bash
# Check if variables are set
echo $LLM_ENABLED
echo $LLM_PLATFORM
echo $LLM_ENDPOINT

# Set variables
export LLM_ENABLED=true
export LLM_PLATFORM=ollama
export LLM_ENDPOINT=http://localhost:11434
```

**Verify Configuration File:**

```bash
# Check if file exists
ls -la llm-config.toml

# Check file permissions
chmod 644 llm-config.toml

# Validate TOML syntax
cat llm-config.toml
```

**Test Configuration Loading:**

```rust
use automation::llm_integration::LLMIntegrationAPI;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load from environment
    let config_env = LLMIntegrationAPI::load_config_from_env();
    println!("From env: {:?}", config_env);

    // Load from file
    let config_file = LLMIntegrationAPI::load_config_from_file("llm-config.toml")?;
    println!("From file: {:?}", config_file);

    Ok(())
}
```

### Issue: Invalid Configuration Values

**Symptoms:**

- Validation errors
- Configuration rejected
- Unexpected behavior

**Diagnosis:**

1. Check value ranges
2. Verify data types
3. Check for typos
4. Validate against schema

**Solutions:**

**Validate Configuration:**

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform};

let config = LLMConfig {
    enabled: true,
    platform: LLMPlatform::Ollama,
    endpoint: "http://localhost:11434".to_string(),
    timeout_ms: 30000,
    confidence_threshold: 0.6,
    max_retries: 3,
};

// Validate
assert!(config.timeout_ms > 0, "Timeout must be > 0");
assert!(config.confidence_threshold >= 0.0 && config.confidence_threshold <= 1.0, 
        "Confidence must be 0.0-1.0");

println!("Configuration is valid");
```

**Check Configuration Values:**

```rust
let config = LLMIntegrationAPI::load_config_from_env();

println!("Enabled: {}", config.enabled);
println!("Platform: {:?}", config.platform);
println!("Endpoint: {}", config.endpoint);
println!("Timeout: {}ms", config.timeout_ms);
println!("Confidence threshold: {}", config.confidence_threshold);
println!("Max retries: {}", config.max_retries);
```

## Performance Optimization Tips

### Tip 1: Use Appropriate Timeout

**Recommendation:**

- Small code (< 1KB): 10-15 seconds
- Medium code (1-10KB): 20-30 seconds
- Large code (> 10KB): 30-60 seconds

```rust
let timeout_ms = match code.len() {
    0..=1000 => 10000,
    1001..=10000 => 20000,
    _ => 30000,
};

let config = LLMConfig {
    timeout_ms,
    ..Default::default()
};
```

### Tip 2: Batch Processing

**Recommendation:**

- Process multiple files in parallel
- Use tokio tasks for concurrent refinement
- Limit concurrent tasks to avoid overload

```rust
use tokio::task;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = Arc::new(api);
    let mut handles = vec![];

    for (file_name, code) in code_samples {
        let api = api.clone();
        let handle = task::spawn(async move {
            let context = LLMContext::new(
                "project".to_string(),
                file_name.to_string(),
                "Rust".to_string(),
            );
            api.refine_code(code, &context).await
        });
        handles.push(handle);
    }

    for handle in handles {
        let result = handle.await??;
        println!("Result: {:?}", result);
    }

    Ok(())
}
```

### Tip 3: Cache Results

**Recommendation:**

- Cache refinement results for identical code
- Use hash of code as cache key
- Implement TTL for cache entries

```rust
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

struct RefinementCache {
    cache: Arc<Mutex<HashMap<String, String>>>,
}

impl RefinementCache {
    fn new() -> Self {
        Self {
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    async fn get_or_refine(
        &self,
        code: &str,
        api: &LLMIntegrationAPI,
        context: &LLMContext,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let hash = format!("{:x}", md5::compute(code.as_bytes()));
        
        let cache = self.cache.lock().await;
        if let Some(cached) = cache.get(&hash) {
            return Ok(cached.clone());
        }
        drop(cache);

        let result = api.refine_code(code, context).await?;
        
        let mut cache = self.cache.lock().await;
        cache.insert(hash, result.refined_code.clone());
        
        Ok(result.refined_code)
    }
}
```

### Tip 4: Monitor Performance

**Recommendation:**

- Track refinement times
- Monitor success rates
- Log performance metrics

```rust
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = LLMIntegrationAPI::new(config).await?;

    let start = Instant::now();
    let result = api.refine_code(code, &context).await?;
    let duration = start.elapsed();

    println!("Refinement took: {:?}", duration);
    println!("Used LLM: {}", result.used_llm);
    println!("Confidence: {}", result.confidence);

    Ok(())
}
```

## Debugging

### Enable Logging

**Using Environment Variables:**

```bash
# Enable debug logging
export RUST_LOG=debug
export RUST_LOG=automation::llm_integration=debug

# Run application
cargo run
```

**In Code:**

```rust
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    // Your code here

    Ok(())
}
```

### Debug Configuration

```rust
use automation::llm_integration::LLMIntegrationAPI;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMIntegrationAPI::load_config_from_env();
    
    println!("=== Configuration Debug ===");
    println!("Enabled: {}", config.enabled);
    println!("Platform: {:?}", config.platform);
    println!("Endpoint: {}", config.endpoint);
    println!("Timeout: {}ms", config.timeout_ms);
    println!("Confidence threshold: {}", config.confidence_threshold);
    println!("Max retries: {}", config.max_retries);
    
    Ok(())
}
```

### Debug Refinement Process

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = LLMIntegrationAPI::new_with_cli_feedback(config).await?;

    println!("=== Refinement Debug ===");
    println!("Code size: {} bytes", code.len());
    println!("Language: {}", context.language);
    
    let result = api.refine_code(code, &context).await?;
    
    println!("Used LLM: {}", result.used_llm);
    println!("Confidence: {}", result.confidence);
    println!("Fallback reason: {:?}", result.fallback_reason);
    println!("Changes: {:?}", result.changes_made);
    println!("Suggestions: {:?}", result.suggestions);
    
    Ok(())
}
```

## Getting Help

If you encounter issues not covered in this guide:

1. **Check the logs**: Enable debug logging and review the output
2. **Review the API documentation**: See [llm-integration-api.md](./llm-integration-api.md)
3. **Check the examples**: See [llm-integration-examples.md](./llm-integration-examples.md)
4. **Test connectivity**: Verify the LLM platform is running and accessible
5. **Validate configuration**: Ensure all configuration values are correct

For additional support, please refer to the LLM platform documentation:

- [Ollama Documentation](https://github.com/ollama/ollama)
- [LM Studio Documentation](https://lmstudio.ai/)
