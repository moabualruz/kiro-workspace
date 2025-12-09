# Image Support - Design

**Status**: DESIGN COMPLETE

**Date**: December 9, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-images/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-images/tests/`
- ✅ Configuration: `projects/ricecoder/config/images.yaml`
- ✅ Documentation: `projects/ricecoder.wiki/Image-Support.md`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Image Support provides drag-and-drop image support with analysis, caching, and terminal display. It integrates with existing ricecoder crates to provide a seamless image experience.

**Key Capabilities**:

- Drag-and-drop image detection and handling
- Multi-format support (PNG, JPG, GIF, WebP)
- AI provider integration for image analysis
- Smart caching with LRU eviction and TTL
- Terminal display with ASCII fallback
- Sequential multi-image analysis
- Automatic large image optimization

**Architecture**: See [RiceCoder Architecture Analysis](../../projects/ricecoder/.kiro/RICECODER_ARCHITECTURE_ANALYSIS.md)

**New Crate**: `ricecoder-images` - Centralized image handling

---

## Design Decisions and Rationale

**1. Centralized ricecoder-images Crate**

- **Decision**: Create new crate instead of embedding in ricecoder-tui
- **Rationale**: Separation of concerns; image handling is complex enough to warrant its own module. Enables reuse by other crates and easier testing.

**2. SHA256-Based Cache Keys**

- **Decision**: Use SHA256 hash of image file as cache key
- **Rationale**: Deterministic, collision-resistant, enables fast lookup. Same image always produces same hash regardless of path.

**3. Sequential Image Analysis**

- **Decision**: Analyze multiple images one at a time, not in parallel
- **Rationale**: Respects provider rate limits and token budgets. Simpler error handling. Predictable behavior for users.

**4. Automatic Image Optimization**

- **Decision**: Automatically optimize images >10 MB before sending to provider
- **Rationale**: Prevents provider errors and timeouts. Reduces token usage. Transparent to user.

**5. LRU Cache Eviction**

- **Decision**: Use Least Recently Used strategy when cache exceeds 100 MB
- **Rationale**: Balances cache hit rate with storage usage. Removes stale entries first. Standard approach for bounded caches.

**6. 24-Hour TTL**

- **Decision**: Cache entries expire after 24 hours
- **Rationale**: Balances freshness with cache efficiency. Allows reanalysis if image content changes. Aligns with typical session durations.

**7. ASCII Placeholder Fallback**

- **Decision**: Show ASCII art placeholder instead of failing on unsupported terminals
- **Rationale**: Graceful degradation. Users still see that an image was included. Better UX than error or blank space.

**8. Configuration-Driven Formats**

- **Decision**: Supported formats defined in configuration, not hardcoded
- **Rationale**: Enables future format additions without code changes. Allows per-project customization.

---

## Architecture

### Image Processing Flow

```
User Input (Drag-and-Drop)
    ↓
ricecoder-tui (Event Detection via crossterm)
    ↓ (Requirement 1.1)
ricecoder-images (ImageHandler)
    ├─ Read file (ricecoder-files) [Req 1.2]
    ├─ Validate format [Req 1.3, 4.1-4.5]
    ├─ Sanitize file path [Security]
    └─ Check cache (ricecoder-storage) [Req 3.1-3.5]
    ↓
ricecoder-images (ImageAnalyzer)
    ├─ Optimize large images (>10 MB) [Req 2.5]
    ├─ Send to provider (ricecoder-providers) [Req 2.1]
    ├─ Handle analysis failures with retry [Req 2.4]
    ├─ Get analysis result [Req 2.2]
    └─ Cache result (ricecoder-storage) [Req 3.1]
    ↓
ricecoder-images (ImageDisplay)
    ├─ Render in terminal (ricecoder-tui) [Req 5.1]
    ├─ Show metadata (format, size, dimensions) [Req 5.2]
    ├─ ASCII placeholder for unsupported terminals [Req 5.3]
    ├─ Resize to fit (max 80x30) [Req 5.4]
    └─ Organize multiple images vertically [Req 5.5]
    ↓
