# RiceGrep Index Size Investigation Report

**Date:** December 23, 2025  
**Project:** ricegrep (ricecoder parent)  
**Issue:** Index built is too small in size; unclear if recursive indexing is working correctly

---

## Executive Summary

The ricegrep indexing system **IS correctly doing recursive file discovery** via `WalkDir`, but the **small index size is likely caused by one or more of these factors:**

1. **Language filtering** - Files with unsupported languages are skipped
2. **10MB file size limit** - Large files silently excluded
3. **Exclude patterns** - Misconfigured or too broad patterns
4. **File access errors** - Permission denied on some files
5. **Lack of .gitignore integration** - May try to index too many irrelevant files

---

## Architecture Overview

### Index Building Pipeline (Complete Flow)

```
User calls → AdminToolset (admin.rs)
    ↓
ChunkProducer (chunking/chunker.rs)
    ↓
RepositoryScanner.scan() (chunking/repository.rs:67)
    ├─ WalkDir::new() [RECURSIVE - correct!]
    ├─ Filter: only files (is_file())
    ├─ Filter: exclude patterns (should_exclude)
    ├─ Filter: include patterns (matches_includes)
    └─ Returns Vec<FileEntry>
    ↓
ChunkProducer.chunk_stream() (chunking/chunker.rs:92)
    ├─ For each FileEntry:
    │  ├─ Check file size < 10MB ❌
    │  ├─ Read file content
    │  ├─ Detect language ❌
    │  ├─ Parse with tree-sitter
    │  ├─ Extract semantic units
    │  └─ Yield Chunk objects
    ↓
LexicalIngestPipeline (lexical/pipeline.rs:82)
    ├─ Stream chunks from producer
    ├─ Batch chunks (256 per batch)
    ├─ Track files_indexed
    └─ Write to Tantivy index (lexical/indexer.rs)
    ↓
Bm25IndexWriter.add_chunk() (lexical/indexer.rs:81)
    └─ Store in BM25 index with metadata

Watch mechanism (bin/mcp/mod.rs:221) monitors changes
```

---

## Critical Code Locations

### 1. File Discovery (CORRECT ✅)
**File:** `chunking/repository.rs:67-93`

```rust
pub fn scan(&self, source: &RepositorySource) -> ChunkingResult<Vec<FileEntry>> {
    let walker = WalkDir::new(&source.root).follow_links(self.config.follow_symlinks);
    // ✅ Recursive - WalkDir traverses all directories
    // ✅ Filters files only
    // ✅ Respects exclude patterns if configured
    // ❌ NO .gitignore integration
}
```

**Assessment:** Recursive traversal is implemented correctly.

### 2. File Size Filter (POTENTIAL ISSUE ⚠️)
**File:** `chunking/chunker.rs:22 & 105-108`

```rust
const DEFAULT_MAX_FILE_SIZE_BYTES: u64 = 10 * 1024 * 1024; // 10MB

// In chunk_stream():
if entry.size > config.max_file_size_bytes {
    warn!(path = ?entry.path, size = entry.size, "Skipping oversized file");
    continue;  // ❌ SILENTLY SKIPPED
}
```

**Impact:** Any file larger than 10MB is excluded from indexing. This may significantly reduce index size if you have large files.

### 3. Language Detection Filter (LIKELY CULPRIT 🔴)
**File:** `chunking/chunker.rs:114-123`

```rust
let language = match detector.detect(&entry.path, &content) {
    Some(lang) => lang,
    None => {
        debug!(path = ?entry.path, "Unsupported language, using fallback chunking");
        // Falls back to line-based chunking for PlainText
        for chunk in self.line_based_chunks(...) {
            yield chunk;
        }
        continue;
    }
};
```

**Assessment:** Unsupported languages fall back to line-based chunking, not filtered. But if parser fails, might affect chunking.

### 4. Configuration (CRITICAL ⚠️)
**File:** `chunking/repository.rs:30-45`

```rust
pub struct RepositoryScannerConfig {
    pub include_patterns: Vec<Pattern>,  // ← Default: empty Vec!
    pub exclude_patterns: Vec<Pattern>,  // ← Default: empty Vec!
    pub follow_symlinks: bool,           // false
}

impl Default for RepositoryScannerConfig {
    fn default() -> Self {
        Self {
            include_patterns: Vec::new(),  // ❌ EMPTY = include all
            exclude_patterns: Vec::new(),  // ❌ EMPTY = exclude nothing
            follow_symlinks: false,
        }
    }
}
```

