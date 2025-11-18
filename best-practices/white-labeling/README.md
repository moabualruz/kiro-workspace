# White-Labeling and Theming Best Practices

This directory contains comprehensive guides for implementing white-labeling and multi-tenant theming in SaaS applications. White-labeling allows tenants to customize the application's appearance with their own branding, colors, fonts, and assets.

## Overview

White-labeling enables:

- **Tenant Branding**: Each tenant can apply their own colors, logos, and fonts
- **Custom Domains**: Tenants can use their own domain names
- **Runtime Configuration**: Themes can be changed without redeployment
- **Multi-Platform Support**: Consistent theming across web, mobile, and desktop
- **Accessibility**: Ensure themes meet WCAG standards
- **Performance**: Optimize asset delivery and caching

## Guides

### 1. Runtime Theme Configuration

**File**: `runtime-theme-configuration.md`

Covers data models, storage strategies, caching mechanisms, and versioning for managing themes at runtime.

**Key Topics**:

- Theme data model structure
- Database storage strategies
- Multi-level caching (memory, Redis, database)
- Cache invalidation patterns
- Theme versioning and rollback
- Performance optimization

**Use When**: Building the backend infrastructure for theme management

### 2. Flutter Theme Switching

**File**: `flutter-theme-switching.md`

Implements dynamic theme switching in Flutter applications using Material 3 and design tokens.

**Key Topics**:

- Material 3 theme setup
- Design token system
- State management (Riverpod and BLoC)
- Theme loading from API
- Runtime theme switching
- Accessibility considerations

**Use When**: Building Flutter mobile or desktop applications

### 3. CSS Custom Properties

**File**: `css-custom-properties.md`

Implements web theming using CSS custom properties (CSS variables) for dynamic, scalable themes.

**Key Topics**:

- CSS custom property fundamentals
- Dark mode implementation
- Multi-tenant theming
- Design token organization
- Performance optimization
- Browser support and fallbacks

**Use When**: Building web applications with dynamic theming

### 4. Design Tokens System

**File**: `design-tokens.md`

Establishes a comprehensive design token system following W3C standards.

**Key Topics**:

- Token categories (primitive, semantic, component)
- W3C Design Tokens Format
- Token management workflow
- Platform-specific generation (CSS, TypeScript, Dart)
- Token versioning and deprecation
- Multi-tenant token management

**Use When**: Creating a design system with tokens

### 5. Component Theming

**File**: `component-theming.md`

Patterns for implementing themeable UI components across platforms.

**Key Topics**:

- Props-based theming
- Context-based theming
- CSS-in-JS theming
- CSS variables theming
- Color and size variants
- State-based theming
- Responsive theming
- Accessibility in theming

**Use When**: Building component libraries with theme support

### 6. Asset Management

**File**: `asset-management.md`

Strategies for storing, versioning, and delivering tenant-specific assets.

**Key Topics**:

- Asset organization and structure
- CDN integration (Cloudflare, AWS, Bunny, Fastly)
- Asset versioning and rollback
- Image optimization
- Font management
- Caching strategies
- Performance optimization

**Use When**: Managing logos, images, and fonts for multiple tenants

### 7. Custom Domain Mapping

**File**: `custom-domain-mapping.md`

Implements custom domain support with automatic SSL certificate management.

**Key Topics**:

- Domain mapping strategies (subdomain, custom, hybrid)
- DNS configuration
- SSL certificate automation (Let's Encrypt, Cloudflare)
- Domain routing (Nginx, Spring Boot)
- Domain management API
- Domain verification
- Monitoring and maintenance

**Use When**: Enabling tenants to use their own domains

### 8. Email and PDF Branding

**File**: `email-pdf-branding.md`

Customizes email templates and PDF documents with tenant branding.

**Key Topics**:

- Email template structure
- Dynamic content and personalization
- PDF generation and branding
- Dynamic watermarks
- Personalization engine
- GDPR compliance
- Email authentication (SPF, DKIM, DMARC)

**Use When**: Sending branded emails and generating PDFs

## Examples and Templates

### Theme API Examples

**Directory**: `theme-api-examples/`

Complete REST API examples for theme management including:

- Get active theme
- List available themes
- Create/update themes
- Activate/publish themes
- Version management and rollback
- Error handling
- Rate limiting
- Webhooks

### Branding Configuration Schemas

**Directory**: `branding-schemas/`

JSON schemas for validating branding configurations:

- `branding-config.schema.json`: Complete branding configuration schema
- TypeScript type definitions
- Validation examples
- Color contrast validation
- Example configurations

## Architecture Patterns

### Multi-Tenant Theme Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Client Application                    │
│  (Web, Mobile, Desktop)                                 │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│              Theme Resolution Layer                      │
│  - Extract tenant ID from domain/header                 │
│  - Load theme from cache/database                       │
│  - Apply theme to application                           │
└────────────────────┬────────────────────────────────────┘
                     │
        ┌────────────┼────────────┐
        ▼            ▼            ▼
    ┌────────┐  ┌────────┐  ┌────────┐
    │ Memory │  │ Redis  │  │Database│
    │ Cache  │  │ Cache  │  │        │
    └────────┘  └────────┘  └────────┘
        │            │            │
        └────────────┼────────────┘
                     │
        ┌────────────┴────────────┐
        ▼                         ▼
    ┌──────────┐          ┌──────────────┐
    │ CDN      │          │ Asset Store  │
    │ (Assets) │          │ (Logos, etc) │
    └──────────┘          └──────────────┘
```

### Theme Versioning Strategy

```
Version 1.0.0 (Published)
├── Colors: Primary #007AFF
├── Typography: Inter 16px
└── Assets: Logo v1

Version 1.1.0 (Published)
├── Colors: Primary #007AFF (unchanged)
├── Typography: Inter 16px (unchanged)
└── Assets: Logo v2 (updated)

Version 2.0.0 (Draft)
├── Colors: Primary #FF6B6B (breaking change)
├── Typography: Roboto 18px (breaking change)
└── Assets: Logo v3 (updated)
```

## Implementation Checklist

### Backend

- [ ] Design theme data model
- [ ] Implement theme storage (database)
- [ ] Set up caching layer (Redis)
- [ ] Create theme API endpoints
- [ ] Implement tenant context propagation
- [ ] Add theme versioning
- [ ] Set up asset storage (CDN)
- [ ] Implement domain mapping
- [ ] Add SSL certificate automation
- [ ] Create monitoring and alerting

### Frontend (Web)

- [ ] Set up CSS custom properties
- [ ] Implement theme provider/context
- [ ] Create themeable components
- [ ] Add dark mode support
- [ ] Implement theme switcher UI
- [ ] Add responsive theming
- [ ] Test accessibility
- [ ] Optimize performance

### Frontend (Mobile)

- [ ] Set up design tokens
- [ ] Implement Material 3 theming
- [ ] Create theme state management
- [ ] Build themeable components
- [ ] Add theme loading from API
- [ ] Implement offline support
- [ ] Test on multiple devices

### Operations

- [ ] Set up CDN for assets
- [ ] Configure SSL certificate automation
- [ ] Implement monitoring
- [ ] Create backup strategy
- [ ] Document deployment process
- [ ] Set up alerting for certificate expiry

## Performance Considerations

### Caching Strategy

1. **L1 Cache**: Application memory (5 min TTL)
2. **L2 Cache**: Redis (1 hour TTL)
3. **L3 Cache**: Database (source of truth)

### Asset Optimization

- Use modern formats (WebP, AVIF)
- Implement responsive images
- Compress assets
- Use CDN with geographic distribution
- Implement cache busting with versioning

### Load Time Optimization

- Lazy load theme assets
- Preload critical assets
- Minimize theme JSON size
- Use HTTP/2 push for assets
- Implement service workers for offline support

## Security Considerations

### Data Protection

- Encrypt sensitive theme data
- Validate all user inputs
- Implement rate limiting
- Use HTTPS for all communications
- Implement CORS properly

### Asset Security

- Validate file types and sizes
- Scan uploads for malware
- Implement access controls
- Use signed URLs for asset delivery
- Implement audit logging

### Domain Security

- Validate domain ownership
- Implement DNSSEC
- Use HSTS headers
- Implement CAA records
- Monitor certificate expiry

## Accessibility

### Color Contrast

- Ensure 4.5:1 contrast ratio for normal text
- Ensure 3:1 contrast ratio for large text
- Test with color blindness simulators
- Provide alternative color schemes

### Responsive Design

- Support all screen sizes
- Test with screen readers
- Implement keyboard navigation
- Provide focus indicators
- Test with accessibility tools

## Monitoring and Maintenance

### Key Metrics

- Theme load time
- Cache hit rate
- Asset delivery time
- Certificate expiry
- Domain resolution time

### Alerts

- Certificate expiring soon
- High cache miss rate
- Slow theme loading
- Asset delivery failures
- Domain resolution failures

## Best Practices Summary

1. **Single Source of Truth**: Maintain themes in one location
2. **Version Everything**: Track all changes with versions
3. **Cache Aggressively**: Use multi-level caching
4. **Optimize Assets**: Use modern formats and CDN
5. **Automate Certificates**: Use Let's Encrypt or similar
6. **Test Thoroughly**: Test all themes across platforms
7. **Monitor Continuously**: Track performance and errors
8. **Document Well**: Maintain clear documentation
9. **Backup Regularly**: Keep backups of all configurations
10. **Iterate Gradually**: Roll out changes gradually

## References

- [Material Design 3 Theming](https://m3.material.io/foundations/design-tokens/overview)
- [W3C Design Tokens](https://www.designtokens.org/)
- [CSS Custom Properties](https://developer.mozilla.org/en-US/docs/Web/CSS/--*)
- [Flutter Theming](https://docs.flutter.dev/ui/design-systems/material)
- [Let's Encrypt](https://letsencrypt.org/)
- [Cloudflare CDN](https://www.cloudflare.com/cdn/)
- [WCAG Accessibility Guidelines](https://www.w3.org/WAI/WCAG21/quickref/)

## Contributing

When adding new guides or examples:

1. Follow the existing structure and format
2. Include code examples in multiple languages
3. Add links to relevant references
4. Include best practices and warnings
5. Test all code examples
6. Update this README with new content

## Questions?

For questions or issues related to white-labeling and theming, refer to the specific guide or create an issue in the repository.
