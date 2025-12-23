# RiceGrep Indexing System - Flow Diagrams

## 1. High-Level Indexing Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                          USER COMMAND LAYER                         │
│                                                                      │
│  ricegrep index build           ricegrep mcp                        │
│  ricegrep search <pattern>      ricegrep watch                      │
└─────────────────────┬───────────────────────────┬────────────────────┘
                      │                           │
                      v                           v
        ┌──────────────────────┐      ┌──────────────────────┐
        │   CLI Entry Points   │      │   MCP Entry Point    │
        │  (bin/ricegrep.rs)   │      │  (bin/mcp/mod.rs)    │
        │ - run_index()        │      │ - Start MCP server   │
        │ - ensure_local_..()  │      │ - Auto watch mode    │
        └──────────┬───────────┘      └────────┬─────────────┘
                   │                           │
                   └───────────┬────────────────┘
                               v
                  ┌────────────────────────┐
                  │  AdminToolset::        │
                  │  reindex_repository    │
                  │  (_with_metadata)      │
                  │  (admin.rs:107-158)    │
                  └────────────┬───────────┘
                               │
                               v
              ┌────────────────────────────────┐
              │  LexicalIngestPipeline::       │
              │  ingest_repository            │
              │  (_with_metadata)             │
              │  (lexical/pipeline.rs:82-98)  │
              └────────────┬───────────────────┘
                           │
          ┌────────────────┴─────────────────┐
          v                                  v
    ┌──────────────────┐           ┌────────────────────┐
    │ Bm25IndexBuilder │           │  MetadataWriter    │
    │ ::create()       │           │  ::new()           │
    │ (lexical/        │           │  (metadata/mod.rs) │
    │  indexer.rs:27)  │           └────────────────────┘
    └────────┬─────────┘
             │
             v
    ┌────────────────────┐
    │ Bm25IndexWriter    │
    │ ::create()         │
    │ (lexical/          │
    │  indexer.rs:59)    │
    └────────┬───────────┘
             │
             v
    ┌──────────────────────────────────┐
    │ ChunkProducer::chunk_stream()     │
    │ (chunking/chunker.rs:92-159)     │
    │                                  │
    │ Returns: Stream<Result<Chunk>>   │
    └────────────┬─────────────────────┘
                 │
                 v
    ┌──────────────────────────────────┐
    │ FILE DISCOVERY & PROCESSING      │
    │ (see diagram 2 below)            │
    └────────────┬─────────────────────┘
                 │
                 v
    ┌──────────────────────────────────┐
    │ Bm25IndexWriter::add_chunk()     │
    │ Index accumulation & flush       │
    │ (lexical/indexer.rs:81-96)       │
    └────────────┬─────────────────────┘
                 │
                 v
    ┌──────────────────────────────────┐
    │ Bm25IndexWriter::commit()        │
    │ Write to disk & return handle    │
    │ (lexical/indexer.rs:98-111)      │
    └──────────────────────────────────┘
