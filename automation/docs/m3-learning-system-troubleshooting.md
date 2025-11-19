# M3: Learning System — Troubleshooting Guide

## Overview

This guide provides solutions for common issues encountered when using the M3 Learning System.

## Table of Contents

1. [Pattern Extraction Issues](#pattern-extraction-issues)
2. [Proposal Generation Issues](#proposal-generation-issues)
3. [Improvement Application Issues](#improvement-application-issues)
4. [Approval Workflow Issues](#approval-workflow-issues)
5. [Performance Optimization](#performance-optimization)
6. [Audit Trail Issues](#audit-trail-issues)
7. [Configuration Issues](#configuration-issues)

---

## Pattern Extraction Issues

### Issue 1: No Patterns Extracted

**Symptom**: `extract_patterns()` returns 0 patterns

**Possible Causes**:

1. Pattern extraction is disabled in configuration
2. Code language is not supported
3. Code is too simple or doesn't match pattern criteria
4. File path is incorrect

**Solutions**:

```rust
// 1. Check if extraction is enabled
if !config.enable_extraction {
    println!("Pattern extraction is disabled");
    // Enable it:
    config.enable_extraction = true;
}

// 2. Verify language support
let supported_languages = vec!["rust", "typescript", "python", "go"];
if !supported_languages.contains(&language) {
    println!("Language '{}' is not supported", language);
    // Use a supported language
}

// 3. Check code complexity
if code.len() < 100 {
    println!("Code is too simple for pattern extraction");
    // Add more code or use a larger sample
}

// 4. Verify file path
if !source_file.contains("/") {
    println!("File path may be incorrect: {}", source_file);
    // Use full path: src/entities/user.rs
}
```

**Diagnostic Steps**:

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let api = LearningSystemAPI::new(...)?;

    // Enable debug logging
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Debug)
        .init();

    // Try extraction with debug output
    match api.extract_patterns(code, "rust", "src/main.rs").await {
        Ok(count) => println!("Extracted {} patterns", count),
        Err(e) => println!("Error: {:?}", e),
    }

    Ok(())
}
```

---

### Issue 2: Extraction Takes Too Long

**Symptom**: Pattern extraction is slow or times out

**Possible Causes**:

1. Code file is very large
2. Complex code structure
3. Insufficient system resources
4. Extraction is not parallelized

**Solutions**:

```rust
// 1. Split large files
let chunk_size = 10000; // characters
let chunks: Vec<&str> = code.chars()
    .collect::<Vec<_>>()
    .chunks(chunk_size)
    .map(|c| std::str::from_utf8(&c.iter().collect::<Vec<_>>()).unwrap_or(""))
    .collect();

for (i, chunk) in chunks.iter().enumerate() {
    api.extract_patterns(chunk, "rust", &format!("src/main.rs#{}", i)).await?;
}

// 2. Use batch extraction with parallelization
let files = vec![...]; // Multiple files
let patterns = api.extract_patterns_batch(files).await?;

// 3. Increase timeout
let config = LearningSystemConfig {
    extraction_timeout: Duration::from_secs(60),
    ..Default::default()
};

// 4. Monitor resource usage
let memory_before = get_memory_usage();
api.extract_patterns(code, "rust", "src/main.rs").await?;
let memory_after = get_memory_usage();
println!("Memory used: {} MB", (memory_after - memory_before) / 1024 / 1024);
```

**Performance Optimization**:

```rust
// Use incremental extraction
let recent_files = get_modified_files_since(last_extraction_time);
let patterns = api.extract_patterns_batch(recent_files).await?;

// Cache extraction results
let cache = ExtractionCache::new();
if let Some(cached) = cache.get(&file_hash) {
    return Ok(cached);
}
let patterns = api.extract_patterns(code, "rust", "src/main.rs").await?;
cache.set(&file_hash, &patterns);
```

---

### Issue 3: Incorrect Pattern Detection

**Symptom**: Patterns are detected but don't match the code

**Possible Causes**:

1. Pattern matching rules are too broad
2. False positives in pattern detection
3. Language-specific syntax not handled correctly

**Solutions**:

```rust
// 1. Review extracted patterns
let patterns = api.extract_patterns(code, "rust", "src/main.rs").await?;
for pattern in patterns {
    println!("Pattern: {:?}", pattern.pattern_type);
    println!("Description: {}", pattern.description);
    println!("Confidence: {}", pattern.confidence);
    println!("Location: {}:{}", pattern.source_location.line, pattern.source_location.column);
}

// 2. Adjust confidence thresholds
let config = LearningSystemConfig {
    min_confidence: 0.9,  // Increase from 0.8
    ..Default::default()
};

// 3. Filter patterns by type
let naming_patterns: Vec<_> = patterns.iter()
    .filter(|p| matches!(p.pattern_type, PatternType::Naming))
    .collect();

// 4. Validate patterns manually
for pattern in patterns {
    if !validate_pattern(&pattern, code) {
        println!("Invalid pattern: {}", pattern.description);
    }
}
```

---

## Proposal Generation Issues

### Issue 4: No Proposals Generated

**Symptom**: `generate_proposals()` returns empty list

**Possible Causes**:

1. Insufficient patterns extracted
2. Confidence threshold too high
3. Frequency threshold too high
4. Proposal generation is disabled

**Solutions**:

```rust
// 1. Check configuration
if !config.enable_proposals {
    println!("Proposal generation is disabled");
    config.enable_proposals = true;
}

// 2. Lower thresholds
let config = LearningSystemConfig {
    min_confidence: 0.7,  // Lower from 0.8
    min_frequency: 2,     // Lower from 3
    ..Default::default()
};

// 3. Check pattern count
let patterns = api.extract_all_patterns().await?;
println!("Total patterns: {}", patterns.len());

if patterns.len() < 10 {
    println!("Insufficient patterns for proposal generation");
    // Generate more code or extract from more files
}

// 4. Debug proposal generation
let proposals = api.generate_proposals_debug(patterns, 0.8, 3).await?;
for proposal in proposals {
    println!("Proposal: {}", proposal.description);
    println!("Confidence: {}", proposal.confidence);
    println!("Frequency: {}", proposal.frequency);
}
```

---

### Issue 5: Low-Quality Proposals

**Symptom**: Generated proposals are not useful or relevant

**Possible Causes**:

1. Thresholds are too low
2. Patterns are not representative
3. Proposal generation logic needs tuning

**Solutions**:

```rust
// 1. Increase confidence threshold
let config = LearningSystemConfig {
    min_confidence: 0.9,  // Increase to 0.9
    min_frequency: 5,     // Increase to 5
    ..Default::default()
};

// 2. Review pattern quality
let patterns = api.extract_all_patterns().await?;
let high_quality = patterns.iter()
    .filter(|p| p.confidence >= 0.9 && p.frequency >= 5)
    .collect::<Vec<_>>();

println!("High-quality patterns: {}", high_quality.len());

// 3. Filter by pattern type
let domain_patterns: Vec<_> = patterns.iter()
    .filter(|p| matches!(p.pattern_type, PatternType::Domain))
    .collect();

let proposals = api.generate_proposals(domain_patterns, 0.8, 3).await?;

// 4. Manual review before generation
for pattern in patterns {
    if !is_pattern_relevant(&pattern) {
        println!("Skipping irrelevant pattern: {}", pattern.description);
        continue;
    }
    // Generate proposal for this pattern
}
```

---

## Improvement Application Issues

### Issue 6: Improvement Application Fails

**Symptom**: `apply_improvement()` returns error

**Possible Causes**:

1. Target resource not found
2. Syntax validation failed
3. Schema validation failed
4. File write permission denied

**Solutions**:

```rust
// 1. Verify resource exists
let resource_path = proposal.affected_resource;
if !std::path::Path::new(&resource_path).exists() {
    println!("Resource not found: {}", resource_path);
    // Check resource path is correct
}

// 2. Validate before application
let validation = api.validate_improvement(&proposal.id).await?;
if !validation.valid {
    println!("Validation failed:");
    for error in validation.errors {
        println!("  - {}", error);
    }
    // Fix validation errors before applying
}

// 3. Check file permissions
use std::fs;
let metadata = fs::metadata(&resource_path)?;
if metadata.permissions().readonly() {
    println!("File is read-only: {}", resource_path);
    // Make file writable
    let mut perms = metadata.permissions();
    perms.set_readonly(false);
    fs::set_permissions(&resource_path, perms)?;
}

// 4. Attempt rollback on failure
match api.apply_improvement(&proposal.id).await {
    Ok(result) => println!("Applied successfully"),
    Err(e) => {
        println!("Application failed: {}", e);
        api.rollback_improvement(&proposal.id).await?;
        println!("Rolled back changes");
    }
}
```

---

### Issue 7: Rollback Fails

**Symptom**: `rollback_improvement()` returns error

**Possible Causes**:

1. Backup not found
2. File system error
3. Concurrent modifications

**Solutions**:

```rust
// 1. Check backup exists
let backup_path = format!("{}.backup", proposal.affected_resource);
if !std::path::Path::new(&backup_path).exists() {
    println!("Backup not found: {}", backup_path);
    // Manual recovery required
}

// 2. Manual rollback
use std::fs;
let backup_path = format!("{}.backup", resource_path);
let original_path = resource_path;

if std::path::Path::new(&backup_path).exists() {
    fs::copy(&backup_path, &original_path)?;
    println!("Manually restored from backup");
}

// 3. Check for concurrent modifications
let current_hash = calculate_file_hash(&resource_path);
let expected_hash = proposal.expected_file_hash;

if current_hash != expected_hash {
    println!("File was modified after application");
    println!("Manual review required");
}

// 4. Contact administrator
println!("CRITICAL: Rollback failed");
println!("Please contact system administrator");
println!("Resource: {}", resource_path);
println!("Backup: {}", backup_path);
```

---

## Approval Workflow Issues

### Issue 8: Approval Decision Not Recorded

**Symptom**: Approval decision is not saved

**Possible Causes**:

1. Audit logging failed
2. Database connection error
3. Permission denied

**Solutions**:

```rust
// 1. Check audit logging is enabled
if !config.enable_audit_logging {
    println!("Audit logging is disabled");
    config.enable_audit_logging = true;
}

// 2. Verify database connection
match api.verify_audit_database().await {
    Ok(_) => println!("Database connection OK"),
    Err(e) => {
        println!("Database connection failed: {}", e);
        // Reconnect or use fallback
    }
}

// 3. Check permissions
if !user.has_permission("approve_proposals") {
    println!("User does not have permission to approve proposals");
    // Use authorized user
}

// 4. Retry with exponential backoff
let mut retries = 0;
loop {
    match api.approve_proposal(&proposal.id, &user.id).await {
        Ok(record) => {
            println!("Approval recorded");
            break;
        }
        Err(e) if retries < 3 => {
            println!("Approval failed, retrying: {}", e);
            tokio::time::sleep(Duration::from_secs(2_u64.pow(retries))).await;
            retries += 1;
        }
        Err(e) => {
            println!("Approval failed after retries: {}", e);
            break;
        }
    }
}
```

---

## Performance Optimization

### Issue 9: System Performance Degradation

**Symptom**: Learning system operations are slow

**Possible Causes**:

1. Large pattern database
2. Inefficient queries
3. Memory leaks
4. Disk I/O bottleneck

**Solutions**:

```rust
// 1. Monitor performance
let start = Instant::now();
let patterns = api.extract_patterns(code, "rust", "src/main.rs").await?;
let duration = start.elapsed();
println!("Extraction took: {:?}", duration);

// 2. Optimize pattern storage
// Use indexes for common queries
api.create_index_on_pattern_type().await?;
api.create_index_on_confidence().await?;

// 3. Implement caching
let cache = PatternCache::new();
if let Some(cached) = cache.get(&file_hash) {
    return Ok(cached);
}

// 4. Archive old patterns
let old_patterns = api.get_patterns_before(
    Utc::now() - Duration::days(90)
).await?;
api.archive_patterns(old_patterns).await?;

// 5. Monitor memory usage
let memory_usage = get_memory_usage();
if memory_usage > 1024 * 1024 * 1024 {  // 1GB
    println!("High memory usage: {} MB", memory_usage / 1024 / 1024);
    api.clear_cache().await?;
}
```

### Issue 10: Batch Processing is Slow

**Symptom**: Batch pattern extraction takes too long

**Possible Causes**:

1. Sequential processing instead of parallel
2. Too many files in batch
3. Large file sizes

**Solutions**:

```rust
// 1. Use parallel processing
use rayon::prelude::*;

let patterns: Vec<_> = files.par_iter()
    .map(|(code, lang, path)| {
        api.extract_patterns(code, lang, path)
    })
    .collect();

// 2. Limit batch size
let batch_size = 10;
for batch in files.chunks(batch_size) {
    let patterns = api.extract_patterns_batch(batch.to_vec()).await?;
    println!("Processed batch: {} patterns", patterns.len());
}

// 3. Filter large files
let files: Vec<_> = files.into_iter()
    .filter(|(code, _, _)| code.len() < 100_000)  // Max 100KB
    .collect();

// 4. Use streaming for very large batches
let stream = api.extract_patterns_stream(files).await?;
while let Some(patterns) = stream.next().await {
    println!("Received {} patterns", patterns.len());
}
```

---

## Audit Trail Issues

### Issue 11: Audit Trail Integrity Check Fails

**Symptom**: `verify_audit_trail()` returns false

**Possible Causes**:

1. Audit entries were modified
2. Entries are missing
3. Timestamp inconsistencies

**Solutions**:

```rust
// 1. Check for modifications
let entries = api.get_audit_trail(&proposal_id).await?;
for entry in entries {
    if !entry.immutable {
        println!("WARNING: Entry is not immutable: {}", entry.id);
    }
}

// 2. Verify entry sequence
let mut prev_timestamp = DateTime::<Utc>::MIN;
for entry in entries {
    if entry.timestamp < prev_timestamp {
        println!("ERROR: Timestamp out of order: {}", entry.id);
    }
    prev_timestamp = entry.timestamp;
}

// 3. Check for missing entries
let expected_events = vec![
    AuditEventType::ProposalCreated,
    AuditEventType::ProposalApproved,
    AuditEventType::ImprovementApplied,
];

let actual_events: Vec<_> = entries.iter()
    .map(|e| &e.event_type)
    .collect();

for expected in expected_events {
    if !actual_events.contains(&&expected) {
        println!("ERROR: Missing event: {:?}", expected);
    }
}

// 4. Restore from backup
if !is_valid {
    println!("Restoring audit trail from backup...");
    api.restore_audit_trail_from_backup(&proposal_id).await?;
}
```

---

## Configuration Issues

### Issue 12: Configuration Not Applied

**Symptom**: Configuration changes don't take effect

**Possible Causes**:

1. Configuration loaded before changes
2. Configuration cached
3. Wrong configuration file

**Solutions**:

```rust
// 1. Reload configuration
let config = LearningSystemConfigLoader::from_file("learning-config.yaml")?;
let api = LearningSystemAPI::new(config, ...)?;

// 2. Clear configuration cache
api.clear_config_cache().await?;

// 3. Verify configuration is applied
println!("Current configuration:");
println!("  Min Confidence: {}", api.get_config().min_confidence);
println!("  Min Frequency: {}", api.get_config().min_frequency);

// 4. Check configuration file path
let config_path = std::env::var("LEARNING_CONFIG_PATH")
    .unwrap_or_else(|_| "learning-config.yaml".to_string());
println!("Configuration file: {}", config_path);

if !std::path::Path::new(&config_path).exists() {
    println!("Configuration file not found!");
}
```

---

## Getting Help

If you encounter issues not covered in this guide:

1. **Check logs**: Enable debug logging and review logs
2. **Review examples**: See [Usage Examples](./m3-learning-system-examples.md)
3. **Check API docs**: See [API Documentation](./m3-learning-system-api.md)
4. **Contact support**: Reach out to the development team

### Enable Debug Logging

```rust
use env_logger::Env;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("debug"))
        .init();

    // Your code here
}
```

### Collect Diagnostic Information

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let api = LearningSystemAPI::new(...)?;

    // Collect diagnostics
    let diagnostics = api.collect_diagnostics().await?;
    
    println!("=== Diagnostics ===");
    println!("Patterns: {}", diagnostics.pattern_count);
    println!("Proposals: {}", diagnostics.proposal_count);
    println!("Audit Entries: {}", diagnostics.audit_entry_count);
    println!("Memory Usage: {} MB", diagnostics.memory_usage_mb);
    println!("Last Extraction: {}", diagnostics.last_extraction_time);

    // Save diagnostics
    std::fs::write("diagnostics.json", serde_json::to_string_pretty(&diagnostics)?)?;

    Ok(())
}
```

