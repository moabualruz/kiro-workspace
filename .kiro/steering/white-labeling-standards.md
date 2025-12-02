---
inclusion: always
---

# White-Labeling Standards Steering

**Purpose**: High-level guidance for implementing white-labeling and multi-tenant branding customization. Ensures consistent, scalable, and secure branding across all platforms and tenants. For comprehensive details, see [White-Labeling Guide](../../best-practices/white-labeling/).

---

## Core Principles

1. **Design Tokens as Source of Truth**: All branding values must be defined in a single, language-agnostic token format (JSON/YAML). Never hardcode branding values in code. Tokens are the single source of truth for all branding decisions.

2. **Runtime Customization**: Support runtime branding changes without recompilation or redeployment. Themes must be loadable from API, configuration files, or environment. Enable theme switching without application restart.

3. **Multi-Tenant Isolation**: Ensure complete branding isolation between tenants. One tenant's theme cannot leak into another's. Implement tenant-aware theme loading and caching. Validate tenant access to themes at every boundary.

4. **Consistency Across Platforms**: Maintain identical branding across web, mobile, email, PDF, and other channels. Use the same token definitions for all platforms. Platform-specific implementations must produce visually identical results.

5. **Scalability and Performance**: Design for efficient branding delivery at scale. Cache themes appropriately; minimize runtime token lookups. Use CDN for theme assets. Implement lazy loading for large theme definitions.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Design Tokens** | Language-agnostic JSON/YAML format with all branding values (colors, fonts, spacing, etc.) | All branding definitions; single source of truth |
| **Component Theming** | Theme-aware components with context/provider pattern; accept theme tokens as props | All UI components; enable runtime theme switching |
| **Tenant Isolation** | Tenant ID in theme path; validate access at boundaries; separate caches per tenant | Multi-tenant systems; all theme loading operations |
| **Runtime Configuration** | Load themes from API, local storage, or environment; support hot-reload | Application startup; user preference changes |

---

## Decision Criteria

### When to Use Design Tokens vs Hardcoded Values

✅ **Use design tokens**:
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

### When to Load Themes

✅ **Load at startup**:
- Application initialization
- User login (load user's preferred theme)
- Tenant context established

✅ **Load on demand**:
- User switches theme
- Tenant configuration changes
- New theme becomes available

✅ **Cache**:
- Theme definitions (with TTL)
- Compiled/processed themes
- Per-tenant theme variants

❌ **Never**:
- Load theme on every render
- Load theme without caching
- Load theme without validating tenant access
- Merge themes from multiple tenants

### When to Implement Theme Switching

✅ **Support switching**:
- User preference changes
- Tenant branding updates
- A/B testing different themes
- Accessibility theme variants (high contrast, etc.)

✅ **Preserve state**:
- Remember user's theme preference
- Persist to local storage or user profile
- Restore on next session

❌ **Never**:
- Require application restart for theme changes
- Lose user's theme preference
- Allow theme switching without validation
- Switch themes without updating all components

---

## Implementation Checklist

Before implementing white-labeling:

- [ ] Design tokens are defined in JSON/YAML format
- [ ] All branding values are in tokens (no hardcoded colors, fonts, etc.)
- [ ] Tokens are language-agnostic and platform-independent
- [ ] Theme loading validates tenant access
- [ ] Themes are cached with appropriate TTL
- [ ] Theme switching works without application restart
- [ ] All platforms use identical token definitions
- [ ] Tenant isolation is enforced at all boundaries
- [ ] Theme loading has error handling and fallbacks
- [ ] Performance is acceptable for theme loading and switching

---

## Common Pitfalls to Avoid

| Pitfall | Problem | Solution |
|---------|---------|----------|
| **Hardcoded branding values** | Can't customize per tenant; requires code changes | Move all values to design tokens |
| **Theme loading on every render** | Performance degradation; excessive API calls | Cache themes with appropriate TTL |
| **Missing tenant validation** | Tenant A can access Tenant B's theme | Validate tenant ID at every theme boundary |
| **Inconsistent tokens across platforms** | Different branding on web vs mobile | Use same token definitions for all platforms |
| **No theme caching** | Slow theme loading; high API load | Implement multi-level caching (memory, storage, CDN) |
| **Theme switching requires restart** | Poor user experience | Support hot-reload of themes |
| **Merged themes from multiple tenants** | Branding leaks between tenants | Load single tenant theme; never merge |
| **No fallback theme** | Application breaks if theme loading fails | Provide built-in default theme |

---

## Tenant Isolation Pattern

```
Theme Loading Flow:
1. Validate tenant ID from context
2. Check tenant cache for theme
3. If not cached, load from API/storage
4. Validate theme belongs to tenant
5. Cache with tenant ID as key
6. Return theme to components
```

**Key Requirements**:
- Tenant ID must be validated at every step
- Cache keys must include tenant ID
- Theme loading must fail safely if tenant validation fails
- Never merge themes from different tenants

---

## Token Structure Example

```yaml
# tokens.yaml
colors:
  primary: "#007AFF"
  secondary: "#5AC8FA"
  background: "#FFFFFF"
  text: "#000000"

typography:
  fontFamily: "Inter, sans-serif"
  fontSize:
    small: "12px"
    base: "14px"
    large: "16px"

spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "24px"
```

All platforms (web, mobile, email, PDF) use the same token definitions.

---

## See Also

- **White-Labeling Best Practices**: [best-practices/white-labeling/](../../best-practices/white-labeling/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns and module organization
- **Security and Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md) - Security patterns and tenant isolation
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Quality enforcement and testing
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md) - Operational procedures and configuration management

---

**For detailed guidance, examples, implementation details, and best practices, see the [White-Labeling Guide](../../best-practices/white-labeling/).**
