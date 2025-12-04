---
inclusion: always
---

# White-Labeling Standards Steering

**Purpose**: High-level guidance for implementing white-labeling and multi-tenant branding customization. Ensures consistent, scalable, and secure branding across all platforms and tenants. For comprehensive details, see [White-Labeling Guide](../../best-practices/white-labeling/).

---

## Core Principles

1. **Design Tokens as Source of Truth**: All branding values must be defined in a single, language-agnostic token format (JSON/YAML). Never hardcode branding values in code.
2. **Runtime Customization**: Support runtime branding changes without recompilation or redeployment. Enable theme switching without application restart.
3. **Multi-Tenant Isolation**: Ensure complete branding isolation between tenants. One tenant's theme cannot leak into another's. Validate tenant access to themes at every boundary.
4. **Consistency Across Platforms**: Maintain identical branding across web, mobile, email, PDF, and other channels. Use the same token definitions for all platforms.
5. **Scalability and Performance**: Design for efficient branding delivery at scale. Cache themes appropriately; minimize runtime token lookups. Use CDN for theme assets.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Design Tokens** | Language-agnostic JSON/YAML format with all branding values | All branding definitions; single source of truth |
| **Component Theming** | Theme-aware components with context/provider pattern | All UI components; enable runtime theme switching |
| **Tenant Isolation** | Tenant ID in theme path; validate access at boundaries; separate caches per tenant | Multi-tenant systems; all theme loading operations |
| **Runtime Configuration** | Load themes from API, local storage, or environment; support hot-reload | Application startup; user preference changes |

---

## Decision Criteria

### When to Use Design Tokens

✅ **Use design tokens for**:
- Any branding value (colors, fonts, spacing, shadows, borders)
- Values that may vary by tenant or theme
- Values used in multiple places
- Values that need to be customizable

❌ **Never hardcode**:
- Brand colors or color palettes
- Font families or sizes
- Spacing or sizing values
- Border radius or shadows
- Any value that could be customized per tenant

### When to Cache Themes

✅ **Cache**:
- Theme definitions (with TTL)
- Compiled/processed themes
- Per-tenant theme variants

❌ **Don't cache**:
- User-specific overrides (load fresh)
- Frequently changing themes (use shorter TTL)
- Sensitive branding data (validate on load)

---

## See Also

- **White-Labeling Best Practices**: [best-practices/white-labeling/](../../best-practices/white-labeling/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns and module organization
- **Security and Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md) - Security patterns and tenant isolation
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Quality enforcement and testing
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md) - Operational procedures and configuration management

---

**For detailed guidance, examples, implementation details, and best practices, see the [White-Labeling Guide](../../best-practices/white-labeling/).**
