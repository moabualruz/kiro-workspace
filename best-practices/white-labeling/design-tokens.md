# Design Tokens System and Management

## Overview

Design tokens are the visual design atoms of a design system—the smallest, indivisible pieces of design information. This guide covers establishing, managing, and distributing design tokens across platforms and applications.

## Design Token Fundamentals

### Token Categories

**Primitive Tokens**: Raw, uncontextualized values

```json
{
  "color": {
    "red": {
      "50": "#FEF2F2",
      "100": "#FEE2E2",
      "500": "#EF4444",
      "900": "#7F1D1D"
    }
  }
}
```

**Semantic Tokens**: Contextual, purpose-driven tokens

```json
{
  "color": {
    "error": "{color.red.500}",
    "error-light": "{color.red.50}",
    "error-dark": "{color.red.900}"
  }
}
```

**Component Tokens**: Component-specific tokens

```json
{
  "button": {
    "error": {
      "background": "{color.error}",
      "text": "{color.white}",
      "hover": "{color.error-dark}"
    }
  }
}
```

### Token Types

- **Color**: Brand colors, semantic colors, state colors
- **Typography**: Font families, sizes, weights, line heights
- **Spacing**: Padding, margin, gap values
- **Border Radius**: Corner radius values
- **Shadows**: Elevation and depth shadows
- **Opacity**: Transparency levels
- **Duration**: Animation and transition durations
- **Sizing**: Component and layout sizes

## W3C Design Tokens Format

The W3C Design Tokens Community Group (DTCG) standardizes token format:

```json
{
  "$schema": "https://tokens.design/schema/draft/2024-11/schema.json",
  "$version": "1.0.0",
  "$id": "com.example.tokens",
  "color": {
    "primary": {
      "$type": "color",
      "$value": "#007AFF",
      "$description": "Primary brand color"
    },
    "primary-hover": {
      "$type": "color",
      "$value": "#0051D5",
      "$description": "Primary color on hover state"
    }
  },
  "spacing": {
    "unit": {
      "$type": "dimension",
      "$value": "8px",
      "$description": "Base spacing unit"
    },
    "md": {
      "$type": "dimension",
      "$value": "{spacing.unit} * 2",
      "$description": "Medium spacing"
    }
  },
  "typography": {
    "heading-large": {
      "$type": "typography",
      "$value": {
        "fontFamily": "Inter",
        "fontSize": "32px",
        "fontWeight": "700",
        "lineHeight": "1.2"
      }
    }
  }
}
```

## Token Management Workflow

### 1. Define Tokens

Create a single source of truth for all design tokens:

```json
// tokens/base.tokens.json
{
  "$schema": "https://tokens.design/schema/draft/2024-11/schema.json",
  "$version": "1.0.0",
  "color": {
    "neutral": {
      "0": { "$value": "#FFFFFF" },
      "50": { "$value": "#F9FAFB" },
      "100": { "$value": "#F3F4F6" },
      "900": { "$value": "#111827" }
    },
    "primary": {
      "50": { "$value": "#EFF6FF" },
      "500": { "$value": "#3B82F6" },
      "900": { "$value": "#1E3A8A" }
    }
  },
  "spacing": {
    "xs": { "$value": "4px" },
    "sm": { "$value": "8px" },
    "md": { "$value": "16px" },
    "lg": { "$value": "24px" },
    "xl": { "$value": "32px" }
  }
}
```

### 2. Create Theme Variants

Define theme-specific token overrides:

```json
// tokens/themes/light.tokens.json
{
  "$schema": "https://tokens.design/schema/draft/2024-11/schema.json",
  "$version": "1.0.0",
  "color": {
    "background": { "$value": "{color.neutral.0}" },
    "surface": { "$value": "{color.neutral.50}" },
    "text": { "$value": "{color.neutral.900}" }
  }
}

// tokens/themes/dark.tokens.json
{
  "$schema": "https://tokens.design/schema/draft/2024-11/schema.json",
  "$version": "1.0.0",
  "color": {
    "background": { "$value": "{color.neutral.900}" },
    "surface": { "$value": "{color.neutral.800}" },
    "text": { "$value": "{color.neutral.0}" }
  }
}
```

### 3. Generate Platform-Specific Outputs

Use tools to generate tokens for different platforms:

```bash
# Generate CSS variables
token-transformer tokens/base.tokens.json --format css --output dist/tokens.css

# Generate TypeScript
token-transformer tokens/base.tokens.json --format typescript --output dist/tokens.ts

# Generate Dart
token-transformer tokens/base.tokens.json --format dart --output dist/tokens.dart

# Generate JSON
token-transformer tokens/base.tokens.json --format json --output dist/tokens.json
```

## Token Distribution

### CSS Output

```css
/* dist/tokens.css */
:root {
  --color-neutral-0: #FFFFFF;
  --color-neutral-50: #F9FAFB;
  --color-neutral-900: #111827;
  --color-primary-50: #EFF6FF;
  --color-primary-500: #3B82F6;
  --color-primary-900: #1E3A8A;
  --spacing-xs: 4px;
  --spacing-sm: 8px;
  --spacing-md: 16px;
  --spacing-lg: 24px;
  --spacing-xl: 32px;
}
```

### TypeScript Output

```typescript
// dist/tokens.ts
export const tokens = {
  color: {
    neutral: {
      0: '#FFFFFF',
      50: '#F9FAFB',
      900: '#111827',
    },
    primary: {
      50: '#EFF6FF',
      500: '#3B82F6',
      900: '#1E3A8A',
    },
  },
  spacing: {
    xs: '4px',
    sm: '8px',
    md: '16px',
    lg: '24px',
    xl: '32px',
  },
} as const;

export type Tokens = typeof tokens;
```