ricecoder-sessions (Store in history) [Req 1.4]
    ↓
ricecoder-providers (Include in prompt) [Req 2.2]
```

### Performance Targets

All performance targets are non-functional requirements that must be validated through performance testing:

- Drag-and-drop detection: < 100ms (Req: Performance)
- Format validation: < 500ms (Req: Performance)
- Analysis: < 10 seconds (Req: Performance)
- Cache lookup: < 50ms (Req: Performance)
- Display rendering: < 200ms (Req: Performance)

---

## Workflow and State Management

### Image Lifecycle

1. **Detection**: User drags image into terminal
2. **Validation**: ImageHandler validates format and size
3. **Caching Check**: Query cache for existing analysis
4. **Analysis**: If not cached, ImageAnalyzer sends to provider
5. **Storage**: Cache analysis result with TTL
6. **Display**: ImageDisplay renders in terminal
7. **Context**: Add to prompt context for inclusion in message
8. **History**: Store in session history via ricecoder-sessions

### Error Recovery

- **Format Validation Failure**: Report error with supported formats; user can try different image
- **Analysis Failure**: Report error and allow retry; image remains in context for retry
- **Cache Failure**: Fall back to direct analysis; don't block user
- **Display Failure**: Show ASCII placeholder; don't crash TUI

### State Transitions

```
Image Dropped
    ↓
Validating Format
    ├─ Invalid → Error (user can retry)
    └─ Valid → Checking Cache
        ├─ Cache Hit → Displaying
        └─ Cache Miss → Analyzing
            ├─ Success → Caching & Displaying
            └─ Failure → Error (user can retry)
                ↓
            Displaying
                ├─ Success → Ready for Prompt
                └─ Failure → ASCII Placeholder
