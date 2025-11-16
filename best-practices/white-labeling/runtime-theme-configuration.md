# Runtime Theme Configuration

## Overview

Runtime theme configuration enables multi-tenant SaaS applications to dynamically apply tenant-specific branding and theming without code changes or redeployment. This guide covers data models, storage strategies, caching mechanisms, and versioning approaches for managing themes at runtime.

## Key Concepts

**Theme**: A complete set of visual properties (colors, fonts, logos, spacing) that define an application's appearance for a specific tenant.

**Runtime Configuration**: Themes loaded and applied dynamically during application execution, allowing instant updates without redeployment.

**Theme Versioning**: Managing multiple versions of themes to support rollback, A/B testing, and gradual rollouts.

## Data Model

### Core Theme Structure

```json
{
  "id": "theme-uuid",
  "tenantId": "tenant-uuid",
  "name": "Acme Corp Theme",
  "version": "1.0.0",
  "status": "active",
  "createdAt": "2025-01-15T10:00:00Z",
  "updatedAt": "2025-01-15T10:00:00Z",
  "colors": {
    "primary": "#007AFF",
    "secondary": "#5AC8FA",
    "accent": "#FF2D55",
    "background": "#FFFFFF",
    "surface": "#F5F5F5",
    "error": "#FF3B30",
    "success": "#34C759",
    "warning": "#FF9500"
  },
  "typography": {
    "fontFamily": "Inter, sans-serif",
    "headingScale": 1.2,
    "baseSize": 16
  },
  "branding": {
    "logoUrl": "https://cdn.example.com/logos/acme-logo.png",
    "faviconUrl": "https://cdn.example.com/logos/acme-favicon.ico",
    "brandName": "Acme Corp"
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
    "small": "0 1px 3px rgba(0,0,0,0.1)",
    "medium": "0 4px 6px rgba(0,0,0,0.1)",
    "large": "0 10px 15px rgba(0,0,0,0.1)"
  }
}
```

### Theme Metadata

```json
{
  "id": "theme-uuid",
  "tenantId": "tenant-uuid",
  "name": "Acme Corp Theme",
  "description": "Official branding for Acme Corporation",
  "version": "1.0.0",
  "status": "active|draft|archived",
  "isDefault": false,
  "createdBy": "user-uuid",
  "createdAt": "2025-01-15T10:00:00Z",
  "updatedBy": "user-uuid",
  "updatedAt": "2025-01-15T10:00:00Z",
  "publishedAt": "2025-01-15T10:30:00Z",
  "tags": ["official", "production"],
  "changelog": "Updated primary color to match new brand guidelines"
}
```

## Storage Strategies

### Database Storage

Store themes in a dedicated table with tenant isolation:

```sql
CREATE TABLE themes (
  id UUID PRIMARY KEY,
  tenant_id UUID NOT NULL REFERENCES tenants(id),
  name VARCHAR(255) NOT NULL,
  version VARCHAR(50) NOT NULL,
  status VARCHAR(50) NOT NULL DEFAULT 'draft',
  is_default BOOLEAN DEFAULT FALSE,
  theme_data JSONB NOT NULL,
  created_by UUID REFERENCES users(id),
  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  updated_by UUID REFERENCES users(id),
  updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  published_at TIMESTAMP,
  UNIQUE(tenant_id, name, version),
  INDEX idx_tenant_status (tenant_id, status),
  INDEX idx_tenant_active (tenant_id, is_default)
);

CREATE TABLE theme_versions (
  id UUID PRIMARY KEY,
  theme_id UUID NOT NULL REFERENCES themes(id) ON DELETE CASCADE,
  version_number INT NOT NULL,
  theme_data JSONB NOT NULL,
  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(theme_id, version_number)
);
```

### CDN Storage

Store theme assets (logos, images) on CDN for fast delivery:

```
cdn.example.com/
  ├── themes/
  │   ├── {tenant-id}/
  │   │   ├── logo.png
  │   │   ├── favicon.ico
  │   │   ├── banner.jpg
  │   │   └── theme-v1.0.0.json
```

## Caching Strategies

### Multi-Level Caching

Implement caching at multiple levels for optimal performance:

```
Request Flow:
1. Application Memory Cache (L1) - 5 minute TTL
2. Redis Cache (L2) - 1 hour TTL
3. Database (L3) - Source of truth
```

### Cache Key Structure

```
theme:{tenant-id}:active
theme:{tenant-id}:v{version}
theme:{tenant-id}:metadata
```

### Cache Invalidation

Invalidate cache when theme is updated:

```kotlin
// Kotlin example
suspend fun updateTheme(tenantId: String, theme: Theme) {
  // Update database
  themeRepository.save(theme)
  
  // Invalidate caches
  cacheManager.evict("theme:$tenantId:active")
  cacheManager.evict("theme:$tenantId:v${theme.version}")
  cacheManager.evict("theme:$tenantId:metadata")
  
  // Publish event for distributed cache invalidation
  eventPublisher.publishEvent(ThemeUpdatedEvent(tenantId, theme.id))
}
```

### Distributed Cache Invalidation

For multi-instance deployments, use events to invalidate caches across all instances:

```kotlin
@EventListener
suspend fun onThemeUpdated(event: ThemeUpdatedEvent) {
  val cacheKey = "theme:${event.tenantId}:active"
  redisTemplate.delete(cacheKey)
  localCache.invalidate(cacheKey)
}
```

## Versioning Strategy

### Semantic Versioning

Use semantic versioning for themes:

- **MAJOR**: Breaking changes (incompatible with existing components)
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes (backward compatible)

Example: `1.2.3`

### Version Management

```kotlin
data class ThemeVersion(
  val id: String,
  val themeId: String,
  val version: String,
  val status: ThemeStatus,
  val themeData: ThemeData,
  val createdAt: Instant,
  val publishedAt: Instant? = null,
  val changelog: String? = null
)

enum class ThemeStatus {
  DRAFT,      // In development
  PUBLISHED,  // Active and in use
  ARCHIVED,   // No longer in use
  DEPRECATED  // Scheduled for removal
}
```

### Version Rollback

Support rolling back to previous theme versions:

```kotlin
suspend fun rollbackTheme(tenantId: String, version: String) {
  val previousVersion = themeRepository.findByTenantAndVersion(tenantId, version)
    ?: throw ThemeNotFoundException("Version $version not found")
  
  // Set as active
  previousVersion.copy(status = ThemeStatus.PUBLISHED).let {
    themeRepository.save(it)
  }
  
  // Invalidate cache
  cacheManager.evict("theme:$tenantId:active")
  
  // Publish event
  eventPublisher.publishEvent(ThemeRolledBackEvent(tenantId, version))
}
```

## Loading Themes at Runtime

### Application Startup

Load default theme on startup:

```kotlin
@Component
class ThemeInitializer(
  private val themeService: ThemeService,
  private val tenantContext: TenantContext
) {
  @PostConstruct
  suspend fun initializeTheme() {
    val tenantId = tenantContext.getCurrentTenantId()
    val theme = themeService.getActiveTheme(tenantId)
    themeService.applyTheme(theme)
  }
}
```

### Request-Time Loading

Load theme for each request based on tenant context:

```kotlin
@Component
class ThemeInterceptor(
  private val themeService: ThemeService,
  private val tenantContext: TenantContext
) : HandlerInterceptor {
  override suspend fun preHandle(
    request: HttpServletRequest,
    response: HttpServletResponse,
    handler: Any
  ): Boolean {
    val tenantId = extractTenantId(request)
    val theme = themeService.getActiveTheme(tenantId)
    request.setAttribute("theme", theme)
    return true
  }
}
```

## Theme Switching

### User-Initiated Theme Switching

Allow users to switch between available themes:

```kotlin
@RestController
@RequestMapping("/api/themes")
class ThemeController(
  private val themeService: ThemeService,
  private val tenantContext: TenantContext
) {
  @PostMapping("/{themeId}/activate")
  suspend fun activateTheme(@PathVariable themeId: String) {
    val tenantId = tenantContext.getCurrentTenantId()
    themeService.activateTheme(tenantId, themeId)
  }
  
  @GetMapping("/available")
  suspend fun getAvailableThemes(): List<Theme> {
    val tenantId = tenantContext.getCurrentTenantId()
    return themeService.getAvailableThemes(tenantId)
  }
}
```

### Scheduled Theme Switching

Support scheduled theme changes (e.g., seasonal themes):

```kotlin
@Scheduled(cron = "0 0 * * * *") // Every hour
suspend fun applyScheduledThemes() {
  val now = Instant.now()
  val scheduledThemes = themeRepository.findScheduledThemesForTime(now)
  
  for (scheduledTheme in scheduledThemes) {
    themeService.activateTheme(
      scheduledTheme.tenantId,
      scheduledTheme.themeId
    )
  }
}
```

## Performance Considerations

### Lazy Loading

Load theme assets only when needed:

```kotlin
data class Theme(
  val id: String,
  val colors: Colors,
  val typography: Typography,
  val branding: Branding,
  val assets: Lazy<ThemeAssets> = lazy { loadAssets() }
)
```

### Asset Optimization

Optimize theme assets for fast delivery:

- Minify JSON theme definitions
- Compress images (WebP format)
- Use CDN with geographic distribution
- Implement asset versioning for cache busting

### Preloading

Preload themes for faster switching:

```kotlin
suspend fun preloadThemes(tenantId: String) {
  val themes = themeRepository.findByTenantId(tenantId)
  for (theme in themes) {
    cacheManager.put("theme:$tenantId:v${theme.version}", theme)
  }
}
```

## Best Practices

1. **Immutable Themes**: Once published, themes should be immutable. Create new versions for changes.
2. **Validation**: Validate theme data against schema before saving.
3. **Audit Trail**: Log all theme changes for compliance and debugging.
4. **Gradual Rollout**: Use feature flags to gradually roll out new themes.
5. **Fallback Theme**: Always have a default fallback theme if active theme fails to load.
6. **Testing**: Test theme changes in draft mode before publishing.
7. **Documentation**: Document theme structure and available customization options.
8. **Monitoring**: Monitor theme loading performance and cache hit rates.

## References

- [Material Design 3 Theming](https://m3.material.io/foundations/design-tokens/overview)
- [Design Tokens Community Group](https://www.designtokens.org/)
- [CSS Custom Properties](https://developer.mozilla.org/en-US/docs/Web/CSS/--*)
