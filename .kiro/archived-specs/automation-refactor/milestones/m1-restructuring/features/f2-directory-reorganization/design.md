# Design: M1.F2 - Directory Reorganization

## Overview

Feature F2 reorganizes the project directory structure to follow Rust best practices.

## Architecture

### Target Directory Structure

```
automation/
├── src/
│   ├── lib.rs                    # Library root
│   ├── main.rs                   # Binary root
│   ├── cli/                      # CLI module
│   ├── core/                     # Core functionality
│   ├── domain/                   # Domain models
│   ├── infrastructure/           # Infrastructure layer
│   ├── application/              # Application layer
│   └── utils/                    # Utilities
├── tests/                        # Integration tests
├── benches/                      # Benchmarks
├── config/                       # Configuration files
├── resources/                    # Resource files
├── docs/                         # Documentation
├── Cargo.toml                    # Package manifest
└── README.md                     # Project README
```

### Module Organization

- Clear separation of concerns
- Logical module hierarchy
- Explicit public/private boundaries
- Well-documented module purposes

### File Organization

- Consistent naming conventions
- Appropriate file sizes
- No circular dependencies
- Clear import paths

## Components

1. **Module Organizer** - Arranges modules logically
2. **File Manager** - Organizes source files
3. **Configuration Manager** - Organizes config files
4. **Documentation Manager** - Organizes docs

## Exit Criteria

- [ ] Directory structure reorganized
- [ ] All modules properly organized
- [ ] Source files in correct locations
- [ ] Configuration and resources organized
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes
- [ ] No functionality lost