```

---

## Components

### ricecoder-images Crate

**Module Structure**:

```
src/
├── lib.rs              # Public API
├── handler.rs          # ImageHandler - drag-and-drop handling
├── analyzer.rs         # ImageAnalyzer - provider coordination
├── cache.rs            # ImageCache - caching wrapper
├── display.rs          # ImageDisplay - terminal rendering
├── formats.rs          # ImageFormat - format validation
├── error.rs            # Error types
└── config.rs           # Configuration
```

### ImageHandler

**Responsibilities**:

- Detect drag-and-drop events via crossterm (Req 1.1)
- Read image files using ricecoder-files (Req 1.2)
- Validate formats (PNG, JPG, GIF, WebP) (Req 1.3, 4.1-4.5)
- Sanitize file paths to prevent directory traversal (Security)
- Check cache before analysis (Req 3.1)
- Coordinate with other components
- Handle errors gracefully with actionable messages (Req 1.5, 4.5)
- Add images to prompt context (Req 1.4)

**Key Features**:

- Immediate event detection (< 100ms) (Performance)
- Format validation in < 500ms (Performance)
- Clear error messages with supported formats list (Usability)
- Path sanitization for security

**Dependencies**:

- `ricecoder-files`: File operations
- `crossterm`: Terminal events
- `image`: Format detection
- `path-clean`: Path sanitization

### ImageAnalyzer

**Responsibilities**:

- Coordinate with ricecoder-providers for analysis (Req 2.1)
- Send images to providers (Req 2.1)
- Include analysis in prompt context (Req 2.2)
- Analyze multiple images sequentially (Req 2.3)
- Handle analysis failures with retry (Req 2.4)
- Optimize large images before sending (Req 2.5)
- Manage analysis lifecycle
- Support timeout (< 10 seconds) (Performance)
- Audit analysis requests via ricecoder-providers (Security)

**Key Features**:

- Sequential analysis of multiple images (Req 2.3)
- Automatic image optimization for files > 10 MB (Req 2.5)
- Retry logic with exponential backoff (Req 2.4)
- 10-second timeout per analysis (Performance)
- Audit logging for all requests (Security)

**Dependencies**:

- `ricecoder-providers`: Provider integration
- `ricecoder-storage`: Cache access
- `tokio`: Async operations
- `image`: Image optimization

### ImageCache

**Responsibilities**:

- Wrap ricecoder-storage CacheManager (Req 3.1)
- Cache analysis results with SHA256 hash as key (Req 3.2)
- Return cached results for same image (Req 3.2)
- Implement LRU cleanup when cache exceeds 100 MB (Req 3.3)
- Enforce 24-hour TTL (Req 3.4)
- Reanalyze on cache expiration (Req 3.5)
- Support cache lookup in < 50ms (Performance)
- Persist across sessions (Reliability)

**Key Features**:

- SHA256-based cache keys for deterministic lookup (Req 3.2)
- LRU eviction strategy (Req 3.3)
- 24-hour TTL with automatic expiration (Req 3.4)
- Fast lookup (< 50ms) (Performance)
- Cross-session persistence (Reliability)

**Dependencies**:

- `ricecoder-storage`: CacheManager
- `sha2`: Hashing

### ImageDisplay

**Responsibilities**:

- Display images in terminal via ricecoder-tui (Req 5.1)
- Show metadata (format, size, dimensions) (Req 5.2)
- Provide ASCII placeholder for unsupported terminals (Req 5.3)
- Resize images to fit terminal (max 80x30) (Req 5.4)
- Organize multiple images vertically with separators (Req 5.5)
- Render in < 200ms (Performance)
- Work on all terminal types (Reliability)

**Key Features**:

- Metadata display with format, size, dimensions (Req 5.2)
- ASCII placeholder fallback (Req 5.3)
- Automatic resizing to max 80x30 (Req 5.4)
- Vertical organization with separators (Req 5.5)
- Fast rendering (< 200ms) (Performance)
- Terminal-agnostic with fallback (Reliability)

**Dependencies**:

- `ricecoder-tui`: Terminal rendering
- `ratatui`: UI components
- `image`: Image processing

### ImageFormat

**Responsibilities**:

- Validate image formats (PNG, JPG, GIF, WebP) (Req 4.1-4.5)
- Detect format from file header (magic bytes) (Req 4.1-4.5)
- Validate file size (max 10 MB) (Req 2.5)
- Provide format information (Req 5.2)
- Report unsupported formats with supported list (Req 4.5)
- Complete validation in < 500ms (Performance)

**Key Features**:

- Magic byte detection for format validation (Req 4.1-4.5)
- File size validation (max 10 MB) (Req 2.5)
- Clear error messages with supported formats (Req 4.5)
- Fast validation (< 500ms) (Performance)

**Dependencies**:

- `image`: Format detection

---

## Data Models

### ImageMetadata

```rust
pub struct ImageMetadata {
    pub path: PathBuf,
    pub format: ImageFormat,
    pub size_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub hash: String,  // SHA256
}
```

### ImageAnalysisResult

```rust
pub struct ImageAnalysisResult {
    pub image_hash: String,
    pub analysis: String,
    pub provider: String,
    pub timestamp: DateTime<Utc>,
    pub tokens_used: u32,
}
```

### ImageCache Entry

```rust
pub struct ImageCacheEntry {
    pub hash: String,
    pub analysis: ImageAnalysisResult,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}
