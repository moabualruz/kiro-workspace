---
inclusion: always
---

# White-Labeling Standards Steering

**Purpose**: High-level guidance for implementing white-labeling and multi-tenant branding customization. For comprehensive details, see [White-Labeling Guide](../../best-practices/white-labeling/).

---

## Core Principles

1. **Design Tokens as Source of Truth**: All branding values (colors, typography, spacing, logos) must be defined in a single, language-agnostic token format. Never hardcode branding values in code or components.
2. **Runtime Customization**: Support runtime branding changes without recompilation or redeployment. Themes must be loadable from API, configuration files, or environment at startup.
3. **Multi-Tenant Isolation**: Ensure complete branding isolation between tenants. One tenant's theme cannot leak into another's. Validate tenant context on every branding operation.
4. **Consistency Across Platforms**: Maintain identical branding across web, mobile, email, PDF, and other channels. Use same token definitions everywhere.
5. **Scalability and Performance**: Design for efficient branding delivery at scale. Cache themes appropriately; minimize runtime token lookups; support bulk tenant operations.

---

## Quick Reference

| Aspect | Standard | Implementation | Link |
|--------|----------|-----------------|------|
| **Design Tokens** | Language-agnostic JSON/YAML format with all branding values | Define in `tokens.json` or `tokens.yaml`; include colors, typography, spacing, logos, icons | [Design Tokens Guide](../../best-practices/white-labeling/design-tokens.md) |
| **Component Theming** | Theme-aware components with context/provider pattern | React: Context API + Provider; Vue: provide/inject; Angular: service + dependency injection | [Component Theming Guide](../../best-practices/white-labeling/component-theming.md) |
| **CSS Custom Properties** | Runtime customization via CSS variables (--brand-primary, --brand-secondary, etc.) | Set on `:root` or component scope; update dynamically without recompile | [CSS Custom Properties Guide](../../best-practices/white-labeling/css-custom-properties.md) |
| **Runtime Configuration** | Load themes from API, local storage, or environment at startup | Fetch from `/api/branding/theme` or load from `config/themes/` directory; cache in memory | [Runtime Configuration Guide](../../best-practices/white-labeling/runtime-theme-configuration.md) |
| **Asset Management** | Organize logos, images, fonts, icons in tenant-specific directories | Structure: `assets/tenants/{tenant-id}/logos/`, `assets/tenants/{tenant-id}/fonts/` | [Asset Management Guide](../../best-practices/white-labeling/asset-management.md) |
| **Email/PDF Branding** | Branded templates for email and PDF generation | Use template engines (Handlebars, Jinja2) with token substitution; generate at request time | [Email/PDF Branding Guide](../../best-practices/white-labeling/email-pdf-branding.md) |

---

## Implementation Patterns

### Design Token Structure

All branding must be defined in a single token file (JSON or YAML):

```json
{
  "brand": {
    "primary": "#007AFF",
    "secondary": "#5AC8FA",
    "accent": "#FF2D55",
    "neutral": {
      "50": "#F9FAFB",
      "900": "#111827"
    }
  },
  "typography": {
    "fontFamily": "Inter, sans-serif",
    "fontSize": {
      "xs": "12px",
      "sm": "14px",
      "base": "16px",
      "lg": "18px"
    }
  },
  "spacing": {
    "xs": "4px",
    "sm": "8px",
    "md": "16px",
    "lg": "24px"
  },
  "assets": {
    "logo": "/assets/logo.svg",
    "favicon": "/assets/favicon.ico"
  }
}
```

### Multi-Tenant Theme Loading

**Pattern**: Load tenant theme at application startup or on tenant context change.

```typescript
// Load theme for tenant
async function loadTenantTheme(tenantId: string): Promise<Theme> {
  const response = await fetch(`/api/branding/themes/${tenantId}`);
  if (!response.ok) throw new Error(`Failed to load theme for tenant ${tenantId}`);
  return response.json();
}

// Apply theme to CSS variables
function applyTheme(theme: Theme): void {
  const root = document.documentElement;
  Object.entries(theme.brand).forEach(([key, value]) => {
    root.style.setProperty(`--brand-${key}`, value);
  });
}
```

### Component Theming Pattern

**React Example**:

```typescript
// Create theme context
const ThemeContext = createContext<Theme | null>(null);

// Provider component
export function ThemeProvider({ children, theme }: { children: ReactNode; theme: Theme }) {
  return <ThemeContext.Provider value={theme}>{children}</ThemeContext.Provider>;
}

// Hook for consuming theme
export function useTheme(): Theme {
  const theme = useContext(ThemeContext);
  if (!theme) throw new Error("useTheme must be used within ThemeProvider");
  return theme;
}

// Themed component
export function Button({ children }: { children: ReactNode }) {
  const theme = useTheme();
  return (
    <button style={{ backgroundColor: theme.brand.primary }}>
      {children}
    </button>
  );
}
```

