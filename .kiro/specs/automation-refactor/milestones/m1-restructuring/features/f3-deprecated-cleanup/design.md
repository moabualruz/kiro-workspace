# Design: M1.F3 - Deprecated Code Cleanup

## Overview

Feature F3 identifies and moves deprecated code to a `deprecated/` directory.

## Architecture

### Deprecated Directory Structure

```
deprecated/
├── modules/          # Deprecated modules
├── functions/        # Deprecated functions
├── types/            # Deprecated types
└── DEPRECATION.md    # Deprecation guide
```

### Identification Process

- Scan for `#[deprecated]` attributes
- Identify deprecated dependencies
- Document usage patterns
- Create migration guide

### Migration Process

1. Create `deprecated/` directory
2. Move deprecated code
3. Update imports
4. Add deprecation notices
5. Document alternatives

## Components

1. **Scanner** - Identifies deprecated code
2. **Organizer** - Creates structure
3. **Migrator** - Moves code
4. **Documenter** - Creates guides

## Exit Criteria

- [ ] All deprecated code identified
- [ ] `deprecated/` directory created
- [ ] Deprecated code moved
- [ ] Imports updated
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes
- [ ] Deprecation documentation provided
