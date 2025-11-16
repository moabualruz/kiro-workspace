# Asset Management for White-Labeling

## Overview

Asset management covers storing, versioning, and delivering tenant-specific assets (logos, images, fonts) efficiently. This guide covers CDN integration, asset versioning, and optimization strategies.

## Asset Organization

### Directory Structure

```
assets/
├── tenants/
│   ├── {tenant-id}/
│   │   ├── logos/
│   │   │   ├── logo-primary.png
│   │   │   ├── logo-secondary.png
│   │   │   ├── favicon.ico
│   │   │   └── apple-touch-icon.png
│   │   ├── images/
│   │   │   ├── banner.jpg
│   │   │   ├── hero.jpg
│   │   │   └── background.png
│   │   ├── fonts/
│   │   │   ├── custom-font.woff2
│   │   │   └── custom-font.woff
│   │   └── metadata.json
├── shared/
│   ├── icons/
│   ├── illustrations/
│   └── patterns/
└── cdn-config.json
```

### Asset Metadata

```json
{
  "tenantId": "tenant-uuid",
  "assets": {
    "logo": {
      "primary": {
        "url": "https://cdn.example.com/tenants/tenant-uuid/logos/logo-primary.png",
        "version": "1.0.0",
        "size": 2048,
        "format": "png",
        "dimensions": { "width": 200, "height": 50 },
        "uploadedAt": "2025-01-15T10:00:00Z",
        "expiresAt": null
      },
      "secondary": {
        "url": "https://cdn.example.com/tenants/tenant-uuid/logos/logo-secondary.png",
        "version": "1.0.0",
        "size": 1024,
        "format": "png",
        "dimensions": { "width": 100, "height": 100 },
        "uploadedAt": "2025-01-15T10:00:00Z",
        "expiresAt": null
      }
    },
    "favicon": {
      "url": "https://cdn.example.com/tenants/tenant-uuid/logos/favicon.ico",
      "version": "1.0.0",
      "size": 256,
      "format": "ico",
      "uploadedAt": "2025-01-15T10:00:00Z",
      "expiresAt": null
    }
  }
}
```

## CDN Integration

### CDN Setup

