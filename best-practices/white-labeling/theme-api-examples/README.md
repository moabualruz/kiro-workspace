# Theme API Examples

This directory contains example API endpoints for managing themes in a multi-tenant SaaS application.

## Endpoints

### Get Active Theme

```
GET /api/themes/active
```

Returns the currently active theme for the tenant.

**Response:**

```json
{
  "id": "theme-uuid",
  "tenantId": "tenant-uuid",
  "name": "Acme Corp Theme",
  "version": "1.0.0",
  "status": "active",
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
  }
}
```

### List Available Themes

```
GET /api/themes
```

Returns all available themes for the tenant.

**Query Parameters:**

- `status`: Filter by status (active, draft, archived)
- `limit`: Number of results (default: 20)
- `offset`: Pagination offset (default: 0)

**Response:**

```json
{
  "data": [
    {
      "id": "theme-uuid-1",
      "name": "Acme Corp Theme",
      "version": "1.0.0",
      "status": "active",
      "isDefault": true
    },
    {
      "id": "theme-uuid-2",
      "name": "Acme Corp Theme - Dark",
      "version": "1.0.0",
      "status": "draft",
      "isDefault": false
    }
  ],
  "total": 2,
  "limit": 20,
  "offset": 0
}
```

### Get Theme by ID

```
GET /api/themes/{themeId}
```

Returns a specific theme.

**Response:**

```json
{
  "id": "theme-uuid",
  "tenantId": "tenant-uuid",
  "name": "Acme Corp Theme",
  "version": "1.0.0",
  "status": "active",
  "colors": { ... },
  "typography": { ... },
  "branding": { ... }
}
```

### Create Theme

```
POST /api/themes
```

Creates a new theme for the tenant.

**Request Body:**

```json
{
  "name": "Acme Corp Theme - Dark",
  "colors": {
    "primary": "#1E1E1E",
    "secondary": "#333333",
    "background": "#000000",
    "surface": "#1A1A1A",
    "text": "#FFFFFF"
  },
  "typography": {
    "fontFamily": "Inter, sans-serif",
    "headingScale": 1.2,
    "baseSize": 16
  },
  "branding": {
    "logoUrl": "https://cdn.example.com/logos/acme-logo-dark.png",
    "faviconUrl": "https://cdn.example.com/logos/acme-favicon.ico",
    "brandName": "Acme Corp"
  }
}
```

**Response:** (201 Created)

```json
{
  "id": "theme-uuid",
  "tenantId": "tenant-uuid",
  "name": "Acme Corp Theme - Dark",
  "version": "1.0.0",
  "status": "draft",
  "colors": { ... },
  "typography": { ... },
  "branding": { ... },
  "createdAt": "2025-01-15T10:00:00Z"
}
```

### Update Theme

```
PUT /api/themes/{themeId}
```

Updates an existing theme.

**Request Body:**

```json
{
  "name": "Acme Corp Theme - Dark v2",
  "colors": {
    "primary": "#2E2E2E"
  }
}
```

**Response:**

```json
{
  "id": "theme-uuid",
  "name": "Acme Corp Theme - Dark v2",
  "colors": { ... },
  "updatedAt": "2025-01-15T11:00:00Z"
}
```

### Activate Theme

```
POST /api/themes/{themeId}/activate
```

Sets a theme as the active theme for the tenant.

**Response:**

```json
{
  "id": "theme-uuid",
  "status": "active",
  "activatedAt": "2025-01-15T11:30:00Z"
}
```

### Publish Theme

```
POST /api/themes/{themeId}/publish
```

Publishes a draft theme, making it available for activation.

**Response:**

```json
{
  "id": "theme-uuid",
  "status": "published",
  "publishedAt": "2025-01-15T11:45:00Z"
}
```

### Delete Theme

```
DELETE /api/themes/{themeId}
```

Deletes a theme (only draft themes can be deleted).

**Response:** (204 No Content)

### Get Theme Versions

```
GET /api/themes/{themeId}/versions
```

Returns all versions of a theme.

**Response:**

