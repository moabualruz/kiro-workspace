# Branding Configuration Schemas

This directory contains JSON schemas for validating branding and white-labeling configurations.

## Files

### branding-config.schema.json

Main schema for complete branding configuration including colors, typography, assets, and custom domains.

## Example Configurations

### Minimal Configuration

```json
{
  "brandName": "Acme Corp",
  "colors": {
    "primary": "#007AFF",
    "secondary": "#5AC8FA",
    "background": "#FFFFFF",
    "text": "#000000"
  }
}
```

### Complete Configuration

```json
{
  "id": "branding-uuid",
  "tenantId": "tenant-uuid",
  "version": "1.0.0",
  "brandName": "Acme Corporation",
  "brandDescription": "Leading provider of innovative solutions",
  "colors": {
    "primary": "#007AFF",
    "secondary": "#5AC8FA",
    "accent": "#FF2D55",
    "background": "#FFFFFF",
    "surface": "#F5F5F5",
    "text": "#000000",
    "textSecondary": "#666666",
    "error": "#FF3B30",
    "success": "#34C759",
    "warning": "#FF9500"
  },
  "typography": {
    "fontFamily": "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
    "fontFamilyMono": "Monaco, 'Courier New', monospace",
    "baseSize": 16,
    "headingScale": 1.2,
    "lineHeight": 1.5
  },
  "spacing": {
    "unit": 8,
    "scale": [0, 4, 8, 12, 16, 24, 32, 48, 64]
  },
  "borderRadius": {
    "small": 4,
    "medium": 8,
    "large": 12,
    "full": 9999
  },
  "shadows": {
    "small": "0 1px 3px rgba(0, 0, 0, 0.1)",
    "medium": "0 4px 6px rgba(0, 0, 0, 0.1)",
    "large": "0 10px 15px rgba(0, 0, 0, 0.1)",
    "xl": "0 20px 25px rgba(0, 0, 0, 0.1)"
  },
  "branding": {
    "logoUrl": "https://cdn.example.com/acme-logo.png",
    "logoUrlDark": "https://cdn.example.com/acme-logo-dark.png",
    "faviconUrl": "https://cdn.example.com/acme-favicon.ico",
    "bannerUrl": "https://cdn.example.com/acme-banner.jpg",
    "heroImageUrl": "https://cdn.example.com/acme-hero.jpg",
    "socialMediaUrls": {
      "twitter": "https://twitter.com/acmecorp",
      "facebook": "https://facebook.com/acmecorp",
      "linkedin": "https://linkedin.com/company/acmecorp",
      "instagram": "https://instagram.com/acmecorp"
    },
    "contactEmail": "contact@acme.com",
    "supportUrl": "https://support.acme.com",
    "privacyPolicyUrl": "https://acme.com/privacy",
    "termsOfServiceUrl": "https://acme.com/terms"
  },
  "customDomains": [
    {
      "domain": "acme.com",
      "isPrimary": true,
      "status": "active",
      "certificateStatus": "issued"
    },
    {
      "domain": "www.acme.com",
      "isPrimary": false,
      "status": "active",
      "certificateStatus": "issued"
    }
  ],
  "emailTemplates": {
    "fromName": "Acme Corporation",
    "fromEmail": "noreply@acme.com",
    "replyToEmail": "support@acme.com",
    "headerLogoUrl": "https://cdn.example.com/acme-email-logo.png",
    "footerText": "© 2025 Acme Corporation. All rights reserved."
  },
  "metadata": {
    "createdAt": "2025-01-15T10:00:00Z",
    "updatedAt": "2025-01-15T10:00:00Z",
    "createdBy": "user-uuid",
    "updatedBy": "user-uuid",
    "status": "published",
    "changelog": "Initial branding configuration"
  }
}
```

## Validation

### Using JSON Schema Validator

```typescript
import Ajv from 'ajv';
import brandingSchema from './branding-config.schema.json';

const ajv = new Ajv();
const validate = ajv.compile(brandingSchema);

const config = {
  brandName: "Acme Corp",
  colors: {
    primary: "#007AFF",
    secondary: "#5AC8FA",
    background: "#FFFFFF",
    text: "#000000"
  }
};

const valid = validate(config);
if (!valid) {
  console.error(validate.errors);
}
```

### Using TypeScript

```typescript
import { BrandingConfig } from './types';

function validateBrandingConfig(config: unknown): config is BrandingConfig {
  // Type guard implementation
  if (typeof config !== 'object' || config === null) {
    return false;
  }

  const obj = config as Record<string, unknown>;

  // Validate required fields
  if (typeof obj.brandName !== 'string' || obj.brandName.length === 0) {
    return false;
  }

  if (typeof obj.colors !== 'object' || obj.colors === null) {
    return false;
  }

  const colors = obj.colors as Record<string, unknown>;
  if (
    typeof colors.primary !== 'string' ||
    typeof colors.secondary !== 'string' ||
    typeof colors.background !== 'string' ||
    typeof colors.text !== 'string'
  ) {
    return false;
  }

  return true;
}
```

