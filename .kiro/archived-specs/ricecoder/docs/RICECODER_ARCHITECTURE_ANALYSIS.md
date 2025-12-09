# RiceCoder Architecture Analysis - Image Support Integration

**Date**: December 9, 2025

**Purpose**: Document integration points and dependencies for Image Support feature

---

## Workspace Structure

### Core Crates (31 total)

**Data & Storage Layer**:
- `ricecoder-storage`: Configuration, caching, persistence
- `ricecoder-sessions`: Multi-session support with persistence
- `ricecoder-files`: File handling and management

**Provider & Integration Layer**:
- `ricecoder-providers`: AI provider abstraction (OpenAI, Anthropic, Ollama, Google, Zen)
- `ricecoder-external-lsp`: External LSP server integration
- `ricecoder-lsp`: Language Server Protocol support
- `ricecoder-mcp`: Model Context Protocol support
- `ricecoder-github`: GitHub integration

**UI & Interaction Layer**:
- `ricecoder-tui`: Terminal User Interface (ratatui-based)
- `ricecoder-cli`: Command-line interface
- `ricecoder-keybinds`: Keyboard binding management
- `ricecoder-modes`: Mode management (insert, normal, etc.)

**Feature Crates**:
- `ricecoder-completion`: Code completion
- `ricecoder-refactoring`: Code refactoring
- `ricecoder-generation`: Code generation
- `ricecoder-learning`: Learning system
- `ricecoder-local-models`: Local model support
- `ricecoder-research`: Research capabilities
- `ricecoder-domain-agents`: Domain-specific agents
- `ricecoder-agents`: Agent framework
- `ricecoder-workflows`: Workflow execution
- `ricecoder-execution`: Execution engine
- `ricecoder-hooks`: Hook system
- `ricecoder-tools`: Tool management
- `ricecoder-undo-redo`: Undo/redo functionality
- `ricecoder-teams`: Team collaboration
- `ricecoder-permissions`: Permission management
- `ricecoder-commands`: Command system
- `ricecoder-specs`: Spec management
- `ricecoder-orchestration`: Orchestration engine
- `ricecoder-ide`: IDE integration

---

## Key Integration Points for Image Support

### 1. TUI Integration (ricecoder-tui)

**Current Structure**:
- `app.rs`: Main application state
- `event.rs`: Event handling (keyboard, mouse, resize)
- `input.rs`: Input processing
- `widgets.rs`: Widget components
- `render.rs`: Rendering logic
- `components.rs`: UI components (Dialog, List, Menu, etc.)
- `clipboard.rs`: Clipboard management
- `session_integration.rs`: Session integration
- `provider_integration.rs`: Provider integration

**Integration Points**:
- **Event Handling**: Extend `event.rs` to detect drag-and-drop events
- **Input Processing**: Extend `input.rs` to handle image file paths
- **Widgets**: Create new `ImageWidget` in `widgets.rs` for image display
- **Clipboard**: Leverage existing `clipboard.rs` for image data
- **Rendering**: Extend `render.rs` to display images in terminal
- **Components**: Add image preview component to `components.rs`

**Dependencies**:
- `ratatui`: Terminal rendering
- `crossterm`: Terminal events (drag-and-drop detection)
- `arboard`: Clipboard access (already used)

### 2. Storage & Caching (ricecoder-storage)

**Current Structure**:
- `cache/`: Caching infrastructure
- `cache_implementations.rs`: Specific cache implementations
- `config/`: Configuration loading
- `markdown_config/`: Markdown-based configuration

**Integration Points**:
- **Cache Manager**: Use `CacheManager` for image analysis caching
- **Cache Implementations**: Add `ImageAnalysisCache` to `cache_implementations.rs`
- **Storage Paths**: Use `PathResolver` for image storage locations
- **Configuration**: Store image settings in configuration system

**Key Types**:
- `CacheEntry`: Generic cache entry type
- `CacheInvalidationStrategy`: Cache invalidation strategies
- `CacheManager`: Main cache interface

**Storage Locations**:
- Project-level: `projects/ricecoder/.agent/cache/images/`
- User-level: `~/.ricecoder/cache/images/`

### 3. Provider Integration (ricecoder-providers)

**Current Structure**:
- `provider/`: Provider abstraction
- `providers/`: Specific provider implementations
- `models/`: Data models (ChatRequest, ChatResponse, etc.)
- `cache.rs`: Provider caching

**Integration Points**:
- **Provider Manager**: Use `ProviderManager` to send images to providers
- **Chat Request**: Extend `ChatRequest` to include image data
- **Token Counter**: Use `TokenCounter` to count image tokens
- **Audit Logger**: Log image analysis requests

**Key Types**:
- `Provider`: Provider trait
- `ChatRequest`: Request model (can include images)
- `ChatResponse`: Response model
- `ProviderManager`: Manager for provider operations

### 4. Session Integration (ricecoder-sessions)

**Current Structure**:
- `manager.rs`: Session management
- `models.rs`: Session data models
- `history.rs`: Message history
- `store.rs`: Session persistence

**Integration Points**:
- **Session Context**: Store image references in session context
- **Message History**: Include images in message history
- **Session Store**: Persist image metadata with sessions
- **Background Agents**: Process images in background

**Key Types**:
- `Session`: Session model
- `Message`: Message model (can include image references)
- `SessionManager`: Session management interface
- `HistoryManager`: Message history management

### 5. File Handling (ricecoder-files)

**Current Structure**:
- File operations and management

