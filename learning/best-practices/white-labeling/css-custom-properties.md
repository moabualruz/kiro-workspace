# CSS Custom Properties for Web Theming

## Overview

CSS custom properties (CSS variables) provide a powerful mechanism for implementing dynamic theming in web applications. This guide covers best practices for using CSS custom properties to create scalable, maintainable theme systems.

## Fundamentals

### Declaring Custom Properties

```css
:root {
  /* Colors */
  --color-primary: #007AFF;
  --color-secondary: #5AC8FA;
  --color-accent: #FF2D55;
  --color-error: #FF3B30;
  --color-success: #34C759;
  --color-warning: #FF9500;
  
  /* Backgrounds */
  --color-background: #FFFFFF;
  --color-surface: #F5F5F5;
  --color-surface-variant: #EFEFEF;
  
  /* Text */
  --color-text-primary: #000000;
  --color-text-secondary: #666666;
  --color-text-tertiary: #999999;
  
  /* Spacing */
  --spacing-unit: 8px;
  --spacing-xs: calc(var(--spacing-unit) * 0.5);
  --spacing-sm: var(--spacing-unit);
  --spacing-md: calc(var(--spacing-unit) * 2);
  --spacing-lg: calc(var(--spacing-unit) * 3);
  --spacing-xl: calc(var(--spacing-unit) * 4);
  
  /* Typography */
  --font-family-base: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  --font-family-mono: 'Monaco', 'Courier New', monospace;
  --font-size-xs: 12px;
  --font-size-sm: 14px;
  --font-size-base: 16px;
  --font-size-lg: 18px;
  --font-size-xl: 20px;
  --font-size-2xl: 24px;
  --font-weight-light: 300;
  --font-weight-normal: 400;
  --font-weight-semibold: 600;
  --font-weight-bold: 700;
  
  /* Border Radius */
  --border-radius-sm: 4px;
  --border-radius-md: 8px;
  --border-radius-lg: 12px;
  --border-radius-full: 9999px;
  
  /* Shadows */
  --shadow-sm: 0 1px 3px rgba(0, 0, 0, 0.1);
  --shadow-md: 0 4px 6px rgba(0, 0, 0, 0.1);
  --shadow-lg: 0 10px 15px rgba(0, 0, 0, 0.1);
  --shadow-xl: 0 20px 25px rgba(0, 0, 0, 0.1);
  
  /* Transitions */
  --transition-fast: 150ms ease-in-out;
  --transition-base: 250ms ease-in-out;
  --transition-slow: 350ms ease-in-out;
}
```

### Using Custom Properties

```css
.button {
  background-color: var(--color-primary);
  color: var(--color-text-primary);
  padding: var(--spacing-md) var(--spacing-lg);
  border-radius: var(--border-radius-md);
  font-family: var(--font-family-base);
  font-size: var(--font-size-base);
  transition: background-color var(--transition-base);
}

.button:hover {
  background-color: var(--color-primary-dark, #0051D5);
}
```

## Dark Mode Implementation

### Media Query Approach

```css
/* Light mode (default) */
:root {
  --color-background: #FFFFFF;
  --color-surface: #F5F5F5;
  --color-text-primary: #000000;
  --color-text-secondary: #666666;
}

/* Dark mode */
@media (prefers-color-scheme: dark) {
  :root {
    --color-background: #1A1A1A;
    --color-surface: #2D2D2D;
    --color-text-primary: #FFFFFF;
    --color-text-secondary: #CCCCCC;
  }
}
```

### Class-Based Approach

```css
/* Light theme */
:root,
[data-theme="light"] {
  --color-background: #FFFFFF;
  --color-surface: #F5F5F5;
  --color-text-primary: #000000;
  --color-text-secondary: #666666;
}

/* Dark theme */
[data-theme="dark"] {
  --color-background: #1A1A1A;
  --color-surface: #2D2D2D;
  --color-text-primary: #FFFFFF;
  --color-text-secondary: #CCCCCC;
}
```

### JavaScript Theme Switching

```javascript
// lib/theme.js

class ThemeManager {
  constructor() {
    this.root = document.documentElement;
    this.storageKey = 'app-theme';
    this.init();
  }

  init() {
    const savedTheme = localStorage.getItem(this.storageKey);
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    const theme = savedTheme || (prefersDark ? 'dark' : 'light');
    this.setTheme(theme);
  }

  setTheme(theme) {
    this.root.setAttribute('data-theme', theme);
    localStorage.setItem(this.storageKey, theme);
    this.dispatchThemeChangeEvent(theme);
  }

  toggleTheme() {
    const current = this.root.getAttribute('data-theme');
    const next = current === 'dark' ? 'light' : 'dark';
    this.setTheme(next);
  }

  applyCustomTheme(colors) {
    Object.entries(colors).forEach(([key, value]) => {
      this.root.style.setProperty(`--color-${key}`, value);
    });
  }

  dispatchThemeChangeEvent(theme) {
    window.dispatchEvent(new CustomEvent('themechange', { detail: { theme } }));
  }
}

export const themeManager = new ThemeManager();
```

## Multi-Tenant Theming

### Tenant-Specific Variables

```css
/* Base variables */
:root {
  --color-primary: #007AFF;
  --color-secondary: #5AC8FA;
  --brand-name: 'Default Brand';
}

/* Tenant 1 */
[data-tenant="tenant-1"] {
  --color-primary: #FF6B6B;
  --color-secondary: #FFB3B3;
  --brand-name: 'Acme Corp';
}

/* Tenant 2 */
[data-tenant="tenant-2"] {
  --color-primary: #4ECDC4;
  --color-secondary: #95E1D3;
  --brand-name: 'TechStart Inc';
}
```

