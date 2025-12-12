---
inclusion: always
---

# White-Labeling Standards

**Purpose**: Implementing white-labeling and multi-tenant branding customization. Ensures consistent, scalable, and secure branding across all platforms and tenants.

## Core Principles

Design tokens as source of truth (JSON/YAML, never hardcode branding). Runtime customization without recompilation. Complete multi-tenant isolation. Consistency across all platforms. Scalability and performance with appropriate caching.

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Design Tokens** | Language-agnostic JSON/YAML with all branding values | All branding definitions |
| **Component Theming** | Theme-aware components with context/provider pattern | All UI components |
| **Tenant Isolation** | Tenant ID in theme path, validate access, separate caches | Multi-tenant systems |
| **Runtime Configuration** | Load from API/storage/environment, support hot-reload | Application startup, preference changes |

## Decision Criteria

**Use Design Tokens For**: Any branding value (colors, fonts, spacing, shadows, borders), values varying by tenant/theme, values used in multiple places, customizable values

**Never Hardcode**: Brand colors/palettes, font families/sizes, spacing/sizing values, border radius/shadows, any customizable value

**Cache**: Theme definitions (with TTL), compiled/processed themes, per-tenant variants

**Don't Cache**: User-specific overrides, frequently changing themes, sensitive branding data

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "white-label", "multi-tenant", "branding", "theme", "design tokens", "customization", "tenant isolation"

**White-Labeling Enforcement**: 
- Use design tokens instead of hardcoded values
- Ensure tenant isolation and security
- Implement runtime theme switching
- Validate caching strategies

## Conditional Loading

**Always Load When**: Implementing multi-tenant systems, building white-label products, designing theme systems, working with branding customization

**Load When Needed** (trigger keywords in parentheses):

- **Architecture Design** (architecture, multi-tenant): [architecture-standards.md](./architecture-standards.md)
- **Security Implementation** (security, tenant isolation): [security-compliance.md](./security-compliance.md)
- **Quality Assurance** (testing, quality): [quality-standards.md](./quality-standards.md)
- **Operations Setup** (deployment, operations): [operations.md](./operations.md)

## See Also

**Best Practices**: [White-Labeling Guide](../../learning/best-practices/white-labeling/) | [Multi-Tenant Architecture](../../learning/best-practices/architecture/multi-tenant-patterns.md) | [Design Token Management](../../learning/best-practices/white-labeling/design-tokens.md) | [Theme System Architecture](../../learning/best-practices/white-labeling/theme-systems.md)

**Knowledge Base**: [Multi-Tenant Security](../../learning/knowledge-base/architecture/multi-tenant-security.md) | [Branding Consistency](../../learning/knowledge-base/patterns/branding-consistency.md) | [Performance Optimization](../../learning/knowledge-base/performance/multi-tenant-optimization.md)

**Templates**: [Multi-Tenant Templates](../../learning/templates/application/multi-tenant/) | [Theme Configuration Templates](../../learning/templates/application/theme-config/)

**Checklists**: [Multi-Tenant Security](../../learning/checklists/security-review.md) | [White-Label Deployment](../../learning/checklists/deployment-preparation.md)

**Related Standards**: [Architecture Standards](./architecture-standards.md) | [Security Compliance](./security-compliance.md) | [Quality Standards](./quality-standards.md) | [Operations](./operations.md)