### CSS Variables Pattern

**Apply theme to CSS variables**:

```css
:root {
  --brand-primary: #007AFF;
  --brand-secondary: #5AC8FA;
  --font-family: "Inter", sans-serif;
  --spacing-md: 16px;
}

.button {
  background-color: var(--brand-primary);
  font-family: var(--font-family);
  padding: var(--spacing-md);
}
```

---

## Decision Guide for AI Assistants

### When to Use Design Tokens

**Always use tokens** for:

- Brand colors (primary, secondary, accent, neutral)
- Typography (font family, sizes, weights, line heights)
- Spacing (margins, padding, gaps)
- Border radius and shadows
- Logo and favicon URLs
- Any value that might differ between tenants

**Never hardcode** branding values in components or styles.

### When to Load Themes

**Load at startup** when:

- Application initializes
- User logs in (tenant context changes)
- Tenant switches in multi-tenant UI

**Load on-demand** when:

- Generating email/PDF (fetch theme for recipient's tenant)
- Switching themes in admin panel
- Updating branding configuration

**Cache themes** when:

- Theme is loaded; store in memory or local storage
- Tenant context is stable (same tenant for session)
- Minimize API calls for frequently-accessed themes

### When to Validate Tenant Context

**Always validate** before:

- Applying a theme to UI
- Generating branded content (email, PDF)
- Serving branded assets
- Returning branding data in API responses

**Validation approach**:

1. Extract tenant ID from request context (JWT, session, URL)
2. Verify tenant ID matches requested theme
3. Verify user has access to tenant
4. Apply theme only after validation passes

### When to Support Runtime Theme Updates

**Support runtime updates** for:

- Admin panel theme customization
- A/B testing different themes
- Emergency branding changes
- Tenant-specific overrides

**Implementation**:

- Provide API endpoint to update theme: `PUT /api/branding/themes/{tenantId}`
- Broadcast theme changes to connected clients (WebSocket, Server-Sent Events)
- Update CSS variables dynamically without page reload
- Invalidate cached themes after update

### When to Generate Branded Content

**Generate at request time** for:

- Email templates (use template engine with token substitution)
- PDF documents (use PDF library with theme values)
- Dynamic images (use image generation library)

**Pre-generate and cache** for:

- Static branded assets (logos, icons)
- Frequently-used templates
- High-volume content (consider performance trade-offs)

---

## Common Patterns by Technology

| Technology | Pattern | Example |
|-----------|---------|---------|
| **React** | Context API + Provider + useTheme hook | See Component Theming Pattern above |
| **Vue** | provide/inject + composable | `provide('theme', theme); const theme = inject('theme')` |
| **Angular** | Service + dependency injection | `constructor(private themeService: ThemeService)` |
| **TypeScript/Node** | Singleton theme manager | `ThemeManager.getInstance().getTheme(tenantId)` |
| **CSS** | CSS custom properties (variables) | `var(--brand-primary)` in stylesheets |
| **Email** | Template engine (Handlebars, Jinja2) | `<img src="{{theme.assets.logo}}" />` |
| **PDF** | PDF library with theme values | Pass theme object to PDF generator |

---

## Validation Checklist

Before implementing white-labeling:

- [ ] Design tokens defined in single source file (JSON/YAML)
- [ ] All branding values use tokens (no hardcoded colors/fonts)
- [ ] Theme loading implemented (API, config file, or environment)
- [ ] Multi-tenant isolation enforced (tenant context validated)
- [ ] CSS variables set dynamically from tokens
- [ ] Components use theme context/provider pattern
- [ ] Runtime theme updates supported (if required)
- [ ] Email/PDF templates use token substitution
- [ ] Assets organized by tenant (if multi-tenant)
- [ ] Theme caching implemented (performance optimization)
- [ ] Tenant context validation on all branding operations
- [ ] Documentation includes theme structure and loading process

---

## Common Pitfalls to Avoid

- ❌ Hardcoding branding values in components; use tokens instead
- ❌ Storing themes in component state without caching; fetch once and reuse
- ❌ Skipping tenant context validation; always verify tenant before applying theme
- ❌ Mixing token definitions across files; maintain single source of truth
- ❌ Applying themes synchronously on every render; cache and update only when needed
- ❌ Forgetting to update CSS variables when theme changes; use dynamic setProperty
- ❌ Storing sensitive branding data in local storage; use secure session storage
- ❌ Not supporting theme fallbacks; provide sensible defaults if theme load fails

---

## See Also

- **White-Labeling Best Practices**: [best-practices/white-labeling/](../../best-practices/white-labeling/)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md)
- **Security and Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [White-Labeling Guide](../../best-practices/white-labeling/).**