## Color Validation

### Hex Color Validation

```typescript
function isValidHexColor(color: string): boolean {
  return /^#[0-9A-Fa-f]{6}$/.test(color);
}

// Usage
console.log(isValidHexColor('#007AFF')); // true
console.log(isValidHexColor('#FF')); // false
console.log(isValidHexColor('007AFF')); // false
```

### Color Contrast Validation

```typescript
function getContrastRatio(color1: string, color2: string): number {
  const lum1 = getRelativeLuminance(color1);
  const lum2 = getRelativeLuminance(color2);

  const lighter = Math.max(lum1, lum2);
  const darker = Math.min(lum1, lum2);

  return (lighter + 0.05) / (darker + 0.05);
}

function getRelativeLuminance(color: string): number {
  const rgb = parseInt(color.slice(1), 16);
  const r = (rgb >> 16) & 0xff;
  const g = (rgb >> 8) & 0xff;
  const b = (rgb >> 0) & 0xff;

  const [rs, gs, bs] = [r, g, b].map((c) => {
    c = c / 255;
    return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  });

  return 0.2126 * rs + 0.7152 * gs + 0.0722 * bs;
}

// WCAG AA requires 4.5:1 for normal text, 3:1 for large text
function validateContrast(foreground: string, background: string): boolean {
  const ratio = getContrastRatio(foreground, background);
  return ratio >= 4.5; // AA standard
}
```

## TypeScript Types

```typescript
export interface BrandingConfig {
  id?: string;
  tenantId?: string;
  version?: string;
  brandName: string;
  brandDescription?: string;
  colors: ColorConfig;
  typography?: TypographyConfig;
  spacing?: SpacingConfig;
  borderRadius?: BorderRadiusConfig;
  shadows?: ShadowsConfig;
  branding?: BrandingAssets;
  customDomains?: CustomDomain[];
  emailTemplates?: EmailTemplateConfig;
  metadata?: ConfigMetadata;
}

export interface ColorConfig {
  primary: string;
  secondary: string;
  accent?: string;
  background: string;
  surface?: string;
  text: string;
  textSecondary?: string;
  error?: string;
  success?: string;
  warning?: string;
}

export interface TypographyConfig {
  fontFamily?: string;
  fontFamilyMono?: string;
  baseSize?: number;
  headingScale?: number;
  lineHeight?: number;
}

export interface SpacingConfig {
  unit?: number;
  scale?: number[];
}

export interface BorderRadiusConfig {
  small?: number;
  medium?: number;
  large?: number;
  full?: number;
}

export interface ShadowsConfig {
  small?: string;
  medium?: string;
  large?: string;
  xl?: string;
}

export interface BrandingAssets {
  logoUrl?: string;
  logoUrlDark?: string;
  faviconUrl?: string;
  bannerUrl?: string;
  heroImageUrl?: string;
  socialMediaUrls?: SocialMediaUrls;
  contactEmail?: string;
  supportUrl?: string;
  privacyPolicyUrl?: string;
  termsOfServiceUrl?: string;
}

export interface SocialMediaUrls {
  twitter?: string;
  facebook?: string;
  linkedin?: string;
  instagram?: string;
  github?: string;
}

export interface CustomDomain {
  domain: string;
  isPrimary?: boolean;
  status: 'pending' | 'verified' | 'active' | 'failed';
  certificateStatus: 'pending' | 'issued' | 'expired' | 'failed';
}

export interface EmailTemplateConfig {
  fromName?: string;
  fromEmail?: string;
  replyToEmail?: string;
  headerLogoUrl?: string;
  footerText?: string;
}

export interface ConfigMetadata {
  createdAt?: Date;
  updatedAt?: Date;
  createdBy?: string;
  updatedBy?: string;
  status?: 'draft' | 'published' | 'archived';
  changelog?: string;
}
```

## Best Practices

1. **Validate Early**: Validate configurations on upload
2. **Provide Defaults**: Use sensible defaults for optional fields
3. **Document Constraints**: Document color, size, and URL constraints
4. **Test Accessibility**: Validate color contrast ratios
5. **Version Configurations**: Track configuration versions
6. **Audit Changes**: Log who made changes and when
7. **Backup Configurations**: Maintain backups of configurations
8. **Monitor Usage**: Track which configurations are active

## References

- [JSON Schema Documentation](https://json-schema.org/)
- [WCAG Color Contrast Guidelines](https://www.w3.org/WAI/WCAG21/Understanding/contrast-minimum.html)
- [CSS Color Module Level 4](https://www.w3.org/TR/css-color-4/)
