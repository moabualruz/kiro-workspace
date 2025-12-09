# Image Support Integration Summary

**Date**: December 9, 2025

**Status**: Requirements Updated & Aligned with RiceCoder Architecture

---

## What Was Done

### 1. Architecture Analysis
Created comprehensive analysis of ricecoder codebase:
- Identified 31 core crates in the workspace
- Mapped integration points for image support
- Documented data flow and component interactions
- Identified key dependencies and APIs

**Document**: `projects/ricecoder/.kiro/RICECODER_ARCHITECTURE_ANALYSIS.md`

### 2. Requirements Refinement
Updated requirements to align with actual ricecoder architecture:
- Replaced generic requirements with specific crate references
- Added concrete integration points (ricecoder-tui, ricecoder-providers, ricecoder-storage, etc.)
- Specified performance targets with measurable metrics
- Added security and reliability requirements tied to actual crates
- Updated glossary with ricecoder-specific terminology

**Document**: `.kiro/specs/ricecoder-images/requirements.md`

---

## Key Integration Points

### 1. TUI Integration (ricecoder-tui)
- **Event Handling**: Extend `event.rs` to detect drag-and-drop via crossterm
- **Widgets**: Create `ImageWidget` for display
- **Rendering**: Extend `render.rs` for image rendering
- **Components**: Add image preview to existing components

### 2. Provider Integration (ricecoder-providers)
- **Image Analysis**: Send images to AI providers (OpenAI, Anthropic, Ollama, Google, Zen)
- **Token Counting**: Count image tokens using existing `TokenCounter`
- **Audit Logging**: Log image analysis requests via `AuditLogger`
- **Error Handling**: Use provider error handling patterns

### 3. Storage & Caching (ricecoder-storage)
- **Cache Manager**: Use `CacheManager` for image analysis caching
- **Cache Implementation**: Add `ImageAnalysisCache` to cache implementations
- **Storage Paths**: Use `PathResolver` for cache locations
- **Configuration**: Store image settings in configuration system

### 4. Session Integration (ricecoder-sessions)
- **Message History**: Include images in message history
- **Session Context**: Store image references in session context
- **Persistence**: Persist image metadata with sessions
- **Background Agents**: Process images in background

### 5. File Handling (ricecoder-files)
- **File Reading**: Read image files safely
- **Validation**: Validate image formats and sizes
- **Metadata**: Extract image metadata

---

## New Crate: ricecoder-images

### Purpose
Centralized image handling, analysis, and caching for RiceCoder.

### Public API
```rust
pub mod handler;      // Image drag-and-drop handling
pub mod analyzer;     // Image analysis coordination
pub mod cache;        // Image-specific caching
pub mod display;      // Terminal display
pub mod formats;      // Format validation
pub mod error;        // Error types

pub use handler::ImageHandler;
pub use analyzer::ImageAnalyzer;
pub use cache::ImageCache;
pub use display::ImageDisplay;
pub use formats::ImageFormat;
pub use error::{ImageError, ImageResult};
```

### Key Components

**ImageHandler**:
- Detect drag-and-drop events
- Read image files
- Validate formats
- Coordinate with other components

**ImageAnalyzer**:
- Coordinate with providers for analysis
- Handle analysis results
- Manage analysis lifecycle

**ImageCache**:
- Wrap ricecoder-storage cache
- Image-specific caching logic
- Cache invalidation (LRU, TTL)

**ImageDisplay**:
- Terminal image rendering
- Placeholder generation
- Resize handling (max 80x30)

**ImageFormat**:
- Format validation (PNG, JPG, GIF, WebP)
- Format detection
- Size validation (max 10 MB)

---

## Requirements Summary

### Requirement 1: Image Drag-and-Drop
- Detect drag-and-drop events via crossterm
- Read files using ricecoder-files
- Validate formats
- Add to prompt context
- Report errors with details

### Requirement 2: Image Analysis
- Send to ricecoder-providers for analysis
- Include analysis in prompt context
- Analyze multiple images sequentially
- Allow retry on failure
- Optimize large images (>10 MB)

### Requirement 3: Image Caching
- Cache results using ricecoder-storage CacheManager
- Use SHA256 hash as cache key
- LRU cleanup when cache exceeds 100 MB
- 24-hour TTL
- Reanalyze on expiration

### Requirement 4: Multi-Format Support
- Support PNG, JPG, GIF, WebP
- Validate before processing
- Report errors with supported formats list

### Requirement 5: Image Display
- Display using ricecoder-tui
- Show metadata (size, format)
- ASCII placeholder for unsupported terminals
- Resize to fit (max 80x30)
- Organize multiple images vertically

---

## Performance Targets

- Drag-and-drop detection: < 100ms
- Format validation: < 500ms
- Image analysis: < 10 seconds (provider timeout)
- Cache lookup: < 50ms
- Display rendering: < 200ms

---

## Security & Reliability

**Security**:
- Validate image files before processing
- Sanitize file paths (prevent directory traversal)
- Don't log image data
- Audit all image analysis requests

**Reliability**:
- Image processing errors don't crash TUI
- Cache persists across sessions (24-hour TTL)
- Display works on all terminal types (with fallback)
- Failed analysis allows retry

---

## Configuration

**Location**: `projects/ricecoder/config/images.yaml`

```yaml
images:
  formats:
    - png
    - jpg
    - jpeg
    - gif
    - webp
  
  display:
    max_width: 80
    max_height: 30
    placeholder_char: "█"
  
  cache:
    enabled: true
    ttl_seconds: 86400  # 24 hours
    max_size_mb: 100
  
  analysis:
    timeout_seconds: 10
    max_image_size_mb: 10
    optimize_large_images: true
```

---

## Next Steps

1. **Review Requirements**: Confirm requirements align with your vision
2. **Update Design**: Refine design document with architecture details
3. **Create Tasks**: Break down into implementation tasks
4. **Create Crate**: Create `ricecoder-images` crate
5. **Implement**: Follow task list for implementation
6. **Test**: Write unit, integration, and property tests
7. **Document**: Update wiki with image support documentation

---

## Related Documents

- **Architecture Analysis**: `projects/ricecoder/.kiro/RICECODER_ARCHITECTURE_ANALYSIS.md`
- **Requirements**: `.kiro/specs/ricecoder-images/requirements.md`
- **Design**: `.kiro/specs/ricecoder-images/design.md`
- **Tasks**: `.kiro/specs/ricecoder-images/tasks.md`

---

## Questions & Clarifications

The requirements now clearly specify:
- Which crates are involved (ricecoder-tui, ricecoder-providers, ricecoder-storage, etc.)
- How components interact (data flow)
- Specific integration points (event handling, caching, analysis)
- Performance targets with measurable metrics
- Security and reliability requirements

**Ready to proceed with design refinement?**

