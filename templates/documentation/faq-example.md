# White-Labeling - Frequently Asked Questions

## Overview

This page answers the most common questions about white-labeling and theme customization.

**Last Updated**: 2024-11-29

**Version**: 1.0.0

## Table of Contents

- [Getting Started](#getting-started)
- [Usage](#usage)
- [Configuration](#configuration)
- [Troubleshooting](#troubleshooting)
- [Pricing and Licensing](#pricing-and-licensing)
- [Support](#support)

## Getting Started

### Q: What is white-labeling?

A: White-labeling allows you to customize the appearance and branding of your application for different tenants or customers. You can change colors, fonts, logos, and other branding elements without modifying the core application code.

**Related**: [White-Labeling Guide](https://docs.example.com/white-labeling)

---

### Q: Do I need to redeploy my application to change the theme?

A: No! Themes can be loaded at runtime from an API or configuration file. You can change themes without redeploying the application.

**Example**:

```typescript
// Load theme at runtime
async function loadTenantTheme(tenantId: string) {
  const response = await fetch(`/api/branding/themes/${tenantId}`);
  const theme = await response.json();
  applyTheme(theme);
}
```

**Related**: [Runtime Theme Configuration](https://docs.example.com/runtime-themes)

---

### Q: How do I get started with white-labeling?

A: Follow these steps:

1. Define your design tokens in a JSON file
2. Create a theme provider component
3. Use the theme in your components
4. Load the theme at application startup

**Related**: [Getting Started Guide](https://docs.example.com/white-labeling/getting-started)

---

### Q: Can I use white-labeling with my existing application?

A: Yes! White-labeling can be added to existing applications. You'll need to:
1. Extract branding values into design tokens
2. Replace hardcoded colors/fonts with token references
3. Add theme provider to your application
4. Update components to use theme values

**Related**: [Migration Guide](https://docs.example.com/white-labeling/migration)

---

## Usage

### Q: Can I have multiple themes for the same tenant?

A: Yes! You can support multiple themes (light/dark mode) for each tenant. Define multiple theme variants and let users switch between them.

**Comparison**:

| Approach | Use Case | Pros | Cons |
|----------|----------|------|------|
| Single theme | Simple branding | Easy to implement | Limited flexibility |
| Multiple themes | Light/dark mode | Better UX | More complex |
| Dynamic themes | User customization | Maximum flexibility | Requires validation |

---

### Q: How do I apply a theme to email templates?

A: Use template engines with token substitution:

```html
<html>
  <head>
    <style>
      body { font-family: {{typography.fontFamily}}; }
      .header { background-color: {{brand.primary}}; }
    </style>
  </head>
  <body>
    <div class="header">
      <img src="{{assets.logo}}" alt="Logo" />
    </div>
  </body>
</html>
```

---

### Q: Can I generate branded PDFs?

A: Yes! Use a PDF library with theme values:

```typescript
import PDFDocument from 'pdfkit';

function generateBrandedPDF(theme: Theme) {
  const doc = new PDFDocument();
  
  doc.fillColor(theme.brand.primary);
  doc.fontSize(24).text('Invoice');
  
  doc.image(theme.assets.logo, 50, 50, { width: 100 });
  
  return doc;
}
```

---

### Q: What's the difference between design tokens and CSS variables?

A: Design tokens are the source of truth (JSON/YAML), while CSS variables are how you use them in stylesheets. Tokens are language-agnostic, CSS variables are browser-specific.

**Limitations**:
- CSS variables only work in browsers
- Design tokens work across all platforms
- CSS variables have runtime overhead
- Design tokens are static

---

## Configuration

### Q: How do I define design tokens?

A: Create a JSON file with your branding values:

```json
{
  "brand": {
    "primary": "#007AFF",
    "secondary": "#5AC8FA"
  },
  "typography": {
    "fontFamily": "Inter, sans-serif",
    "fontSize": {
      "base": "16px"
    }
  }
}
```

---

### Q: Can I use environment variables for theme configuration?

A: Yes! Use environment variables to configure theme loading:

```bash
THEME_API_URL=https://api.example.com/themes
THEME_CACHE_TTL=3600
ENABLE_THEME_OVERRIDES=true
```

---

### Q: What are the default theme values?

A: Default values are:

| Setting | Default | Description |
|---------|---------|-------------|
| Primary Color | #007AFF | Main brand color |
| Secondary Color | #5AC8FA | Secondary brand color |
| Font Family | Inter, sans-serif | Default font |
| Font Size | 16px | Base font size |

---

### Q: Can I override theme values per tenant?

A: Yes! Define tenant-specific overrides:

```json
{
  "default": {
    "brand": { "primary": "#007AFF" }
  },
  "tenant-123": {
    "brand": { "primary": "#FF6B6B" }
  }
}
```

---

## Troubleshooting

### Q: My theme isn't applying to components. What should I do?

A: Check these things:

1. Verify ThemeProvider wraps your entire app
2. Check that useTheme hook is called within ThemeProvider
3. Verify theme object is not null
4. Check browser console for errors

**Solution**:

```tsx
// Correct: Provider wraps entire app
<ThemeProvider theme={theme}>
  <App />
</ThemeProvider>
```

---

### Q: CSS variables aren't updating when I change the theme. How do I fix this?

A: Checklist:

- [ ] Using `setProperty` to update CSS variables
- [ ] Updating the correct element (usually `:root`)
- [ ] CSS selectors using `var()` syntax
- [ ] Browser cache cleared

---

### Q: How do I debug theme issues?

A: Debug steps:

1. Check if theme is loaded
   ```javascript
   console.log('Current theme:', useTheme());
   ```

2. Verify CSS variables are set
   ```javascript
   console.log(getComputedStyle(document.documentElement).getPropertyValue('--brand-primary'));
   ```

3. Check browser DevTools for style overrides

---

### Q: Tenant-specific branding isn't working. What's the issue?

A: Workaround:

```typescript
// Verify tenant context before applying theme
const currentTenant = getCurrentTenant();
if (currentTenant.id !== tenantId) {
  throw new Error('Tenant mismatch');
}

const theme = await loadTheme(tenantId);
applyTheme(theme);
```

---

## Pricing and Licensing

### Q: Is white-labeling included in all plans?

A: White-labeling is included in these tiers:

| Tier | Price | Features |
|------|-------|----------|
| Starter | $29/mo | Basic theming |
| Professional | $99/mo | Advanced theming + custom fonts |
| Enterprise | Custom | Unlimited customization |

---

### Q: Can I use white-labeling with the free tier?

A: No, white-labeling is only available in paid plans. The free tier includes basic branding only.

---

### Q: What license do I need for white-labeling?

A: License types:

- **Community License**: Free for open-source projects
- **Commercial License**: For commercial use
- **Enterprise License**: For large-scale deployments

---

## Support

### Q: How do I get help with white-labeling?

A: Support channels:

- Email: support@example.com
- Chat: https://chat.example.com
- Phone: +1-555-0123

---

### Q: What are the support response times?

A: Response times:

- Urgent: 1 hour
- High: 4 hours
- Normal: 24 hours

---

### Q: Where can I find more resources?

A: Resources:

- [Documentation](https://docs.example.com)
- [Community Forum](https://forum.example.com)
- [GitHub Issues](https://github.com/example/issues)

---

## Didn't Find Your Answer?

If you didn't find the answer to your question:

1. **Search the documentation**: [https://docs.example.com](https://docs.example.com)
2. **Check the community forum**: [https://forum.example.com](https://forum.example.com)
3. **Search existing issues**: [https://github.com/example/issues](https://github.com/example/issues)
4. **Contact support**: [https://support.example.com](https://support.example.com)

---

**Last Updated**: 2024-11-29

**Version**: 1.0.0

**Maintained By**: Support Team
