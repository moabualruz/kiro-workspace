---
inclusion: always
---

# Product Overview

This is a multi-project workspace designed to support isolated, independent projects with optional grouping for related products.

## Purpose

- Support multiple independent projects under `/projects/`
- Enable optional project grouping for related products
- Provide shared resources (best practices, boilerplates, templates) that can be applied per-project
- Maintain clear separation between unrelated projects

## Key Principles

- **Isolation by Default**: Each top-level project under `/projects/` is completely independent
- **Explicit Grouping**: Projects grouped in subfolders (e.g., `/projects/product-1/`) may share logic when explicitly instructed
- **No Automatic Sharing**: Shared logic, schemas, or assets are only used when explicitly requested
- **Per-Project Context**: Each project has its own architecture, specs, hooks, and implementation context