### Dynamic Tenant Theme Loading

```javascript
// lib/tenant-theme.js

class TenantThemeManager {
  async loadTenantTheme(tenantId) {
    try {
      const response = await fetch(`/api/themes/${tenantId}`);
      const theme = await response.json();
      this.applyTenantTheme(tenantId, theme);
    } catch (error) {
      console.error('Failed to load tenant theme:', error);
    }
  }

  applyTenantTheme(tenantId, theme) {
    const root = document.documentElement;
    root.setAttribute('data-tenant', tenantId);

    // Apply color variables
    Object.entries(theme.colors).forEach(([key, value]) => {
      root.style.setProperty(`--color-${key}`, value);
    });

    // Apply typography variables
    if (theme.typography) {
      root.style.setProperty('--font-family-base', theme.typography.fontFamily);
      root.style.setProperty('--font-size-base', `${theme.typography.baseSize}px`);
    }

    // Apply branding
    if (theme.branding) {
      this.applyBranding(theme.branding);
    }
  }

  applyBranding(branding) {
    // Update favicon
    if (branding.faviconUrl) {
      const link = document.querySelector("link[rel='icon']") || document.createElement('link');
      link.rel = 'icon';
      link.href = branding.faviconUrl;
      document.head.appendChild(link);
    }

    // Update page title
    if (branding.brandName) {
      document.title = branding.brandName;
    }
  }
}

export const tenantThemeManager = new TenantThemeManager();
```

## Design Token Organization

### Hierarchical Structure

```css
/* Primitive tokens */
:root {
  --primitive-color-red-50: #FEF2F2;
  --primitive-color-red-100: #FEE2E2;
  --primitive-color-red-500: #EF4444;
  --primitive-color-red-900: #7F1D1D;
}

/* Semantic tokens */
:root {
  --semantic-color-error: var(--primitive-color-red-500);
  --semantic-color-error-light: var(--primitive-color-red-50);
  --semantic-color-error-dark: var(--primitive-color-red-900);
}

/* Component tokens */
:root {
  --component-button-error-background: var(--semantic-color-error);
  --component-button-error-text: var(--primitive-color-white);
  --component-button-error-hover: var(--semantic-color-error-dark);
}
```

### Token Naming Convention

```
--{category}-{subcategory}-{property}-{state}

Examples:
--color-primary-base
--color-primary-hover
--color-primary-active
--color-primary-disabled
--spacing-component-padding
--typography-heading-large
--shadow-elevation-high
```

## Advanced Patterns

### Fallback Values

```css
.button {
  background-color: var(--color-primary, #007AFF);
  color: var(--color-text-primary, #000000);
}
```

### Computed Values

```css
:root {
  --spacing-unit: 8px;
  --spacing-md: calc(var(--spacing-unit) * 2);
  --spacing-lg: calc(var(--spacing-unit) * 3);
}
```

### Conditional Variables

```css
@supports (--css: variables) {
  :root {
    --supports-css-variables: true;
  }
}

@supports not (--css: variables) {
  /* Fallback for older browsers */
  .button {
    background-color: #007AFF;
  }
}
```

### CSS-in-JS Integration

```javascript
// lib/styled.js

export const createStyledComponent = (styles) => {
  return (props) => {
    const element = document.createElement('div');
    
    Object.entries(styles).forEach(([property, value]) => {
      if (typeof value === 'function') {
        element.style[property] = value(props);
      } else {
        element.style[property] = value;
      }
    });
    
    return element;
  };
};

// Usage
const Button = createStyledComponent({
  backgroundColor: (props) => `var(--color-${props.variant}, #007AFF)`,
  padding: 'var(--spacing-md)',
  borderRadius: 'var(--border-radius-md)',
});
```

## Performance Optimization

### Minimize Repaints

```css
/* Good: Use CSS variables for dynamic values */
.button {
  background-color: var(--color-primary);
  transition: background-color var(--transition-base);
}

.button:hover {
  background-color: var(--color-primary-hover);
}

/* Avoid: Recalculating complex values */
.button {
  box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
}
```

### Batch Updates

```javascript
// Inefficient: Multiple repaints
root.style.setProperty('--color-primary', '#FF0000');
root.style.setProperty('--color-secondary', '#00FF00');
root.style.setProperty('--color-tertiary', '#0000FF');

// Efficient: Single update
const style = document.createElement('style');
style.textContent = `
  :root {
    --color-primary: #FF0000;
    --color-secondary: #00FF00;
    --color-tertiary: #0000FF;
  }
`;
document.head.appendChild(style);
```

## Browser Support

- Chrome 49+
- Firefox 31+
- Safari 9.1+
- Edge 15+
- IE: Not supported (use fallbacks)

## Best Practices

1. **Namespace Variables**: Use consistent prefixes (--color-, --spacing-, etc.)
2. **Document Variables**: Maintain a style guide documenting all variables
3. **Use Semantic Names**: Name variables by purpose, not value
4. **Provide Fallbacks**: Always include fallback values
5. **Minimize Nesting**: Keep variable definitions at root level
6. **Test Themes**: Test all themes across browsers
7. **Performance**: Batch CSS variable updates
8. **Accessibility**: Ensure sufficient contrast in all themes

## References

- [MDN: CSS Custom Properties](https://developer.mozilla.org/en-US/docs/Web/CSS/--*)
- [W3C Design Tokens](https://www.designtokens.org/)
- [CSS Variables Best Practices](https://www.smashingmagazine.com/2018/05/css-custom-properties-strategy-guide/)
