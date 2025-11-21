# White-Labeling Standards

## Overview

This steering document establishes workspace-wide standards for implementing white-labeling and multi-tenant branding customization. These standards ensure consistent, maintainable, and scalable white-label implementations across all projects.

## Core Principle

**White-labeled applications must support runtime branding customization through design tokens, themes, and configuration.**

## Key Standards

### 1. Design Tokens

**Standard**: [best-practices/white-labeling/design-tokens.md](../../best-practices/white-labeling/design-tokens.md)

**Key Concepts**:

- Design tokens are the single source of truth for design decisions
- Tokens include colors, typography, spacing, shadows, etc.
- Tokens should be language-agnostic and tool-independent
- Tokens enable consistent branding across platforms

**Token Structure**:

```json
{
  "color": {
    "primary": "#007AFF",
    "secondary": "#5AC8FA",
    "background": "#FFFFFF",
    "text": "#000000"
  },
  "typography": {
    "fontFamily": "Inter, sans-serif",
    "fontSize": {
      "small": "12px",
      "medium": "16px",
      "large": "20px"
    }
  },
  "spacing": {
    "xs": "4px",
    "sm": "8px",
    "md": "16px",
    "lg": "24px"
  }
}
```

**Guidance for AI Assistants**:

- Use design tokens for all styling decisions
- Suggest token-based customization
- Generate token files for new brands

### 2. Component Theming

**Standard**: [best-practices/white-labeling/component-theming.md](../../best-practices/white-labeling/component-theming.md)

**Key Requirements**:

- Components should accept theme props
- Theming should be composable and hierarchical
- Support light and dark themes
- Allow runtime theme switching

**Implementation Patterns**:

- **React**: Context API + CSS-in-JS
- **Vue**: Provide/Inject + CSS variables
- **Flutter**: Theme data + Theme widget
- **Web**: CSS custom properties

**Guidance for AI Assistants**:

- Generate themeable components
- Suggest theme composition patterns
- Create theme provider implementations

### 3. CSS Custom Properties

**Standard**: [best-practices/white-labeling/css-custom-properties.md](../../best-practices/white-labeling/css-custom-properties.md)

**Key Benefits**:

- Runtime customization without recompilation
- Cascading and inheritance support
- Easy fallback values
- Browser-native support

**Usage Pattern**:

```css
:root {
  --color-primary: #007AFF;
  --color-secondary: #5AC8FA;
  --font-family: 'Inter', sans-serif;
  --spacing-unit: 8px;
}

.button {
  background-color: var(--color-primary);
  font-family: var(--font-family);
  padding: calc(var(--spacing-unit) * 2);
}
```

**Guidance for AI Assistants**:

- Use CSS custom properties for all theming
- Generate CSS variable definitions
- Suggest CSS variable naming conventions

### 4. Runtime Theme Configuration

**Standard**: [best-practices/white-labeling/runtime-theme-configuration.md](../../best-practices/white-labeling/runtime-theme-configuration.md)

**Configuration Sources**:

- **API**: Fetch theme from backend
- **Local Storage**: Cache theme locally
- **URL Parameters**: Override theme via URL
- **Environment Variables**: Set default theme

**Implementation Pattern**:

```typescript
// Fetch theme from API
const theme = await fetch(`/api/tenants/${tenantId}/theme`).then(r => r.json());

// Apply theme to document
Object.entries(theme).forEach(([key, value]) => {
  document.documentElement.style.setProperty(`--${key}`, value);
});
```

**Guidance for AI Assistants**:

- Suggest runtime configuration approaches
- Generate theme loading code
- Create theme application utilities

### 5. Asset Management

**Standard**: [best-practices/white-labeling/asset-management.md](../../best-practices/white-labeling/asset-management.md)

**Asset Types**:

- Logos (primary, secondary, favicon)
- Images (backgrounds, illustrations)
- Fonts (custom typefaces)
- Icons (branded icon sets)

**Asset Organization**:

```
assets/
├── logos/
│   ├── primary.svg
│   ├── secondary.svg
│   └── favicon.ico
├── images/
│   ├── background.jpg
│   └── hero.png
├── fonts/
│   ├── custom-font.woff2
│   └── custom-font.woff
└── icons/
    ├── icon-1.svg
    └── icon-2.svg
```

**Guidance for AI Assistants**:

