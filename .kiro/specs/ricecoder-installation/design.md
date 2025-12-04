# Installation Methods - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Installation Methods provides multiple installation options including curl, package managers, Docker, and binaries.

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

Installation Method → Download/Install → Verification → PATH Setup

---

## Components

### Curl Script
- Download binary
- Extract files
- Set permissions
- Update PATH

### Package Managers
- npm package
- Cargo crate
- Homebrew formula
- System packages

### Docker
- Build image
- Push to registry
- Document usage
- Support volumes

### Binary Releases
- Build binaries
- Sign binaries
- Upload to releases
- Provide checksums

### Verification
- Check version
- Check help
- Test initialization
- Verify functionality

---

## Correctness Properties

### Property 1: Installation Completeness
*For any* installation method, ricecoder SHALL be available after installation.
**Validates: Requirements 1.2, 2.4, 3.3, 4.2**

### Property 2: Verification Accuracy
*For any* installed ricecoder, verification SHALL report correct status.
**Validates: Requirements 5.1, 5.2, 5.3**

### Property 3: Update Safety
*For any* update, existing configuration SHALL be preserved.
**Validates: Requirements 1.5, 3.4, 4.5**

---

## Testing Strategy

### Unit Testing
- Test installation scripts
- Test package configurations
- Test Docker setup
- Test verification

### Property-Based Testing
- **Property 1**: Installation completeness
- **Property 2**: Verification accuracy
- **Property 3**: Update safety

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-installation/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