```typescript
// lib/cdn-manager.ts

interface CDNConfig {
  provider: 'cloudflare' | 'aws-cloudfront' | 'bunny' | 'fastly';
  domain: string;
  apiKey: string;
  apiSecret: string;
}

class CDNManager {
  private config: CDNConfig;

  constructor(config: CDNConfig) {
    this.config = config;
  }

  async uploadAsset(
    tenantId: string,
    file: File,
    assetType: string
  ): Promise<string> {
    const path = `tenants/${tenantId}/${assetType}/${file.name}`;
    const url = await this.uploadToProvider(path, file);
    return url;
  }

  async deleteAsset(tenantId: string, assetPath: string): Promise<void> {
    const path = `tenants/${tenantId}/${assetPath}`;
    await this.deleteFromProvider(path);
  }

  async purgeCache(tenantId: string): Promise<void> {
    const pattern = `tenants/${tenantId}/*`;
    await this.purgeFromProvider(pattern);
  }

  private async uploadToProvider(path: string, file: File): Promise<string> {
    switch (this.config.provider) {
      case 'cloudflare':
        return this.uploadToCloudflare(path, file);
      case 'aws-cloudfront':
        return this.uploadToAWS(path, file);
      case 'bunny':
        return this.uploadToBunny(path, file);
      case 'fastly':
        return this.uploadToFastly(path, file);
      default:
        throw new Error(`Unknown CDN provider: ${this.config.provider}`);
    }
  }

  private async uploadToCloudflare(path: string, file: File): Promise<string> {
    const formData = new FormData();
    formData.append('file', file);

    const response = await fetch(
      `https://api.cloudflare.com/client/v4/accounts/${this.config.apiKey}/storage/kv/namespaces`,
      {
        method: 'POST',
        headers: {
          'X-Auth-Key': this.config.apiSecret,
        },
        body: formData,
      }
    );

    const data = await response.json();
    return `${this.config.domain}/${path}`;
  }

  private async uploadToAWS(path: string, file: File): Promise<string> {
    // AWS S3 upload implementation
    return `${this.config.domain}/${path}`;
  }

  private async uploadToBunny(path: string, file: File): Promise<string> {
    // Bunny CDN upload implementation
    return `${this.config.domain}/${path}`;
  }

  private async uploadToFastly(path: string, file: File): Promise<string> {
    // Fastly upload implementation
    return `${this.config.domain}/${path}`;
  }

  private async purgeFromProvider(pattern: string): Promise<void> {
    // Purge cache based on provider
  }

  private async deleteFromProvider(path: string): Promise<void> {
    // Delete asset based on provider
  }
}
```

### Cloudflare Workers Example

```typescript
// worker.ts - Cloudflare Worker for asset serving

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    const tenantId = url.pathname.split('/')[2];

    // Check cache
    const cache = caches.default;
    let response = await cache.match(request);

    if (!response) {
      // Fetch from origin
      response = await env.ASSETS_BUCKET.get(url.pathname);

      if (!response) {
        return new Response('Not Found', { status: 404 });
      }

      // Add cache headers
      const headers = new Headers(response.headers);
      headers.set('Cache-Control', 'public, max-age=31536000, immutable');
      headers.set('X-Tenant-ID', tenantId);

      response = new Response(response.body, {
        status: response.status,
        statusText: response.statusText,
        headers,
      });

      // Cache the response
      await cache.put(request, response.clone());
    }

    return response;
  },
};
```

## Asset Versioning

### Version Management

```typescript
interface AssetVersion {
  id: string;
  tenantId: string;
  assetType: string;
  version: string;
  url: string;
  size: number;
  hash: string;
  uploadedAt: Date;
  isActive: boolean;
}

class AssetVersionManager {
  async uploadAssetVersion(
    tenantId: string,
    assetType: string,
    file: File
  ): Promise<AssetVersion> {
    const hash = await this.calculateHash(file);
    const version = await this.getNextVersion(tenantId, assetType);
    const url = await this.uploadToCDN(tenantId, assetType, file, version);

    const assetVersion: AssetVersion = {
      id: generateUUID(),
      tenantId,
      assetType,
      version,
      url,
      size: file.size,
      hash,
      uploadedAt: new Date(),
      isActive: true,
    };

    await this.saveAssetVersion(assetVersion);
    return assetVersion;
  }

  async rollbackAsset(tenantId: string, assetType: string, version: string): Promise<void> {
    const previousVersion = await this.getAssetVersion(tenantId, assetType, version);
    if (!previousVersion) {
      throw new Error(`Version ${version} not found`);
    }

    // Set as active
    await this.setActiveVersion(tenantId, assetType, version);

    // Purge CDN cache
    await this.purgeAssetCache(tenantId, assetType);
  }

  private async calculateHash(file: File): Promise<string> {
    const buffer = await file.arrayBuffer();
    const hashBuffer = await crypto.subtle.digest('SHA-256', buffer);
    const hashArray = Array.from(new Uint8Array(hashBuffer));
    return hashArray.map((b) => b.toString(16).padStart(2, '0')).join('');
  }

  private async getNextVersion(tenantId: string, assetType: string): Promise<string> {
    const versions = await this.getAssetVersions(tenantId, assetType);
    const latestVersion = versions[0]?.version || '0.0.0';
    const [major, minor, patch] = latestVersion.split('.').map(Number);
    return `${major}.${minor}.${patch + 1}`;
  }
}
```

## Image Optimization

### Responsive Images

```typescript
interface ImageOptimizationConfig {
  formats: ('webp' | 'avif' | 'jpg' | 'png')[];
  sizes: number[];
  quality: number;
}

class ImageOptimizer {
  async optimizeImage(
    file: File,
    config: ImageOptimizationConfig
  ): Promise<Map<string, Blob>> {
    const optimized = new Map<string, Blob>();

    for (const format of config.formats) {
      for (const size of config.sizes) {
        const key = `${size}w.${format}`;
        const blob = await this.resizeAndConvert(file, size, format, config.quality);
        optimized.set(key, blob);
      }
    }

    return optimized;
  }

  private async resizeAndConvert(
    file: File,
    width: number,
    format: string,
    quality: number
  ): Promise<Blob> {
    // Use sharp or similar library for image processing
    // This is a placeholder
    return file;
  }
}
```

### Responsive Image HTML

```html
<picture>
  <source
    srcset="
      https://cdn.example.com/tenants/tenant-id/images/logo-300w.avif 300w,
      https://cdn.example.com/tenants/tenant-id/images/logo-600w.avif 600w,
      https://cdn.example.com/tenants/tenant-id/images/logo-1200w.avif 1200w
    "
    type="image/avif"
  />
  <source
    srcset="
      https://cdn.example.com/tenants/tenant-id/images/logo-300w.webp 300w,
      https://cdn.example.com/tenants/tenant-id/images/logo-600w.webp 600w,
      https://cdn.example.com/tenants/tenant-id/images/logo-1200w.webp 1200w
    "
    type="image/webp"
  />
  <img
    src="https://cdn.example.com/tenants/tenant-id/images/logo-600w.jpg"
    alt="Tenant Logo"
    sizes="(max-width: 600px) 100vw, 600px"
  />
</picture>
```

## Font Management

### Font Loading

```typescript
interface FontConfig {
  family: string;
  weights: number[];
  formats: ('woff2' | 'woff')[];
  display: 'auto' | 'block' | 'swap' | 'fallback' | 'optional';
}

class FontManager {
  async loadTenantFonts(tenantId: string): Promise<void> {
    const fonts = await this.getTenantFonts(tenantId);

    for (const font of fonts) {
      this.injectFontFace(font);
    }
  }

  private injectFontFace(font: FontConfig): void {
    const fontFace = `
      @font-face {
        font-family: '${font.family}';
        font-display: ${font.display};
        ${font.weights
          .map(
            (weight) => `
          src: ${font.formats
            .map(
              (format) =>
                `url('https://cdn.example.com/fonts/${font.family}-${weight}.${format}') format('${format}')`
            )
            .join(', ')};
          font-weight: ${weight};
        `
          )
          .join('\n')}
      }
    `;

    const style = document.createElement('style');
    style.textContent = fontFace;
    document.head.appendChild(style);
  }
}
```

### CSS Font Declaration

```css
@font-face {
  font-family: 'CustomFont';
  font-display: swap;
  src: url('https://cdn.example.com/tenants/tenant-id/fonts/custom-font-400.woff2')
      format('woff2'),
    url('https://cdn.example.com/tenants/tenant-id/fonts/custom-font-400.woff')
      format('woff');
  font-weight: 400;
}

@font-face {
  font-family: 'CustomFont';
  font-display: swap;
  src: url('https://cdn.example.com/tenants/tenant-id/fonts/custom-font-700.woff2')
      format('woff2'),
    url('https://cdn.example.com/tenants/tenant-id/fonts/custom-font-700.woff')
      format('woff');
  font-weight: 700;
}

body {
  font-family: 'CustomFont', sans-serif;
}
```

## Asset Caching Strategy

### Cache Headers

```typescript
interface CacheConfig {
  maxAge: number; // seconds
  sMaxAge: number; // CDN cache
  immutable: boolean;
  public: boolean;
}

const cacheStrategies: Record<string, CacheConfig> = {
  logo: {
    maxAge: 31536000, // 1 year
    sMaxAge: 31536000,
    immutable: true,
    public: true,
  },
  banner: {
    maxAge: 86400, // 1 day
    sMaxAge: 604800, // 7 days
    immutable: false,
    public: true,
  },
  dynamic: {
    maxAge: 0,
    sMaxAge: 0,
    immutable: false,
    public: false,
  },
};

function getCacheHeader(assetType: string): string {
  const config = cacheStrategies[assetType] || cacheStrategies.dynamic;
  const parts = [];

  if (config.public) parts.push('public');
  else parts.push('private');

  parts.push(`max-age=${config.maxAge}`);
  parts.push(`s-maxage=${config.sMaxAge}`);

  if (config.immutable) parts.push('immutable');

  return parts.join(', ');
}
```

## Best Practices

1. **Use CDN**: Always serve assets from CDN for global distribution
2. **Optimize Images**: Use modern formats (WebP, AVIF) with fallbacks
3. **Version Assets**: Use content hashing for cache busting
4. **Lazy Load**: Load assets only when needed
5. **Monitor Usage**: Track asset usage and storage costs
6. **Backup Strategy**: Maintain backups of all tenant assets
7. **Security**: Validate file types and sizes
8. **Compliance**: Ensure assets comply with data residency requirements

## References

- [Cloudflare CDN Documentation](https://developers.cloudflare.com/)
- [AWS CloudFront Documentation](https://docs.aws.amazon.com/cloudfront/)
- [Image Optimization Best Practices](https://web.dev/image-optimization/)
- [Web Font Loading Best Practices](https://web.dev/font-display/)