```

---

## 2. File Discovery & Traversal Flow

```
┌──────────────────────────────────────────────────────────┐
│  ChunkProducer::chunk_stream()                           │
│  (chunking/chunker.rs:92)                                │
└─────────────────┬────────────────────────────────────────┘
                  │
                  v
        ┌─────────────────────────┐
        │ RepositoryScanner::scan │
        │ (chunking/              │
        │  repository.rs:67-93)   │
        └─────────────┬───────────┘
                      │
                      v
        ┌──────────────────────────────┐
        │ WalkDir::new()               │
        │ .follow_links(false)         │
        │ [from walkdir crate]         │
        └─────────────┬────────────────┘
                      │
                      v  (for each entry in walker)
        ┌──────────────────────────────┐
        │ entry.file_type().is_file()? │
        │ (skip directories)           │
        └─────┬────────────────────┬───┘
              │ YES               │ NO
              v                   v (skip)
        ┌──────────────────────────────┐
        │ should_exclude(path)?        │
        │ (check exclude_patterns)     │
        │ (chunking/repository.rs:95)  │
        └─────┬────────────────────┬───┘
              │ YES               │ NO
              v (skip)            v
        ┌──────────────────────────────┐
        │ matches_includes(path)?      │
        │ (check include_patterns)     │
        │ (chunking/repository.rs:102) │
        └─────┬────────────────────┬───┘
              │ NO               │ YES
              v (skip)            v
        ┌──────────────────────────────┐
        │ Get file size                │
        │ entry.metadata().len()       │
        └─────────────┬────────────────┘
                      │
                      v
        ┌──────────────────────────────────┐
        │ Return FileEntry                 │
        │ { path, size }                   │
        │ to ChunkProducer                 │
        └──────────────┬───────────────────┘
                       │
    (All FileEntry objects collected into Vec)
                       │
                       v
        ┌──────────────────────────────────┐
        │ For each FileEntry:              │
        │   size > 10MB?                   │
        │   (chunker.rs:105-107)           │
        └─────┬────────────────────┬───────┘
              │ YES               │ NO
              v (warn & skip)     v
        ┌──────────────────────────────────┐
        │ fs::read_to_string(path)         │
        │ (chunker.rs:110)                 │
        └─────┬────────────────────┬───────┘
              │ OK                │ ERR
              v                   v (skip & log)
        ┌──────────────────────────────────┐
        │ Detect language                  │
        │ (chunking/language.rs:72-92)     │
        │ - Extension lookup               │
        │ - Shebang fallback               │
        │ - PlainText default              │
        └─────────────┬────────────────────┘
                      │
                      v
        ┌──────────────────────────────────┐
        │ Supported language?              │
        │ & parsing available?             │
        └─────┬────────────────────┬───────┘
              │ YES               │ NO
              v                   v
    ┌──────────────────┐ ┌─────────────────────┐
    │ Semantic Chunking│ │ Line-Based Chunking │
    │ via tree-sitter  │ │ (chunker.rs:161)    │
    │ (chunker.rs:     │ │                     │
    │  125-148)        │ │ Split by tokens:    │
    │                  │ │ max 512 per chunk   │
    │ Collect semantic │ │ with 50 overlap     │
    │ units (functions,│ └─────────────────────┘
    │ classes, etc.)   │
    └────────┬─────────┘
             │
             v
    ┌──────────────────────────────────┐
    │ For each chunk:                  │
    │ build_chunk()                    │
    │ (chunker.rs:231-276)             │
    │                                  │
    │ Extract identifiers              │
    │ Compute checksum (SHA256)        │
    │ Count tokens                     │
    └────────┬─────────────────────────┘
             │
             v
    ┌──────────────────────────────────┐
    │ Yield Chunk to stream            │
    │ ↓                                │
    │ Chunk {                          │
    │   id, language, file_path,       │
    │   start_line, end_line,          │
    │   text, identifiers,             │
    │   metadata { ... }               │
    │ }                                │
    └──────────────────────────────────┘