**Problem:** 
- **Empty include_patterns** = should match all files (correct)
- **Empty exclude_patterns** = should exclude nothing
- But is `matches_includes()` configured correctly?

**File:** `chunking/repository.rs:102-110`

```rust
fn matches_includes(&self, path: &Path) -> bool {
    if self.config.include_patterns.is_empty() {
        return true;  // ✅ Correct: if no patterns, include all
    }
    self.config
        .include_patterns
        .iter()
        .any(|pattern| path.to_str().map(|p| pattern.matches(p)).unwrap_or(false))
}
```

**Assessment:** Logic is correct IF patterns are configured correctly.

### 5. Pipeline Statistics (KEY DATA)
**File:** `lexical/pipeline.rs:82-167`

```rust
pub async fn ingest_repository_inner(
    &self,
    source: RepositorySource,
    writer: &mut Bm25IndexWriter,
    metadata_writer: Option<&mut MetadataWriter>,
) -> LexicalResult<LexicalIngestStats> {
    let mut stats = LexicalIngestStats::new();
    let stream = self.chunk_producer.chunk_stream(source)?;
    
    while let Some(chunk_result) = stream.next().await {
        match chunk_result {
            Ok(chunk) => {
                stats.files_indexed += 1;
                stats.chunks_indexed += 1;  // ← Track these!
                // ...
            }
            Err(err) => {
                stats.errors += 1;  // ← Errors here!
                warn!(%err, "Skipping chunk due to chunking error");
            }
        }
    }
    
    info!(
        chunks = stats.chunks_indexed,
        files = stats.files_indexed,
        errors = stats.errors,
        elapsed_ms = stats.duration.as_millis(),
        "Completed lexical ingestion"
    );
    
    Ok(stats)
}
```

**Key:** The pipeline logs the number of files and chunks indexed. Use this data to diagnose.

---

## Root Cause Analysis

### Hypothesis 1: File Size Limit (Probability: MEDIUM 🟡)

If indexing a codebase with large files (>10MB):
- Generated code files
- Large data files
- Minified JavaScript/CSS

**Check:**
```bash
find . -type f -size +10M | head -20
```

If results show significant files, this is a major contributor.

### Hypothesis 2: Language Detection (Probability: LOW 🟢)

Unsupported file types are indexed with fallback chunking:
- Binary files → skipped by async read
- Media files → text read fails
- Compiled files → language detection returns None → fallback used

**Check:** Look for errors in logs:
```bash
RUST_LOG=debug ricegrep watch . 2>&1 | grep -i "unsupported\|fallback"
```

### Hypothesis 3: Configuration Patterns (Probability: HIGH 🔴)

If `RepositoryScannerConfig` is initialized with broad exclude patterns:
- `node_modules/**`
- `target/**`
- `dist/**`
- `.git/**`
- `**/*.{lock,log}`

These would significantly reduce files indexed.

**Check:** Find where RepositoryScanner is created:
```bash
grep -r "RepositoryScannerConfig\|RepositoryScanner::new\|RepositoryScanner::default" \
  projects/ricecoder/crates/ricegrep/src/bin/mcp/
```

### Hypothesis 4: NO .gitignore Integration (Probability: MEDIUM 🟡)

The `ignore` crate is NOT imported:
- Files matching `.gitignore` are NOT automatically excluded
- This means:
  - `node_modules/` gets indexed (should be excluded)
  - `target/` gets indexed (should be excluded)
  - All dependencies get indexed

**Check:** Search for `gitignore`, `ignore::`, or `.ignore` files:
```bash
grep -r "gitignore\|ignore::" projects/ricecoder/crates/ricegrep/src/
```

### Hypothesis 5: File Access Errors (Probability: LOW 🟢)

WalkDir skips files it can't read:
- Permission denied on symlinks
- Files deleted during scan
- Network mounted files timing out

**Check:** Look for errors in logs:
```bash
RUST_LOG=debug ricegrep watch . 2>&1 | grep -i "error\|permission\|denied"
```

---

## Diagnostic Checklist

Run these commands to diagnose:

### 1. Check Directory Size vs Index Size

```bash
# Get directory size (excluding .git)
du -sh . --exclude=.git --exclude=target

# Get index size
du -sh .ricegrep/
ls -lh .ricegrep/metadata.bin
```

**Expected:**
- Directory size: 1-100 GB
- Index size: 1-20% of directory size

