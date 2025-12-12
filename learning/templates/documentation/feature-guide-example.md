# White-Labeling Guide

## Overview

White-labeling allows you to customize the appearance and branding of your application for different tenants or customers. This feature enables you to maintain a single codebase while providing unique branding experiences for each tenant.

**Status**: Stable

**Introduced in**: v2.0.0

**Last Updated**: 2024-11-29

### Key Benefits

- Maintain a single codebase for multiple branded applications
- Customize colors, fonts, logos, and other branding elements per tenant
- Support runtime theme changes without redeployment
- Ensure consistent branding across all platforms (web, mobile, email, PDF)
- Reduce development and maintenance costs

### When to Use

Use white-labeling when you need to:
- Serve multiple customers with different branding
- Support multi-tenant applications with tenant-specific themes
- Allow customers to customize their application appearance
- Maintain brand consistency across different channels

## Table of Contents

1. [Getting Started](#getting-started)
2. [Use Cases](#use-cases)
3. [Configuration](#configuration)
4. [Examples](#examples)
5. [Best Practices](#best-practices)
6. [Troubleshooting](#troubleshooting)
7. [Advanced Topics](#advanced-topics)

## Getting Started

### Prerequisites

Before using white-labeling, ensure you have:

- React 18+ or Vue 3+ (for frontend)
- Node.js 16+ (for development)
- Understanding of CSS custom properties (variables)
- Basic knowledge of design tokens

### Installation

White-labeling is built into the framework. No additional installation is required.

**Step 1**: Define your design tokens

Create a `tokens.json` file with your branding values:

```json
{
  "brand": {
    "primary": "#007AFF",
    "secondary": "#5AC8FA",
    "accent": "#FF2D55"
  },
  "typography": {
    "fontFamily": "Inter, sans-serif",
    "fontSize": {
      "base": "16px",
      "lg": "18px"
    }
  }
}
```

**Step 2**: Load the theme at application startup

```typescript
import { loadTenantTheme } from '@app/theming';

async function initializeApp() {
  const tenantId = getTenantIdFromContext();
  const theme = await loadTenantTheme(tenantId);
  applyTheme(theme);
}
```

**Step 3**: Use theme values in your components

```tsx
import { useTheme } from '@app/theming';

export function Button() {
  const theme = useTheme();
  return (
    <button style={{ backgroundColor: theme.brand.primary }}>
      Click me
    </button>
  );
}
```

### Basic Setup

To set up white-labeling in your application:

```typescript
// 1. Create theme context
import React, { createContext, useContext } from 'react';

const ThemeContext = createContext<Theme | null>(null);

// 2. Create provider component
export function ThemeProvider({ children, theme }: Props) {
  return (
    <ThemeContext.Provider value={theme}>
      {children}
    </ThemeContext.Provider>
  );
}

// 3. Create hook for consuming theme
export function useTheme(): Theme {
  const theme = useContext(ThemeContext);
  if (!theme) throw new Error('useTheme must be used within ThemeProvider');
  return theme;
}

// 4. Wrap your app with provider
<ThemeProvider theme={tenantTheme}>
  <App />
</ThemeProvider>
```

## Use Cases

### Use Case 1: Multi-Tenant SaaS Application

**Scenario**: You're building a SaaS platform where each customer wants their own branding

**Benefits**:
- Each customer sees their own logo and colors
- Customers feel like they're using a dedicated application
- Reduces need for separate deployments per customer

**When to use**: When serving multiple customers with different branding requirements

**Example**:

```typescript
// Load theme for tenant
async function initializeTenant(tenantId: string) {
  const response = await fetch(`/api/branding/themes/${tenantId}`);
  const theme = await response.json();
  
  // Apply theme to CSS variables
  const root = document.documentElement;
  Object.entries(theme.brand).forEach(([key, value]) => {
    root.style.setProperty(`--brand-${key}`, value);
  });
}

// Use in components
export function Header() {
  return (
    <header style={{ backgroundColor: 'var(--brand-primary)' }}>
      <img src="var(--brand-logo)" alt="Logo" />
    </header>
  );
}
```

### Use Case 2: A/B Testing Different Themes

**Scenario**: You want to test different color schemes with different user groups

**Benefits**:
- Test design changes without affecting all users
- Gather data on which theme performs better
- Gradually roll out design changes

**When to use**: When experimenting with design changes or gathering user feedback

**Example**:

```typescript
// Determine theme based on user segment
function getThemeForUser(user: User): Theme {
  if (user.segment === 'beta-testers') {
    return themes.newDesign;
  }
  return themes.current;
}

// Apply theme
const theme = getThemeForUser(currentUser);
applyTheme(theme);
```

### Use Case 3: Email and PDF Branding

**Scenario**: You need to send branded emails and generate branded PDFs

**Benefits**:
- Consistent branding across all communication channels
- Automated branding without manual design work
- Easy to update branding across all channels

**When to use**: When generating branded content (emails, PDFs, invoices)

**Example**:

```typescript
// Generate branded email
function generateBrandedEmail(tenant: Tenant, content: string): string {
  const template = `
    <html>
      <head>
        <style>
          body { font-family: ${tenant.theme.typography.fontFamily}; }
          .header { background-color: ${tenant.theme.brand.primary}; }
          .logo { content: url(${tenant.theme.assets.logo}); }
        </style>
      </head>
      <body>
        <div class="header">
          <img class="logo" alt="Logo" />
        </div>
        <div class="content">${content}</div>
      </body>
    </html>
  `;
  return template;
}
```

## Configuration

### Configuration Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| primaryColor | string | #007AFF | Primary brand color |
| secondaryColor | string | #5AC8FA | Secondary brand color |
| accentColor | string | #FF2D55 | Accent color for highlights |
| fontFamily | string | Inter, sans-serif | Primary font family |
| logoUrl | string | /logo.svg | URL to brand logo |
| faviconUrl | string | /favicon.ico | URL to favicon |

### Basic Configuration

Define your theme in a JSON file:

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

### Advanced Configuration

Support multiple theme variants:

```json
{
  "themes": {
    "light": {
      "brand": { "primary": "#007AFF" },
      "background": "#FFFFFF"
    },
    "dark": {
      "brand": { "primary": "#0A84FF" },
      "background": "#000000"
    }
  },
  "overrides": {
    "tenant-123": {
      "brand": { "primary": "#FF6B6B" }
    }
  }
}
```

### Environment Variables

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| THEME_API_URL | string | /api/themes | URL to theme API |
| THEME_CACHE_TTL | number | 3600 | Theme cache TTL in seconds |
| ENABLE_THEME_OVERRIDES | boolean | true | Allow tenant-specific overrides |

## Examples

### Example 1: React Component with Theme

Complete React component using white-labeling:

**Code**:

```tsx
import React from 'react';
import { useTheme } from '@app/theming';

interface ButtonProps {
  children: React.ReactNode;
  onClick?: () => void;
  variant?: 'primary' | 'secondary';
}

export const Button: React.FC<ButtonProps> = ({
  children,
  onClick,
  variant = 'primary'
}) => {
  const theme = useTheme();
  
  const backgroundColor = variant === 'primary'
    ? theme.brand.primary
    : theme.brand.secondary;
  
  return (
    <button
      onClick={onClick}
      style={{
        backgroundColor,
        color: '#FFFFFF',
        padding: theme.spacing.md,
        fontFamily: theme.typography.fontFamily,
        fontSize: theme.typography.fontSize.base,
        border: 'none',
        borderRadius: '4px',
        cursor: 'pointer'
      }}
    >
      {children}
    </button>
  );
};
```

**Output**:

A button component that automatically uses the tenant's brand colors and typography.

**Explanation**:

The component uses the `useTheme` hook to access the current theme and applies the brand colors and typography. When the theme changes, the component automatically re-renders with the new values.

### Example 2: CSS Variables Approach

Using CSS custom properties for simpler styling:

**Code**:

```css
:root {
  --brand-primary: #007AFF;
  --brand-secondary: #5AC8FA;
  --font-family: "Inter", sans-serif;
  --spacing-md: 16px;
}

.button {
  background-color: var(--brand-primary);
  color: white;
  padding: var(--spacing-md);
  font-family: var(--font-family);
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

.button:hover {
  background-color: var(--brand-secondary);
}
```

**Output**:

Styled button that uses CSS variables for theming.

**Explanation**:

CSS variables allow you to define theme values once and reuse them throughout your stylesheets. When you update the CSS variable, all elements using it automatically update.

### Example 3: Dynamic Theme Loading

Load and apply theme at runtime:

**Code**:

```typescript
async function loadAndApplyTheme(tenantId: string) {
  try {
    // Fetch theme from API
    const response = await fetch(`/api/branding/themes/${tenantId}`);
    if (!response.ok) throw new Error('Failed to load theme');
    
    const theme = await response.json();
    
    // Apply to CSS variables
    const root = document.documentElement;
    Object.entries(theme.brand).forEach(([key, value]) => {
      root.style.setProperty(`--brand-${key}`, value);
    });
    
    // Apply to typography
    Object.entries(theme.typography).forEach(([key, value]) => {
      root.style.setProperty(`--typography-${key}`, value);
    });
    
    console.log('Theme applied successfully');
  } catch (error) {
    console.error('Failed to apply theme:', error);
    // Fall back to default theme
  }
}

// Call on app initialization
loadAndApplyTheme(getTenantId());
```

**Output**:

Theme is loaded from API and applied to the application.

**Explanation**:

This approach fetches the theme from an API endpoint and applies it to CSS variables. This allows you to change themes without redeploying the application.

## Best Practices

### 1. Use Design Tokens as Single Source of Truth

Define all branding values in a single token file and reference them everywhere.

**Do**:

```json
{
  "brand": {
    "primary": "#007AFF"
  }
}
```

```css
.button {
  background-color: var(--brand-primary);
}
```

**Don't**:

```css
.button {
  background-color: #007AFF;
}

.header {
  background-color: #007AFF;
}

.link {
  color: #007AFF;
}
```

### 2. Validate Tenant Context Before Applying Theme

Always verify the tenant before applying their theme to prevent cross-tenant contamination.

**Do**:

```typescript
async function applyTenantTheme(tenantId: string) {
  // Verify tenant context
  const currentTenant = getCurrentTenant();
  if (currentTenant.id !== tenantId) {
    throw new Error('Tenant mismatch');
  }
  
  const theme = await loadTheme(tenantId);
  applyTheme(theme);
}
```

**Don't**:

```typescript
async function applyTenantTheme(tenantId: string) {
  // No validation - could apply wrong theme
  const theme = await loadTheme(tenantId);
  applyTheme(theme);
}
```

### 3. Cache Themes for Performance

Cache loaded themes to avoid repeated API calls.

**Do**:

```typescript
const themeCache = new Map<string, Theme>();

async function loadTheme(tenantId: string): Promise<Theme> {
  if (themeCache.has(tenantId)) {
    return themeCache.get(tenantId)!;
  }
  
  const theme = await fetchTheme(tenantId);
  themeCache.set(tenantId, theme);
  return theme;
}
```

**Don't**:

```typescript
async function loadTheme(tenantId: string): Promise<Theme> {
  // Fetches every time - inefficient
  return await fetchTheme(tenantId);
}
```

## Troubleshooting

### Common Issues

#### Issue: Theme Not Applying to Components

**Symptoms**: Components don't show the correct brand colors

**Cause**: Theme provider not wrapping components or theme context not available

**Solution**:

1. Verify ThemeProvider wraps your entire app
2. Check that useTheme hook is called within ThemeProvider
3. Verify theme object is not null
4. Check browser console for errors

**Example**:

```tsx
// Correct: Provider wraps entire app
<ThemeProvider theme={theme}>
  <App />
</ThemeProvider>

// Wrong: Provider only wraps part of app
<App>
  <ThemeProvider theme={theme}>
    <SomeComponent />
  </ThemeProvider>
</App>
```

#### Issue: CSS Variables Not Updating

**Symptoms**: CSS variables show old values after theme change

**Cause**: CSS variables not being updated when theme changes

**Solution**:

1. Ensure you're using `setProperty` to update CSS variables
2. Verify you're updating the correct element (usually `:root`)
3. Check that CSS selectors are using `var()` syntax
4. Clear browser cache if values seem stale

**Example**:

```typescript
// Correct: Update CSS variables
const root = document.documentElement;
root.style.setProperty('--brand-primary', newColor);

// Wrong: Just changing JavaScript variable
let brandPrimary = newColor; // CSS won't update
```

### Getting Help

If you encounter issues not covered here:

1. **Check the FAQ** at https://docs.example.com/white-labeling/faq
2. **Search existing issues** at https://github.com/example/docs/issues
3. **Create a new issue** with:
   - Clear description of the problem
   - Steps to reproduce
   - Expected vs actual behavior
   - Your environment (OS, browser, version, etc.)
4. **Contact support** at support@example.com

## Advanced Topics

### Topic 1: Multi-Theme Support

Support multiple themes (light/dark mode) simultaneously:

```typescript
interface ThemeVariant {
  light: Theme;
  dark: Theme;
}

function getTheme(variant: 'light' | 'dark'): Theme {
  return themes[variant];
}

// Switch themes
function switchTheme(variant: 'light' | 'dark') {
  const theme = getTheme(variant);
  applyTheme(theme);
}
```

### Topic 2: Theme Inheritance

Allow themes to inherit from base themes:

```json
{
  "base": {
    "brand": { "primary": "#007AFF" }
  },
  "tenant-123": {
    "extends": "base",
    "brand": { "primary": "#FF6B6B" }
  }
}
```

### Performance Optimization

- Cache themes in memory to avoid repeated API calls
- Use CSS variables instead of inline styles for better performance
- Lazy load theme assets (logos, fonts) only when needed
- Implement theme preloading for faster theme switches

### Security Considerations

- Validate all theme values to prevent CSS injection
- Sanitize user-provided theme values
- Use Content Security Policy (CSP) headers to restrict style sources
- Never expose sensitive data in theme values

## Related Documentation

- [Design Tokens Guide](https://docs.example.com/design-tokens)
- [CSS Custom Properties](https://developer.mozilla.org/en-US/docs/Web/CSS/--*)
- [Multi-Tenant Architecture](https://docs.example.com/multi-tenancy)
- [Changelog](https://docs.example.com/changelog)

---

**Last Updated**: 2024-11-29

**Version**: 2.0.0

**Maintained By**: Design Systems Team

**Status**: Stable