### Dart Output

```dart
// dist/tokens.dart
class DesignTokens {
  static const Map<String, Color> colors = {
    'neutral-0': Color(0xFFFFFFFF),
    'neutral-50': Color(0xFFF9FAFB),
    'neutral-900': Color(0xFF111827),
    'primary-50': Color(0xFFEFF6FF),
    'primary-500': Color(0xFF3B82F6),
    'primary-900': Color(0xFF1E3A8A),
  };

  static const Map<String, double> spacing = {
    'xs': 4.0,
    'sm': 8.0,
    'md': 16.0,
    'lg': 24.0,
    'xl': 32.0,
  };
}
```

## Token Versioning

### Semantic Versioning

```
MAJOR.MINOR.PATCH

- MAJOR: Breaking changes (removed tokens, incompatible changes)
- MINOR: New tokens added (backward compatible)
- PATCH: Token value updates (backward compatible)
```

### Version Management

```json
{
  "$schema": "https://tokens.design/schema/draft/2024-11/schema.json",
  "$version": "2.1.3",
  "$id": "com.example.tokens",
  "color": {
    "primary": {
      "$value": "#007AFF",
      "$description": "Primary brand color",
      "$extensions": {
        "com.example.version": "2.0.0",
        "com.example.deprecated": false
      }
    }
  }
}
```

### Deprecation Strategy

```json
{
  "color": {
    "primary-old": {
      "$value": "#FF0000",
      "$description": "DEPRECATED: Use color.primary instead",
      "$extensions": {
        "com.example.deprecated": true,
        "com.example.deprecatedSince": "2.0.0",
        "com.example.removedIn": "3.0.0",
        "com.example.replacement": "color.primary"
      }
    }
  }
}
```

## Multi-Tenant Token Management

### Tenant-Specific Tokens

```json
// tokens/tenants/acme-corp.tokens.json
{
  "$schema": "https://tokens.design/schema/draft/2024-11/schema.json",
  "$version": "1.0.0",
  "$id": "com.example.tokens.acme-corp",
  "color": {
    "primary": { "$value": "#FF6B6B" },
    "secondary": { "$value": "#FFB3B3" }
  },
  "branding": {
    "name": { "$value": "Acme Corp" },
    "logo": { "$value": "https://cdn.example.com/acme-logo.png" }
  }
}
```

### Token Composition

```json
// tokens/composed.tokens.json
{
  "$schema": "https://tokens.design/schema/draft/2024-11/schema.json",
  "$version": "1.0.0",
  "extends": [
    "tokens/base.tokens.json",
    "tokens/themes/light.tokens.json",
    "tokens/tenants/acme-corp.tokens.json"
  ]
}
```

## Token Documentation

### Token Registry

```markdown
# Design Token Registry

## Colors

### Primary Colors
- `color.primary.50`: Light primary (#EFF6FF)
- `color.primary.500`: Primary (#3B82F6)
- `color.primary.900`: Dark primary (#1E3A8A)

### Neutral Colors
- `color.neutral.0`: White (#FFFFFF)
- `color.neutral.900`: Black (#111827)

## Spacing

- `spacing.xs`: 4px (extra small)
- `spacing.sm`: 8px (small)
- `spacing.md`: 16px (medium)
- `spacing.lg`: 24px (large)
- `spacing.xl`: 32px (extra large)

## Typography

- `typography.heading-large`: 32px, 700 weight
- `typography.body-base`: 16px, 400 weight
- `typography.label-small`: 12px, 600 weight
```

## Token Tooling

### Popular Tools

1. **Figma Tokens Plugin**: Design tokens in Figma
2. **Style Dictionary**: Generate tokens for multiple platforms
3. **Tokens Studio**: Token management and versioning
4. **Penpot**: Open-source design tool with token support
5. **Storybook**: Document and showcase tokens

### Build Integration

```javascript
// build/generate-tokens.js
const StyleDictionary = require('style-dictionary');

StyleDictionary.extend({
  source: ['tokens/**/*.tokens.json'],
  platforms: {
    css: {
      transformGroup: 'css',
      buildPath: 'dist/',
      files: [{
        destination: 'tokens.css',
        format: 'css/variables',
      }],
    },
    typescript: {
      transformGroup: 'typescript',
      buildPath: 'dist/',
      files: [{
        destination: 'tokens.ts',
        format: 'typescript/es6-declarations',
      }],
    },
    dart: {
      transformGroup: 'flutter',
      buildPath: 'dist/',
      files: [{
        destination: 'tokens.dart',
        format: 'flutter/class',
      }],
    },
  },
}).buildAllPlatforms();
```

## Best Practices

1. **Single Source of Truth**: Maintain tokens in one location
2. **Semantic Naming**: Name tokens by purpose, not value
3. **Consistent Structure**: Use hierarchical organization
4. **Version Control**: Track token changes in git
5. **Documentation**: Document all tokens and their usage
6. **Testing**: Test tokens across all platforms
7. **Accessibility**: Ensure sufficient contrast and readability
8. **Performance**: Minimize token file sizes
9. **Automation**: Automate token generation and distribution
10. **Governance**: Establish token review and approval process

## References

- [W3C Design Tokens Community Group](https://www.designtokens.org/)
- [Design Tokens Format Module](https://www.designtokens.org/tr/drafts/format/)
- [Style Dictionary](https://amzn.github.io/style-dictionary/)
- [Tokens Studio for Figma](https://tokens.studio/)
- [Design Tokens Best Practices](https://www.designsystemscollective.com/)