```

---

## Error Handling

**ImageError Types**:

- `FormatNotSupported`: Unsupported image format (Req 4.5)
- `FileTooLarge`: Image exceeds 10 MB (Req 2.5)
- `InvalidFile`: File is not a valid image (Req 1.5)
- `AnalysisFailed`: Provider analysis failed (Req 2.4)
- `CacheError`: Cache operation failed (Req 3.1)
- `DisplayError`: Terminal display failed (Req 5.1)
- `IoError`: File I/O error (Req 1.2)
- `PathTraversalError`: Invalid file path (Security)

**Error Propagation**:

- All errors reported to user with actionable guidance (Req 1.5, 4.5, Usability)
- Failed analysis allows retry (Req 2.4, Reliability)
- Cache errors don't block analysis (Reliability)
- Display errors show placeholder (Req 5.3, Reliability)
- Errors don't crash ricecoder-tui (Reliability)
- No sensitive data in error messages (Security)

**Error Message Guidelines**:

- Include supported formats in format errors (Req 4.5)
- Suggest retry for analysis failures (Req 2.4)
- Provide clear next steps for all errors (Usability)
- Never log image data or paths (Security)

---

## Integration Points

### With ricecoder-tui

- **Event Handling**: Receive drag-and-drop events (Req 1.1)
- **Display**: Render images in terminal (Req 5.1)
- **Input**: Include images in prompt context (Req 1.4)
- **Error Handling**: Display errors without crashing (Reliability)

### With ricecoder-providers

- **Analysis**: Send images for analysis (Req 2.1)
- **Token Counting**: Count image tokens (Req 2.1)
- **Audit Logging**: Log image analysis requests (Security)
- **Retry**: Support retry on failure (Req 2.4)

### With ricecoder-storage

- **Caching**: Store analysis results (Req 3.1)
- **Configuration**: Load image settings (Req 1.1)
- **Paths**: Resolve cache locations (Req 3.1)
- **Persistence**: Persist across sessions (Reliability)

### With ricecoder-sessions

- **History**: Store images in message history (Req 1.4)
- **Context**: Include images in session context (Req 2.2)
- **Persistence**: Persist image metadata (Req 1.4)

### With ricecoder-files

- **Reading**: Read image files (Req 1.2)
- **Validation**: Validate file formats (Req 1.3)
- **Metadata**: Extract image metadata (Req 5.2)
- **Sanitization**: Sanitize file paths (Security)

---

## Configuration

**File**: `projects/ricecoder/config/images.yaml`

Configuration enables runtime customization without code changes. All values have sensible defaults.

```yaml
images:
  # Supported formats (Req 4.1-4.5)
  formats:
    - png
    - jpg
    - jpeg
    - gif
    - webp
  
  # Display settings (Req 5.2, 5.4)
  display:
    max_width: 80          # Max width for display (Req 5.4)
    max_height: 30         # Max height for display (Req 5.4)
    placeholder_char: "█"  # ASCII placeholder (Req 5.3)
  
  # Cache settings (Req 3.1-3.5)
  cache:
    enabled: true
    ttl_seconds: 86400     # 24 hours (Req 3.4)
    max_size_mb: 100       # LRU limit (Req 3.3)
  
  # Analysis settings (Req 2.1, 2.5)
  analysis:
    timeout_seconds: 10    # Provider timeout (Performance)
    max_image_size_mb: 10  # Optimization threshold (Req 2.5)
    optimize_large_images: true  # Auto-optimize (Req 2.5)