```

---

## 3. Watch & Incremental Update Flow

```
┌─────────────────────────────────────────────────────────────┐
│  run_watch_with_shutdown()                                  │
│  (bin/mcp/mod.rs:221-297)                                   │
└─────────────┬───────────────────────────────────────────────┘
              │
              v
    ┌──────────────────────────────────┐
    │ Create file watcher              │
    │ notify::recommended_watcher()    │
    │ (mcp/mod.rs:228)                 │
    └────────────┬─────────────────────┘
                 │
                 v
    ┌────────────────────────────────────┐
    │ watcher.watch(path,                │
    │   Recursive::Mode)                 │
    │ (mcp/mod.rs:230-234)               │
    └────────────┬──────────────────────┘
                 │
                 v
    ┌────────────────────────────────────┐
    │ Main Watch Loop (mcp/mod.rs:243)   │
    │ timeout: 100ms per cycle           │
    │ batch_interval: 1 sec              │
    └────────┬──────────────┬────────────┘
             │              │
      ┌──────v──────┐  ┌────v────────────────┐
      │ File Event  │  │ Timeout/Batch Check │
      │ Received?   │  │ (mcp/mod.rs:282-287)│
      │ (mcp/mod.rs:│  └────┬────────────────┘
      │  262-264)   │       │
      └──────┬──────┘  ┌────v─────────────────────┐
             │         │ last_batch.elapsed() >=  │
             v         │ batch_interval?          │
    ┌──────────────────┤ AND has_changes()?       │
    │handle_watch_     │ (mcp/mod.rs:284)        │
    │event()           └────┬────────────┬────────┘
    │(mcp/mod.rs:300)       │ YES        │ NO
    │                       v            v (continue)
    │ CREATE -> record      ┌──────────────────┐
    │ MODIFY -> record      │ process_tracked_ │
    │ REMOVE -> record      │ changes()        │
    │ (mcp/mod.rs:304-325)  │ (mcp/mod.rs:338) │
    │                       └────────┬─────────┘
    │                                │
    │                                v
    │                       ┌──────────────────┐
    │                       │ change_count >   │
    │                       │ 100?             │
    │                       │ (mcp/mod.rs:399) │
    │                       └────┬──────────┬──┘
    │                            │ YES      │ NO
    │                            v          v
    │                     ┌────────────────────┐
    │                     │ Full Re-Index      │
    │                     │ (performs same     │
    │                     │ operation for both)│
    │                     │ (mcp/mod.rs:411,  │
    │                     │ 440)               │
    └────────┬────────────┴────────────────────┘
             │                │
             │ update_index_  │
             │ for_changes()  │
             │ (mcp/mod.rs:387-461)
             │                │
             v                v
    ┌──────────────────────────────────┐
    │ AdminToolset::                   │
    │ reindex_repository_with_metadata │
    │ (admin.rs:130)                   │
    │                                  │
    │ [Same pipeline as diagram 1]     │
    └────────────┬─────────────────────┘
                 │
                 v
    ┌──────────────────────────────────┐
    │ Success/Failure Handling         │
    │ (mcp/mod.rs:440-459)             │
    │                                  │
    │ ✓ Log success: "Index updated"   │
    │ ✗ Log error: "Index update failed"
    │ ✗ Continue watching (don't stop) │
    └────────────┬─────────────────────┘
                 │
                 v
    ┌──────────────────────────────────┐
    │ Reset batch timer                │
    │ last_batch = Instant::now()      │
    │ (mcp/mod.rs:286)                 │
    └────────────┬─────────────────────┘
                 │
                 v
    ┌──────────────────────────────────┐
    │ Loop back to top                 │
    │ (mcp/mod.rs:243)                 │
    │                                  │
    │ Check for shutdown signal        │
    │ (mcp/mod.rs:245-259)             │
    └──────────────────────────────────┘
```

---

## 4. Search & Filtering Flow

```
┌─────────────────────────────────────────────────────────┐
│  Search Request (api call or CLI)                       │
│  Pattern: <query string>                                │
│  Filters: { repository_id?, language?, file_pattern? }  │
└────────────────┬────────────────────────────────────────┘
                 │
                 v
    ┌────────────────────────────────────┐
    │ LexicalSearcher::search_with_      │
    │ filters()                          │
    │ (lexical/searcher.rs:41-46)        │
    └────────────┬───────────────────────┘
                 │
                 v
    ┌────────────────────────────────────┐
    │ Create Tantivy QueryParser         │
    │ (searcher.rs:49-56)                │
    │                                    │
    │ Fields: identifier, comment, code  │
    │ Boosts: 3.0, 2.0, 1.0 respectively│
    └────────────┬───────────────────────┘
                 │
                 v
    ┌────────────────────────────────────┐
    │ Parse query string                 │
    │ QueryParser::parse_query()         │
    │ (searcher.rs:62)                   │
    └────────┬────────────────────────────┘
             │
             v (parsed query)
    ┌────────────────────────────────────┐
    │ Execute BM25 search                │
    │ searcher.search(query,             │
    │   TopDocs::with_limit(limit))      │
    │ (searcher.rs:63)                   │
    └────────┬────────────────────────────┘
             │
             v (top docs with scores)
    ┌────────────────────────────────────┐
    │ For each top document:             │
    │ (searcher.rs:65-88)                │
    │                                    │
    │ Extract fields:                    │
    │ - chunk_id                         │
    │ - file_path                        │
    │ - language                         │
    │ - repository_id                    │
    └────────┬────────────────────────────┘
             │
             v
    ┌────────────────────────────────────┐
    │ Apply filters                      │
    │ filters.matches(repo_id,           │
    │   language, file_path)             │
    │ (searcher.rs:86)                   │
    └────┬──────────────────────────┬────┘
         │ MATCH                    │ NO MATCH
         v                          v (skip)
    ┌────────────────────────────────────┐
    │ Compute relevance score            │
    │ (BM25 ranking already done)        │
    │                                    │
    │ Build LexicalHit {                 │
    │   chunk_id, file_path,             │
    │   language, repository_id, score   │
    │ }                                  │
    └────────┬────────────────────────────┘
             │
             v
    ┌────────────────────────────────────┐
    │ Return sorted Vec<LexicalHit>      │
    │ (by score, descending)             │
    └────────────────────────────────────┘
```

---

## 5. Index Storage & Persistence

```
┌──────────────────────────────────────┐
│  Repository Root                     │
│  /home/user/myproject/               │
└────────────┬───────────────────────────┘
             │
             ├── .ricecoder/
             │   └── .ricegrep/         ← INDEX LOCATION
             │       │
             │       ├── index/         ← Tantivy Index
             │       │   ├── meta.json  
             │       │   ├── deletable  
             │       │   ├── commit-*   
             │       │   └── segments/
             │       │       ├── _0.compound
             │       │       ├── _0.fieldnorm
             │       │       ├── _0.idx
             │       │       ├── _0.pos
             │       │       ├── _0.term
             │       │       ├── _0.tfpfreq
             │       │       └── ...
             │       │
             │       └── metadata.bin   ← Optional Metadata Store
             │           (binary format with mmap support)
             │
             ├── src/                   ← SOURCE FILES (being indexed)
             ├── lib.rs
             ├── main.rs
             └── ...

TANTIVY INDEX STRUCTURE
=======================

meta.json
├── version: "1.2.3"
├── schema: { field definitions }
├── compat_version: { compatibility info }
└── ...

segments/
├── _0.fieldnorm      ← Field normalization data
├── _0.idx            ← Index with positions
├── _0.pos            ← Position information
├── _0.term           ← Lexicon/term dictionary
├── _0.tfpfreq        ← Term frequency & positions
└── _0.compound       ← Merged segment (optional)

METADATA BINARY FORMAT (metadata.bin)
=====================================

Byte Layout:
┌─────────────────────────────────────┐
│  HEADER (40 bytes)                  │
│                                     │
│  version: u32 (4 bytes)             │
│  reserved: u32 (4 bytes)            │
│  entry_count: u64 (8 bytes)         │
│  string_table_size: u64 (8 bytes)   │
│  entries_offset: u64 (8 bytes)      │
│  checksum: u64 (8 bytes)            │
└─────────────────────────────────────┘
           ↓
┌─────────────────────────────────────┐
│  CHUNK RECORDS                      │
│  (entry_count * 40 bytes)           │
│                                     │
│  For each chunk:                    │
│  ┌─────────────────────────────────┐│
│  │ chunk_id: u64 (8 bytes)         ││
│  │ repository_id: i32 (4 bytes)    ││
│  │ file_path_offset: u32 (4 bytes) ││
│  │ language_offset: u32 (4 bytes)  ││
│  │ start_line: u32 (4 bytes)       ││
│  │ end_line: u32 (4 bytes)         ││
│  │ token_count: u32 (4 bytes)      ││
│  │ checksum: u64 (8 bytes)         ││
│  └─────────────────────────────────┘│
└─────────────────────────────────────┘
           ↓
┌─────────────────────────────────────┐
│  STRING TABLE                       │
│  (string_table_size bytes)          │
│                                     │
│  Null-terminated strings:           │
│  ┌─────────────────────────────────┐│
│  │ /path/to/file.rs\0              ││
│  │ Rust\0                          ││
│  │ /path/to/other.py\0             ││
│  │ Python\0                        ││
│  │ ... (referenced by offsets)     ││
│  └─────────────────────────────────┘│
└─────────────────────────────────────┘

MMAP (Memory Mapping) Access
- metadata.bin is memory-mapped via memmap2 crate
- Allows efficient random access to records
- No full deserialization required
```

---

## 6. Configuration & Override Points

```
┌─────────────────────────────────────┐
│  DEFAULT CONFIGURATIONS             │
│  (Hard-coded in source)             │
└─────────────────────────────────────┘
         ↓

CHUNKING LEVEL
┌─────────────────────────────────────┐
│  ChunkingConfig                     │
│  (chunking/chunker.rs:25-42)        │
│                                     │
│  supported_languages: Vec<...>      │
│    Default: All 9 languages         │
│                                     │
│  max_chunk_tokens: usize            │
│    Default: 512                     │
│                                     │
│  chunk_overlap_tokens: usize        │
│    Default: 50                      │
│                                     │
│  max_file_size_bytes: u64           │
│    Default: 10 MB                   │
└─────────────────────────────────────┘
         ↓

SCANNER LEVEL
┌─────────────────────────────────────┐
│  RepositoryScannerConfig            │
│  (chunking/repository.rs:30-45)     │
│                                     │
│  include_patterns: Vec<Pattern>     │
│    Default: empty (include all)     │
│                                     │
│  exclude_patterns: Vec<Pattern>     │
│    Default: empty (exclude none)    │
│                                     │
│  follow_symlinks: bool              │
│    Default: false                   │
└─────────────────────────────────────┘
         ↓

ADMIN TOOLSET LEVEL
┌─────────────────────────────────────┐
│  AdminToolset                       │
│  (admin.rs:69-105)                  │
│                                     │
│  heap_bytes: usize                  │
│    Default: 50 MB (Tantivy writer)  │
│                                     │
│  batch_size: usize                  │
│    Default: 256 chunks              │
│                                     │
│  progress_interval: usize           │
│    Default: 1000 chunks             │
│                                     │
│  BUILDER METHODS:                   │
│  .with_heap_bytes(size)             │
│  .with_batch_size(size)             │
│  .with_progress_interval(count)     │
└─────────────────────────────────────┘
         ↓

WATCH LEVEL
┌─────────────────────────────────────┐
│  Watch Parameters                   │
│  (bin/mcp/mod.rs)                   │
│                                     │
│  recv_timeout: Duration             │
│    Default: 100 ms                  │
│                                     │
│  batch_interval: Duration           │
│    Default: 1 sec                   │
│                                     │
│  MCP_AUTO_WATCH_DELAY_SECS: u64     │
│    Default: 5 sec                   │
│                                     │
│  change_threshold: usize            │
│    Default: 100 files               │
│    If > 100: full re-index          │
│    If < 100: still full re-index    │
└─────────────────────────────────────┘


CONFIGURATION USAGE PATH
========================

User Config (if any)
    ↓ (not found, use defaults)
    ↓
ChunkingConfig::default()
    ↓
RepositoryScannerConfig::default()
    ↓
ChunkProducerBuilder::config()
    ↓
AdminToolset::with_*() methods
    ↓
RuntimeConfig
    ↓
Actual Indexing

NOTE: No TOML/YAML configuration file support observed.
All configuration is programmatic (code + builder methods).
```

---

## 7. Error Handling & Recovery

```
┌──────────────────────────────────────┐
│  POTENTIAL ERROR POINTS              │
└──────────────────────────────────────┘

FILE DISCOVERY ERRORS
│
├─ Permission Denied
│  └─ Location: repository.rs:71 (entry?)
│     Action: Skip file, log error
│
├─ Invalid UTF-8 in Path
│  └─ Location: repository.rs:99 (path.to_str())
│     Action: Skip file (unwrap_or(false))
│
└─ Filesystem Error (disconnected, etc.)
   └─ Location: repository.rs:85 (metadata()?)
      Action: Return error to caller

FILE READING ERRORS
│
├─ File Not Found
│  └─ Location: chunker.rs:110 (fs::read_to_string)
│     Action: Skip file, log error
│
├─ Permission Denied
│  └─ Location: chunker.rs:110
│     Action: Skip file, log error
│
└─ Not UTF-8
   └─ Location: chunker.rs:110
      Action: Skip file, log error

FILE SIZE ERRORS
│
├─ Exceeds 10 MB
│  └─ Location: chunker.rs:105-107
│     Action: Log warning, skip file
│     Message: "Skipping oversized file"
│
└─ Zero bytes
   └─ Handled: File chunked normally

PARSING ERRORS
│
├─ Syntax Error
│  └─ Location: chunker.rs:125-148
│     Action: Fall back to line-based chunking
│
├─ Unsupported Language
│  └─ Location: language.rs:90
│     Action: Use PlainText + line-based chunking
│
└─ Parser Pool Exhaustion
   └─ Handled: Sequential processing (no parallelism issue)

INDEXING ERRORS
│
├─ Tantivy Write Error
│  └─ Location: indexer.rs:92 (add_document)
│     Action: Return error, fail build
│
├─ Commit Error
│  └─ Location: indexer.rs:100 (commit)
│     Action: Return error, index invalid
│
└─ Metadata Write Error
   └─ Location: pipeline.rs:123 (metadata_writer.add_chunk)
      Action: Log error, continue indexing

WATCH ERRORS
│
├─ Watcher Creation Failed
│  └─ Location: mcp/mod.rs:228
│     Action: Return error, exit watch mode
│
├─ Watch Path Error
│  └─ Location: mcp/mod.rs:230-233
│     Action: Return error, exit watch mode
│
├─ Index Update Failed
│  └─ Location: mcp/mod.rs:360
│     Action: Log error, continue watching
│     Note: Does NOT stop watch mode
│
└─ Channel Disconnected
   └─ Location: mcp/mod.rs:289-291
      Action: Break loop, exit watch mode

SEARCH ERRORS
│
├─ Index Not Found
│  └─ Location: searcher.rs:48 (searcher())
│     Action: Return error, suggest rebuild
│
├─ Query Parse Error
│  └─ Location: searcher.rs:62
│     Action: Return error, invalid query syntax
│
└─ Filter Match Error
   └─ Location: searcher.rs:86
      Action: Skip document (shouldn't happen)

RECOVERY STRATEGIES
===================

Level 1: File-Level
  - Skip problematic file
  - Continue with next file
  - Log for debugging

Level 2: Phase-Level
  - Fall back to line-based chunking
  - Continue with next file

Level 3: Operation-Level
  - Re-index entire repository
  - Used in watch mode on threshold
  - Used on initial index rebuild

Level 4: Session-Level
  - Retry with different configuration
  - Clear index and start fresh
  - Exit with error (watch mode)

NO AUTO-RECOVERY IMPLEMENTED FOR:
- Corrupted index files (manual clear needed)
- Metadata store checksum failures
- Tantivy write failures

RETRY LOGIC
===========
- Chunking: No retry on file read errors
- Watch: No retry on failed updates (continues watching)
- Indexing: No retry on Tantivy commit failures
```

---

## Document Summary

This document provides visual flow diagrams for:

1. **Architecture**: High-level component interactions
2. **File Discovery**: Detailed recursive traversal with filtering
3. **Watch Mechanism**: Event handling and batch processing
4. **Search**: Query execution and filtering
5. **Storage**: Index structure and metadata format
6. **Configuration**: Override points and defaults
7. **Error Handling**: Failure points and recovery strategies

All line numbers reference:
`projects/ricecoder/crates/ricegrep/src/` + relative path

Generated: December 23, 2025