**Integration Points**:
- **File Reading**: Read image files from disk
- **File Validation**: Validate image file formats
- **File Metadata**: Extract image metadata

---

## Data Flow for Image Support

### Drag-and-Drop Flow

```
User drags image
    ↓
TUI detects drag-and-drop event (crossterm)
    ↓
Extract file path from event
    ↓
Validate image format (PNG, JPG, GIF, WebP)
    ↓
Read image file (ricecoder-files)
    ↓
Check cache (ricecoder-storage cache)
    ↓
If cached: Use cached analysis
If not cached: Send to provider (ricecoder-providers)
    ↓
Provider analyzes image
    ↓
Cache analysis result (ricecoder-storage cache)
    ↓
Display image in TUI (ricecoder-tui)
    ↓
Include in prompt to agent
    ↓
Store in session (ricecoder-sessions)
```

### Component Interaction

```
ricecoder-tui
├── Event handling (drag-and-drop)
├── Image widget (display)
└── Input processing

    ↓ (file path)

ricecoder-files
├── Read image file
└── Validate format

    ↓ (image data)

ricecoder-storage
├── Check cache
└── Store analysis

    ↓ (if not cached)

ricecoder-providers
├── Send to provider
└── Get analysis

    ↓ (analysis result)

ricecoder-sessions
├── Store in history
└── Include in context

    ↓ (to agent)

ricecoder-providers
└── Include in prompt
```

---

## New Crate: ricecoder-images

### Purpose
Centralized image handling, analysis, and caching for RiceCoder.

### Dependencies
- `ricecoder-storage`: For caching
- `ricecoder-providers`: For image analysis
- `ricecoder-sessions`: For session integration
- `ricecoder-files`: For file operations
- `image`: Image format detection and processing
- `sha2`: For image hashing (cache keys)

### Public API

```rust
pub mod handler;      // Image drag-and-drop handling
pub mod analyzer;     // Image analysis coordination
pub mod cache;        // Image-specific caching
pub mod display;      // Terminal display
pub mod formats;      // Format validation
pub mod error;        // Error types

// Re-exports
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
- Wrap `ricecoder-storage` cache
- Image-specific caching logic
- Cache invalidation

**ImageDisplay**:
- Terminal image rendering
- Placeholder generation
- Resize handling

**ImageFormat**:
- Format validation
- Format detection
- Supported formats: PNG, JPG, GIF, WebP

---

## Integration Checklist

### TUI Integration
- [ ] Extend event handling for drag-and-drop
- [ ] Create ImageWidget for display
- [ ] Integrate with existing input processing
- [ ] Add image preview to components
- [ ] Update render pipeline

### Storage Integration
- [ ] Create ImageAnalysisCache
- [ ] Configure cache paths
- [ ] Implement cache invalidation
- [ ] Add image metadata storage

### Provider Integration
- [ ] Extend ChatRequest for images
- [ ] Update token counting for images
- [ ] Add image analysis to audit log
- [ ] Handle provider-specific image formats

### Session Integration
- [ ] Store image references in sessions
- [ ] Include images in message history
- [ ] Persist image metadata
- [ ] Support image sharing in sessions

### File Handling
- [ ] Validate image formats
- [ ] Read image files safely
- [ ] Extract image metadata
- [ ] Handle large images

---

## Configuration

### Image Support Configuration

**Location**: `projects/ricecoder/config/images.yaml`

```yaml
images:
  # Supported formats
  formats:
    - png
    - jpg
    - jpeg
    - gif
    - webp
  
  # Display settings
  display:
    max_width: 80
    max_height: 30
    placeholder_char: "█"
  
  # Cache settings
  cache:
    enabled: true
    ttl_seconds: 86400  # 24 hours
    max_size_mb: 100
  
  # Analysis settings
  analysis:
    timeout_seconds: 10
    max_image_size_mb: 10
    optimize_large_images: true
```

---

## Testing Strategy

### Unit Tests
- Image format validation
- Cache operations
- Display rendering
- Error handling

### Integration Tests
- TUI drag-and-drop
- Provider integration
- Session persistence
- Cache invalidation

### Property Tests
- Format validation properties
- Cache consistency properties
- Analysis completeness properties

---

## Performance Considerations

### Caching
- Image analysis results cached by hash
- Cache TTL: 24 hours
- Cache size limit: 100 MB

### Display
- Terminal image rendering optimized
- Large images resized before display
- Placeholder shown for unsupported terminals

### Analysis
- Timeout: 10 seconds
- Max image size: 10 MB
- Large images optimized before sending

---

## Security Considerations

### File Validation
- Validate file format before processing
- Check file size limits
- Sanitize file paths

### Data Handling
- Images not logged
- Analysis results cached securely
- Session data encrypted at rest

### Provider Integration
- Images sent only to configured providers
- API keys not exposed in logs
- Audit logging for all image operations

---

## Related Specs

- `.kiro/specs/ricecoder-images/requirements.md`
- `.kiro/specs/ricecoder-images/design.md`
- `.kiro/specs/ricecoder-images/tasks.md`
- `.kiro/specs/ricecoder-tui/requirements.md`
- `.kiro/specs/ricecoder-providers/requirements.md`

---

## Next Steps

1. Create `ricecoder-images` crate
2. Implement image format validation
3. Integrate with TUI for drag-and-drop
4. Implement image caching
5. Integrate with providers for analysis
6. Add terminal display support
7. Write comprehensive tests
8. Update wiki documentation