- Suggest asset organization patterns
- Generate asset loading code
- Create asset management utilities

### 6. Email and PDF Branding

**Standard**: [best-practices/white-labeling/email-pdf-branding.md](../../best-practices/white-labeling/email-pdf-branding.md)

**Email Branding**:

- Use inline CSS for email compatibility
- Include branded header/footer
- Use brand colors and fonts
- Embed logo as image

**PDF Branding**:

- Use branded header/footer
- Include company logo
- Apply brand colors
- Use brand fonts

**Implementation Tools**:

- **Email**: Handlebars, Mjml, Nunjucks
- **PDF**: PDFKit, ReportLab, wkhtmltopdf

**Guidance for AI Assistants**:

- Generate branded email templates
- Create branded PDF generators
- Suggest template customization points

### 7. Flutter Theme Switching

**Standard**: [best-practices/white-labeling/flutter-theme-switching.md](../../best-practices/white-labeling/flutter-theme-switching.md)

**Flutter Theme Implementation**:

```dart
ThemeData createBrandTheme(BrandConfig config) {
  return ThemeData(
    primaryColor: config.primaryColor,
    accentColor: config.accentColor,
    fontFamily: config.fontFamily,
    textTheme: TextTheme(
      headline1: TextStyle(
        fontSize: 32,
        fontWeight: FontWeight.bold,
        color: config.textColor,
      ),
    ),
  );
}
```

**Runtime Theme Switching**:

```dart
MaterialApp(
  theme: createBrandTheme(brandConfig),
  home: MyApp(),
)
```

**Guidance for AI Assistants**:

- Generate Flutter theme data
- Create theme switching implementations
- Suggest Flutter theming patterns

### 8. Custom Domain Mapping

**Standard**: [best-practices/white-labeling/custom-domain-mapping.md](../../best-practices/white-labeling/custom-domain-mapping.md)

**Domain Mapping Strategy**:

- Map custom domains to tenant instances
- Support subdomain routing (tenant.example.com)
- Support custom domain routing (custom.com)
- Implement DNS validation

**Implementation Pattern**:

```typescript
// Resolve tenant from domain
function getTenantFromDomain(hostname: string): string {
  if (hostname.endsWith('example.com')) {
    return hostname.split('.')[0]; // subdomain
  }
  // Look up custom domain mapping
  return customDomainMap[hostname];
}
```

**Guidance for AI Assistants**:

- Suggest domain mapping strategies
- Generate domain resolution code
- Create DNS validation utilities

## White-Labeling Architecture

### Multi-Tenant Considerations

- **Data Isolation**: Ensure tenant data is isolated
- **Branding Isolation**: Each tenant has independent branding
- **Performance**: Minimize branding lookup overhead
- **Caching**: Cache branding data appropriately

### Scalability Patterns

- **Centralized**: Single branding service
- **Distributed**: Branding cached at edge
- **Hybrid**: Combination of centralized and distributed

## Implementation Checklist

- [ ] Define design tokens for all brands
- [ ] Implement component theming
- [ ] Set up CSS custom properties
- [ ] Create runtime theme configuration
- [ ] Organize and manage assets
- [ ] Implement email/PDF branding
- [ ] Set up custom domain mapping
- [ ] Create branding management UI
- [ ] Document branding customization
- [ ] Test branding across platforms

## Related Documentation

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Code Quality Standards**: [.kiro/steering/code-quality-standards.md](./code-quality-standards.md)
- **Security Standards**: [.kiro/steering/security-standards.md](./security-standards.md)

## Tools and Resources

### Design Token Tools

- Figma Tokens
- Style Dictionary
- Token Studio
- Theo

### Theming Libraries

- **React**: Styled Components, Emotion, Material-UI
- **Vue**: Vuetify, Tailwind CSS
- **Flutter**: Flutter Theme
- **Web**: CSS Custom Properties

### Asset Management

- CDN (Cloudflare, AWS CloudFront)
- Asset versioning
- Image optimization
- Font hosting

## Continuous Improvement

White-labeling standards should be reviewed:

- **Per Release**: Review branding changes
- **Quarterly**: Review theming effectiveness
- **Annually**: Evaluate new theming patterns

## Questions and Clarification

For questions about white-labeling standards:

1. Check the relevant standard document
2. Review examples in existing white-label implementations
3. Consult during design review
4. Propose improvements through workspace discussions