```

**Configuration Hierarchy** (highest to lowest priority):

1. Runtime overrides (CLI flags, API calls)
2. Project-level config (`projects/ricecoder/config/images.yaml`)
3. User-level config (`~/.ricecoder/config/images.yaml`)
4. Built-in defaults (shown above)

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Format Validation

*For any* image file, if the file format is not in the supported list (PNG, JPG, GIF, WebP), the system SHALL reject it with a clear error message that includes the list of supported formats.
**Validates: Requirements 1.3, 4.1, 4.2, 4.3, 4.4, 4.5**

### Property 2: Cache Consistency

*For any* image, if the same image (same SHA256 hash) is analyzed twice within the cache TTL (24 hours), the cached result SHALL be returned without re-analysis.
**Validates: Requirements 3.1, 3.2, 3.4**

### Property 3: Analysis Completeness

*For any* image, analysis SHALL either complete successfully and return results, or fail with a clear error message that allows retry without reloading the image.
**Validates: Requirements 2.1, 2.2, 2.4**

### Property 4: Size Validation and Optimization

*For any* image file that exceeds 10 MB, the system SHALL automatically optimize it before sending to the provider, and the optimization SHALL complete within the analysis timeout.
**Validates: Requirements 2.5**

### Property 5: Display Consistency

*For any* image displayed in the terminal, the display SHALL include metadata (format, size, dimensions) and fit within terminal bounds (max 80x30 characters).
**Validates: Requirements 5.1, 5.2, 5.4**

### Property 6: Multiple Image Handling

*For any* set of multiple images included in a prompt, the system SHALL analyze all images sequentially and organize them vertically with separators in the display.
**Validates: Requirements 2.3, 5.5**

### Property 7: Terminal Fallback

*For any* terminal that doesn't support image rendering, the system SHALL display an ASCII placeholder instead of failing or crashing.
**Validates: Requirements 5.3, Reliability**

### Property 8: Cache Expiration and Reanalysis

*For any* cached image analysis that exceeds the 24-hour TTL, the system SHALL reanalyze the image on next use instead of returning expired results.
**Validates: Requirements 3.4, 3.5**

---

## Testing Strategy

### Unit Testing

- Image format validation (PNG, JPG, GIF, WebP) (Req 4.1-4.5)
- Image size validation (max 10 MB) (Req 2.5)
- Cache operations (insert, lookup, eviction) (Req 3.1-3.5)
- Error handling and recovery (Req 1.5, 2.4)
- Display rendering and resizing (Req 5.1-5.5)
- Path sanitization (Security)
- Metadata extraction (Req 5.2)

### Property-Based Testing

- **Property 1**: Format validation - generate random files, verify rejection of unsupported formats (Req 4.1-4.5)
- **Property 2**: Cache consistency - analyze same image twice, verify cached result returned (Req 3.1-3.2)
- **Property 3**: Analysis completeness - verify all images either succeed or fail with error (Req 2.1, 2.4)
- **Property 4**: Size validation - generate images >10 MB, verify optimization (Req 2.5)
- **Property 5**: Display consistency - verify display includes metadata and fits bounds (Req 5.1-5.4)
- **Property 6**: Multiple image handling - verify sequential analysis and vertical organization (Req 2.3, 5.5)
- **Property 7**: Terminal fallback - verify ASCII placeholder for unsupported terminals (Req 5.3)
- **Property 8**: Cache expiration - verify reanalysis after TTL expiration (Req 3.4-3.5)

### Integration Testing

- TUI drag-and-drop event handling (Req 1.1)
- Provider integration for analysis (Req 2.1-2.2)
- Storage cache integration (Req 3.1-3.5)
- Session history integration (Req 1.4)
- End-to-end image workflow (all requirements)
- Error recovery and retry (Req 2.4)
- Performance targets (all Performance requirements)

### Performance Testing

- Drag-and-drop detection: < 100ms (Performance)
- Format validation: < 500ms (Performance)
- Analysis: < 10 seconds (Performance)
- Cache lookup: < 50ms (Performance)
- Display rendering: < 200ms (Performance)

---

## Related Documents

**Architecture & Integration**:

- [RiceCoder Architecture Analysis](../../projects/ricecoder/.kiro/RICECODER_ARCHITECTURE_ANALYSIS.md)
- [Integration Summary](../../projects/ricecoder/.kiro/IMAGE_SUPPORT_INTEGRATION_SUMMARY.md)

**Specifications**:

- [Requirements](./requirements.md)
- [Tasks](./tasks.md)

**Related Specs**:

- [TUI Spec](../ricecoder-tui/requirements.md)
- [Providers Spec](../ricecoder-providers/requirements.md)
- [Storage Spec](../ricecoder-storage/requirements.md)
