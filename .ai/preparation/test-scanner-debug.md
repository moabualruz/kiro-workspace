# Debug: Testing RepositoryScanner

## Question: Is the scanner finding ANY files?

The index size is 16-32 KB, which suggests either:
1. No files are being found by the scanner
2. Only a few files are being found
3. Files are being filtered somewhere

## How to Debug

### Option 1: Add debug logging to the chunker

**File:** `projects/ricecoder/crates/ricegrep/src/chunking/chunker.rs`

Add after line 96:
```rust
let entries = self.scanner.scan(&source)?;
eprintln!("🔍 DEBUG: scanner.scan() returned {} file entries", entries.len());
for entry in &entries {
    eprintln!("  - {}", entry.path.display());
}
```

### Option 2: Add debug logging to the pipeline

**File:** `projects/ricecoder/crates/ricegrep/src/lexical/pipeline.rs`

Add at line 108 after getting the stream:
```rust
let stream = self.chunk_producer.chunk_stream(source.clone())?;
eprintln!("🔍 DEBUG: chunk_stream created for {}", source.root.display());
```

And add tracking:
```rust
eprintln!("  Total files indexed: {}", stats.files_indexed);
eprintln!("  Total chunks created: {}", stats.chunks_indexed);
```

### Option 3: Check what path is being passed

**File:** `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`

At line 951 (Index::Build), add:
```rust
let root = resolve_repo_root(&paths.paths)?;
eprintln!("🔍 DEBUG: Indexing root path: {}", root.display());
eprintln!("  Exists: {}", root.exists());
eprintln!("  Is dir: {}", root.is_dir());
if root.is_dir() {
    match std::fs::read_dir(&root) {
        Ok(entries) => {
            let count = entries.count();
            eprintln!("  Dir contains {} entries", count);
        }
        Err(e) => eprintln!("  Error reading dir: {}", e),
    }
}
```

## Key Questions to Answer

1. **How many file entries does `RepositoryScanner::scan()` return?**
   - If 0: Scanner isn't finding files (problem in WalkDir or path resolution)
   - If > 0: Check next question

2. **How many chunks are actually created?**
   - Check the output of `ricegrep index build .` or `ricegrep index status`
   - Look for "Indexed X files (Y chunks)"

3. **What path is being passed to the scanner?**
   - Is it an empty path?
   - Is it a file instead of directory?
   - Does it actually exist?

## Expected Behavior

For the ricegrep crate itself (projects/ricecoder/crates/ricegrep/):
- Files found: ~50+ Rust source files
- Chunks created: Likely 1000+
- Index size: >1MB (not 16-32 KB!)

## Hypotheses

### Hypothesis A: Empty/Wrong Path
The path being passed is empty, nonexistent, or points to a file not a directory.

### Hypothesis B: All Files Filtered at Chunking Stage  
The scanner finds files, but they're all filtered before chunking (e.g., all are binary, all fail to read, etc.)

### Hypothesis C: Parser/Language Detection Issue
Files are found but none of them create chunks because:
- Unsupported languages (but fallback should handle this)
- Parser failures
- All files are binary

### Hypothesis D: MetadataStore Issue
Files are indexed correctly but metadata storage is broken, making the index appear empty

## Next Steps

1. Run one of the debug modifications above
2. Run `ricegrep index build .` and capture output
3. Check what numbers are reported
4. Share the findings to confirm root cause
