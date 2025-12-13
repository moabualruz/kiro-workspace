# Image Support - Requirements

**Status**: ACTIVE DEVELOPMENT

**Date**: December 9, 2025

**Purpose**: Define requirements for drag-and-drop image support in ricecoder

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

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

Image Support enables users to drag-and-drop images into the terminal UI, which are analyzed by AI providers and included in prompts. Images are cached for performance and displayed in the terminal with fallback support for unsupported terminals.

**Architecture**: Image Support integrates with existing ricecoder crates:

- **ricecoder-tui**: Drag-and-drop event handling and image display
- **ricecoder-providers**: Image analysis via AI providers
- **ricecoder-storage**: Image analysis caching
- **ricecoder-sessions**: Image persistence in session history
- **ricecoder-files**: Image file validation and reading

**Related Documentation**:

- [RiceCoder Architecture Analysis](../../projects/ricecoder/.kiro/RICECODER_ARCHITECTURE_ANALYSIS.md)
- [OpenCode Documentation](https://opencode.ai/docs/)

---

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Image Drag-and-Drop**: Terminal UI feature for including images via drag-and-drop events
- **Image Analysis**: AI provider analysis of image content (via ricecoder-providers)
- **Image Caching**: Cached analysis results stored in `~/.ricecoder/cache/images/` and `projects/ricecoder/.agent/cache/images/`
- **Image Display**: Terminal rendering of images with fallback placeholders
- **Image Format**: Supported formats: PNG, JPG, GIF, WebP
- **ricecoder-images**: New crate providing centralized image handling
- **Provider**: AI service (OpenAI, Anthropic, Ollama, Google, Zen) that analyzes images

---

## Requirements

### Requirement 1: Image Drag-and-Drop

**User Story**: As a user, I want to drag-and-drop images into the terminal, so that I can include visual references in my prompts.

#### Acceptance Criteria

1. WHEN an image is dragged into terminal THEN ricecoder-tui SHALL detect drag-and-drop event via crossterm
2. WHEN image is dropped THEN ricecoder-images SHALL read the file using ricecoder-files
3. WHEN image is read THEN ricecoder-images SHALL validate format (PNG, JPG, GIF, WebP)
4. WHEN image is valid THEN ricecoder-images SHALL add to current prompt context
5. WHEN image is invalid THEN ricecoder-images SHALL report error with format details

### Requirement 2: Image Analysis

**User Story**: As a user, I want the AI provider to analyze images, so that I can get insights about visual content in my prompts.

#### Acceptance Criteria

1. WHEN an image is included THEN ricecoder-images SHALL send to ricecoder-providers for analysis
2. WHEN analysis is complete THEN ricecoder-images SHALL include analysis in prompt context
3. WHEN multiple images are included THEN ricecoder-images SHALL analyze all images sequentially
4. WHEN image analysis fails THEN ricecoder-images SHALL report error and allow retry
5. WHEN image exceeds 10 MB THEN ricecoder-images SHALL optimize before sending to provider

### Requirement 3: Image Caching

**User Story**: As a user, I want image analysis results cached, so that repeated analysis is fast and reduces API calls.

#### Acceptance Criteria

1. WHEN an image is analyzed THEN ricecoder-images SHALL cache results using ricecoder-storage CacheManager
2. WHEN same image is used again THEN ricecoder-images SHALL use cached results (cache key: SHA256 hash)
3. WHEN cache exceeds 100 MB THEN ricecoder-images SHALL clean up oldest entries (LRU strategy)
4. WHEN cache is queried THEN ricecoder-images SHALL return cached data with 24-hour TTL
5. WHEN cache entry expires THEN ricecoder-images SHALL reanalyze on next use

### Requirement 4: Multi-Format Support

**User Story**: As a user, I want to use various image formats, so that I can include any common image type without conversion.

#### Acceptance Criteria

1. WHEN PNG image is provided THEN ricecoder-images SHALL validate and accept it
2. WHEN JPG/JPEG image is provided THEN ricecoder-images SHALL validate and accept it
3. WHEN GIF image is provided THEN ricecoder-images SHALL validate and accept it
4. WHEN WebP image is provided THEN ricecoder-images SHALL validate and accept it
5. WHEN unsupported format is provided THEN ricecoder-images SHALL report error with supported formats list

### Requirement 5: Image Display

**User Story**: As a user, I want to see images in the terminal, so that I can verify what was included before sending.

#### Acceptance Criteria

1. WHEN an image is included THEN ricecoder-tui SHALL display it using ricecoder-images ImageDisplay
2. WHEN image is displayed THEN it SHALL be properly formatted with metadata (size, format)
3. WHEN terminal doesn't support images THEN ricecoder-images SHALL show ASCII placeholder
4. WHEN image exceeds terminal dimensions THEN ricecoder-images SHALL resize to fit (max 80x30)
5. WHEN multiple images are shown THEN ricecoder-tui SHALL organize vertically with separators

---

## Non-Functional Requirements

### Performance

- Image drag-and-drop detection SHALL be immediate (< 100ms)
- Image format validation SHALL complete in < 500ms
- Image analysis SHALL complete in < 10 seconds (provider timeout)
- Image cache lookup SHALL complete in < 50ms
- Image display rendering SHALL complete in < 200ms

### Reliability

- Image processing errors SHALL not crash ricecoder-tui
- Image cache SHALL persist across sessions (24-hour TTL)
- Image display SHALL work on all terminal types (with fallback)
- Failed image analysis SHALL allow retry without reloading

### Security

- Image files SHALL be validated before processing (format, size)
- Image file paths SHALL be sanitized to prevent directory traversal
- Image data SHALL not be logged or exposed in error messages
- Image analysis requests SHALL be audited via ricecoder-providers audit log

### Usability

- Image drag-and-drop SHALL work with standard terminal drag-and-drop
- Image display SHALL show clear metadata (format, size, dimensions)
- Error messages SHALL include actionable guidance (e.g., "Supported formats: PNG, JPG, GIF, WebP")

---

## Related Documents

### Architecture & Integration

- [RiceCoder Architecture Analysis](../../projects/ricecoder/.kiro/RICECODER_ARCHITECTURE_ANALYSIS.md) - Integration points and dependencies
- [RiceCoder Crate Dependencies](../../projects/ricecoder/Cargo.toml) - Workspace structure

### Related Specs

- [TUI Spec](../ricecoder-tui/requirements.md) - Terminal UI and event handling
- [Providers Spec](../ricecoder-providers/requirements.md) - AI provider integration
- [Storage Spec](../ricecoder-storage/requirements.md) - Caching and persistence
- [Sessions Spec](../ricecoder-sessions/requirements.md) - Session management

### Implementation

- Design: `.kiro/specs/ricecoder-images/design.md`
- Tasks: `.kiro/specs/ricecoder-images/tasks.md`