```json
{
  "data": [
    {
      "version": "1.0.0",
      "status": "published",
      "createdAt": "2025-01-15T10:00:00Z",
      "publishedAt": "2025-01-15T10:30:00Z"
    },
    {
      "version": "0.9.0",
      "status": "archived",
      "createdAt": "2025-01-14T10:00:00Z",
      "publishedAt": "2025-01-14T10:30:00Z"
    }
  ]
}
```

### Rollback Theme

```
POST /api/themes/{themeId}/rollback
```

Rolls back to a previous version of a theme.

**Request Body:**

```json
{
  "version": "0.9.0"
}
```

**Response:**

```json
{
  "id": "theme-uuid",
  "version": "0.9.0",
  "status": "active",
  "rolledBackAt": "2025-01-15T12:00:00Z"
}
```

## Error Responses

### 400 Bad Request

```json
{
  "error": "INVALID_THEME_DATA",
  "message": "Theme colors must be valid hex values",
  "details": {
    "field": "colors.primary",
    "value": "invalid-color"
  }
}
```

### 404 Not Found

```json
{
  "error": "THEME_NOT_FOUND",
  "message": "Theme with ID 'theme-uuid' not found"
}
```

### 409 Conflict

```json
{
  "error": "THEME_ALREADY_ACTIVE",
  "message": "Theme is already active"
}
```

## Implementation Examples

### Kotlin/Spring Boot

```kotlin
@RestController
@RequestMapping("/api/themes")
class ThemeController(
  private val themeService: ThemeService,
  private val tenantContext: TenantContext
) {
  @GetMapping("/active")
  suspend fun getActiveTheme(): ResponseEntity<ThemeDTO> {
    val tenantId = tenantContext.getCurrentTenantId()
    val theme = themeService.getActiveTheme(tenantId)
    return ResponseEntity.ok(theme.toDTO())
  }

  @GetMapping
  suspend fun listThemes(
    @RequestParam(required = false) status: String?,
    @RequestParam(defaultValue = "20") limit: Int,
    @RequestParam(defaultValue = "0") offset: Int
  ): ResponseEntity<PagedResponse<ThemeDTO>> {
    val tenantId = tenantContext.getCurrentTenantId()
    val themes = themeService.listThemes(tenantId, status, limit, offset)
    return ResponseEntity.ok(themes)
  }

  @PostMapping("/{themeId}/activate")
  suspend fun activateTheme(@PathVariable themeId: String): ResponseEntity<ThemeDTO> {
    val tenantId = tenantContext.getCurrentTenantId()
    val theme = themeService.activateTheme(tenantId, themeId)
    return ResponseEntity.ok(theme.toDTO())
  }
}
```

### TypeScript/Express

```typescript
import express from 'express';
import { ThemeService } from './theme-service';
import { tenantMiddleware } from './middleware/tenant';

const router = express.Router();
const themeService = new ThemeService();

router.get('/active', tenantMiddleware, async (req, res) => {
  const tenantId = req.tenantId;
  const theme = await themeService.getActiveTheme(tenantId);
  res.json(theme);
});

router.post('/:themeId/activate', tenantMiddleware, async (req, res) => {
  const tenantId = req.tenantId;
  const { themeId } = req.params;
  const theme = await themeService.activateTheme(tenantId, themeId);
  res.json(theme);
});

export default router;
```

## Rate Limiting

Theme API endpoints are rate limited:

- **Authenticated Users**: 100 requests per minute
- **Public Endpoints**: 10 requests per minute

Rate limit headers:

```
X-RateLimit-Limit: 100
X-RateLimit-Remaining: 95
X-RateLimit-Reset: 1642252800
```

## Webhooks

Theme changes trigger webhooks:

```json
{
  "event": "theme.activated",
  "timestamp": "2025-01-15T12:00:00Z",
  "data": {
    "themeId": "theme-uuid",
    "tenantId": "tenant-uuid",
    "previousThemeId": "theme-uuid-old"
  }
}
```

Webhook events:

- `theme.created`
- `theme.updated`
- `theme.published`
- `theme.activated`
- `theme.deleted`