### 2. Check File Counts

```bash
# Count all files
find . -type f ! -path './.git/*' ! -path './target/*' | wc -l

# Count files > 10MB
find . -type f -size +10M | wc -l

# Count by language
find . -name "*.rs" | wc -l
find . -name "*.ts" | wc -l
find . -name "*.js" | wc -l
find . -name "*.py" | wc -l
```

### 3. Check Index Build Logs

```bash
# Run with debug logging
RUST_LOG=debug,ricegrep=debug ricegrep build .

# Look for:
# - "Completed lexical ingestion" with file/chunk counts
# - "Skipping oversized file"
# - "Unsupported language"
# - Errors in chunking
```

### 4. Verify Recursive Traversal

Create a test directory:
```bash
mkdir -p test_index/src/a/b/c/d/e
echo "let x = 1;" > test_index/src/a/b/c/d/e/test.rs
echo "fn main() {}" > test_index/src/main.rs

RUST_LOG=debug ricegrep build test_index

# Check if both files are indexed
```

### 5. Check for Large Files Being Skipped

```bash
# Search logs for skipped files
RUST_LOG=warn ricegrep build . 2>&1 | grep -i "skipping oversized"
```

### 6. Check Configuration

Find the AdminToolset initialization:
```bash
grep -n "RepositoryScannerConfig\|include_patterns\|exclude_patterns" \
  projects/ricecoder/crates/ricegrep/src/admin.rs
```

---

## Recommended Fixes

### Fix 1: Integrate .gitignore (HIGH PRIORITY)

**Current:** No .gitignore support  
**Impact:** Index contains irrelevant files (node_modules, target, etc.)  
**Solution:** Use the `ignore` crate

**Implementation:**
```rust
// In chunking/repository.rs
use ignore::WalkBuilder;

pub fn scan(&self, source: &RepositorySource) -> ChunkingResult<Vec<FileEntry>> {
    let walker = WalkBuilder::new(&source.root)
        .hidden(false)  // .ignore files
        .git_ignore(true)  // respect .gitignore
        .git_global(true)
        .standard_filters(true)
        .build();
    
    // ... rest of implementation
}
```

### Fix 2: Make File Size Limit Configurable

**Current:** Hardcoded 10MB limit  
**Impact:** Can't index large files without code change  
**Solution:** Add to ChunkingConfig

```rust
pub struct ChunkingConfig {
    // ...
    pub max_file_size_bytes: u64,  // Make configurable
}
```

### Fix 3: Add Incremental Watch Updates

**Current:** Watch reloads entire index  
**Impact:** Slow for large repositories  
**Solution:** Implement delta indexing in `process_tracked_changes()`

### Fix 4: Add Index Statistics Endpoint

**Current:** Hard to diagnose index size  
**Impact:** Can't understand why index is small  
**Solution:** Add metrics:
```rust
pub struct IndexMetrics {
    pub total_files_found: usize,
    pub files_indexed: usize,
    pub files_skipped: usize,
    pub total_chunks: usize,
    pub index_size_bytes: u64,
    pub skip_reasons: HashMap<String, usize>,  // "oversized", "unsupported", etc.
}
```

---

## Next Steps

1. **Run diagnostic commands** above and collect data
2. **Check logs** for "Completed lexical ingestion" message
3. **Count files** vs indexed files to find discrepancy
4. **Identify skip reason** (file size, language, patterns, etc.)
5. **Implement appropriate fix** from recommendations above

---

## Files to Investigate

1. **File Discovery:** `projects/ricecoder/crates/ricegrep/src/chunking/repository.rs`
2. **Chunking/Filtering:** `projects/ricecoder/crates/ricegrep/src/chunking/chunker.rs`
3. **Pipeline:** `projects/ricecoder/crates/ricegrep/src/lexical/pipeline.rs`
4. **Watch Logic:** `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:221+`
5. **Admin Config:** `projects/ricecoder/crates/ricegrep/src/admin.rs`

---

## Conclusion

**The recursive file discovery is working correctly**, but the small index size is likely due to:

1. **High probability:** Exclude patterns filtering out significant portions of the directory
2. **High probability:** File size limit (10MB) excluding large files
3. **Medium probability:** Missing .gitignore integration causing attempted indexing of ignored files
4. **Low probability:** Language detection issues or file access errors

**Next action:** Run the diagnostic checklist above to identify which factor is the main contributor to the small index size.
