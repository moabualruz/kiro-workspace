# Custom Domain Mapping for SaaS

## Overview

Custom domain mapping allows tenants to use their own domains instead of subdomains. This guide covers DNS configuration, SSL certificate automation, and routing strategies.

## Domain Mapping Strategies

### 1. Subdomain Strategy (Simplest)

```
tenant-1.example.com → Tenant 1
tenant-2.example.com → Tenant 2
```

**Pros**: Simple DNS setup, single SSL certificate (wildcard)
**Cons**: Limited branding, shared domain

### 2. Custom Domain Strategy (Full Branding)

```
acme.com → Tenant 1
techstart.io → Tenant 2
```

**Pros**: Full branding, professional appearance
**Cons**: Complex DNS setup, per-domain SSL certificates

### 3. Hybrid Strategy (Recommended)

```
acme.com → Tenant 1 (custom domain)
tenant-2.example.com → Tenant 2 (subdomain)
```

**Pros**: Flexibility, supports both custom and subdomain
**Cons**: More complex routing logic

## DNS Configuration

### CNAME Record Setup

```dns
; Tenant 1 - Custom domain
acme.com.          CNAME   app.example.com.

; Tenant 2 - Subdomain
tenant-2.example.com.  CNAME   app.example.com.
```

### A Record Setup (Alternative)

```dns
; Point directly to load balancer IP
acme.com.          A       203.0.113.42
tenant-2.example.com.  A       203.0.113.42
```

### MX Records (Email)

```dns
; Email configuration for custom domain
acme.com.          MX      10 mail.acme.com.
acme.com.          MX      20 mail2.acme.com.
```

## SSL Certificate Management

### Wildcard Certificate (Subdomains)

```bash
# Generate wildcard certificate for subdomains
certbot certonly --dns-cloudflare \
  -d "*.example.com" \
  -d "example.com"
```

### Per-Domain Certificates

```bash
# Generate certificate for custom domain
certbot certonly --dns-cloudflare \
  -d "acme.com" \
  -d "www.acme.com"
```

### Automated Certificate Management

```typescript
// lib/certificate-manager.ts

interface CertificateConfig {
  domain: string;
  email: string;
  provider: 'letsencrypt' | 'acme' | 'custom';
}

class CertificateManager {
  async issueCertificate(config: CertificateConfig): Promise<Certificate> {
    switch (config.provider) {
      case 'letsencrypt':
        return this.issueLetsEncryptCertificate(config);
      case 'acme':
        return this.issueACMECertificate(config);
      case 'custom':
        return this.issueCustomCertificate(config);
    }
  }

  private async issueLetsEncryptCertificate(config: CertificateConfig): Promise<Certificate> {
    // Use ACME protocol to issue certificate
    const acme = new ACMEClient({
      directoryUrl: 'https://acme-v02.api.letsencrypt.org/directory',
    });

    const certificate = await acme.issueCertificate({
      domain: config.domain,
      email: config.email,
      challengeType: 'dns-01', // or 'http-01'
    });

    return certificate;
  }

  async renewCertificate(domain: string): Promise<Certificate> {
    const certificate = await this.getCertificate(domain);
    const daysUntilExpiry = this.calculateDaysUntilExpiry(certificate.expiresAt);

    if (daysUntilExpiry < 30) {
      return this.issueCertificate({
        domain,
        email: certificate.email,
        provider: 'letsencrypt',
      });
    }

    return certificate;
  }

  async revokeCertificate(domain: string): Promise<void> {
    const certificate = await this.getCertificate(domain);
    // Revoke certificate
  }

  private calculateDaysUntilExpiry(expiresAt: Date): number {
    const now = new Date();
    const diff = expiresAt.getTime() - now.getTime();
    return Math.floor(diff / (1000 * 60 * 60 * 24));
  }
}
```

### Cloudflare SSL/TLS

```typescript
// Using Cloudflare API for SSL management

class CloudflareSSLManager {
  async setupSSL(domain: string, tenantId: string): Promise<void> {
    const response = await fetch(
      `https://api.cloudflare.com/client/v4/zones/${this.zoneId}/ssl/certificate_packs`,
      {
        method: 'POST',
        headers: {
          'X-Auth-Email': this.email,
          'X-Auth-Key': this.apiKey,
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          type: 'advanced',
          hosts: [domain, `www.${domain}`],
          certificate_authority: 'letsencrypt',
          cloudflare_branding: false,
        }),
      }
    );

    const data = await response.json();
    return data.result;
  }
}
```

## Domain Routing

### Nginx Configuration

```nginx
# nginx.conf

# Map domain to tenant
map $host $tenant_id {
  default "unknown";
  "acme.com" "tenant-1";
  "www.acme.com" "tenant-1";
  "techstart.io" "tenant-2";
  "www.techstart.io" "tenant-2";
  "~^(?<subdomain>.+)\.example\.com$" "subdomain-$subdomain";
}

server {
  listen 443 ssl http2;
  server_name ~^(.+)$;

  ssl_certificate /etc/letsencrypt/live/$host/fullchain.pem;
  ssl_certificate_key /etc/letsencrypt/live/$host/privkey.pem;

  location / {
    proxy_pass http://backend;
    proxy_set_header X-Tenant-ID $tenant_id;
    proxy_set_header X-Original-Host $host;
    proxy_set_header Host $host;
  }
}
```

### Spring Boot Configuration

```kotlin
// TenantResolver.kt

@Component
class TenantResolver(
  private val domainMappingService: DomainMappingService
) {
  suspend fun resolveTenant(host: String): String? {
    // Check custom domain mapping
    val mapping = domainMappingService.findByDomain(host)
    if (mapping != null) {
      return mapping.tenantId
    }

    // Check subdomain pattern
    val subdomainPattern = Regex("^([a-z0-9-]+)\\.example\\.com$")
    val match = subdomainPattern.find(host)
    if (match != null) {
      val subdomain = match.groupValues[1]
      return "subdomain-$subdomain"
    }

    return null
  }
}

@Component
class TenantInterceptor(
  private val tenantResolver: TenantResolver,
  private val tenantContext: TenantContext
) : HandlerInterceptor {
  override suspend fun preHandle(
    request: HttpServletRequest,
    response: HttpServletResponse,
    handler: Any
  ): Boolean {
    val host = request.getHeader("Host")
    val tenantId = tenantResolver.resolveTenant(host)
      ?: throw TenantNotFoundException("No tenant found for host: $host")

    tenantContext.setCurrentTenant(tenantId)
    return true
  }
}
```

## Domain Management API

### Domain Registration

```typescript
interface DomainMapping {
  id: string;
  tenantId: string;
  domain: string;
  status: 'pending' | 'verified' | 'active' | 'failed';
  certificateStatus: 'pending' | 'issued' | 'expired' | 'failed';
  createdAt: Date;
  verifiedAt?: Date;
  certificateExpiresAt?: Date;
}

@RestController
@RequestMapping('/api/domains')
class DomainController(
  private val domainService: DomainService,
  private val tenantContext: TenantContext
) {
  @PostMapping
  suspend fun addDomain(@RequestBody request: AddDomainRequest): DomainMapping {
    val tenantId = tenantContext.getCurrentTenantId()
    return domainService.addDomain(tenantId, request.domain)
  }

  @GetMapping
  suspend fun listDomains(): List<DomainMapping> {
    val tenantId = tenantContext.getCurrentTenantId()
    return domainService.listDomains(tenantId)
  }

  @DeleteMapping('/{domainId}')
  suspend fun removeDomain(@PathVariable domainId: String) {
    val tenantId = tenantContext.getCurrentTenantId()
    domainService.removeDomain(tenantId, domainId)
  }

  @PostMapping('/{domainId}/verify')
  suspend fun verifyDomain(@PathVariable domainId: String): DomainMapping {
    val tenantId = tenantContext.getCurrentTenantId()
    return domainService.verifyDomain(tenantId, domainId)
  }
}
```

### Domain Verification

```typescript
class DomainVerificationService {
  async verifyDomain(domain: string): Promise<boolean> {
    // Method 1: DNS TXT record verification
    const txtRecords = await this.resolveTXT(domain);
    const verificationToken = `acme-verification-${domain}`;

    if (txtRecords.includes(verificationToken)) {
      return true;
    }

    // Method 2: HTTP verification
    const response = await fetch(`http://${domain}/.well-known/acme-challenge/${verificationToken}`);
    return response.ok;
  }

  private async resolveTXT(domain: string): Promise<string[]> {
    // Use DNS library to resolve TXT records
    const records = await dns.resolveTxt(domain);
    return records.flat();
  }
}
```

## Subdomain Strategy

### Automatic Subdomain Assignment

```typescript
class SubdomainService {
  async assignSubdomain(tenantId: string, tenantName: string): Promise<string> {
    const subdomain = this.generateSubdomain(tenantName);

    // Check availability
    const exists = await this.subdomainExists(subdomain);
    if (exists) {
      return this.assignSubdomain(tenantId, `${tenantName}-${generateRandomId()}`);
    }

    // Create DNS record
    await this.createDNSRecord(subdomain);

    // Issue certificate
    await this.issueCertificate(subdomain);

    return subdomain;
  }

  private generateSubdomain(tenantName: string): string {
    return tenantName
      .toLowerCase()
      .replace(/[^a-z0-9]/g, '-')
      .replace(/-+/g, '-')
      .replace(/^-|-$/g, '');
  }
}
```

## Monitoring and Maintenance

### Certificate Expiry Monitoring

```typescript
@Scheduled(cron = "0 0 * * *") // Daily
suspend fun checkCertificateExpiry() {
  val domains = domainRepository.findAll()

  for (domain in domains) {
    val daysUntilExpiry = certificateManager.calculateDaysUntilExpiry(domain.certificateExpiresAt)

    if (daysUntilExpiry < 30) {
      logger.warn("Certificate expiring soon for domain: ${domain.domain}")
      certificateManager.renewCertificate(domain.domain)
    }

    if (daysUntilExpiry < 0) {
      logger.error("Certificate expired for domain: ${domain.domain}")
      // Send alert to tenant
    }
  }
}
```

### DNS Health Check

```typescript
@Scheduled(cron = "0 */6 * * *") // Every 6 hours
suspend fun checkDNSHealth() {
  val domains = domainRepository.findAll()

  for (domain in domains) {
    try {
      val resolved = await dns.resolve(domain.domain)
      if (resolved != expectedIP) {
        logger.warn("DNS resolution mismatch for domain: ${domain.domain}")
      }
    } catch (e: Exception) {
      logger.error("DNS resolution failed for domain: ${domain.domain}", e)
    }
  }
}
```

## Best Practices

1. **Use Wildcard Certificates**: For subdomains, use wildcard certificates
2. **Automate Certificate Renewal**: Set up automatic renewal before expiry
3. **Monitor Expiry**: Alert when certificates are expiring
4. **Validate Domains**: Verify domain ownership before activation
5. **Rate Limiting**: Implement rate limiting per domain
6. **Backup DNS**: Use multiple DNS providers for redundancy
7. **Security**: Implement DNSSEC for domain security
8. **Documentation**: Document domain setup process for tenants

## References

- [Let's Encrypt Documentation](https://letsencrypt.org/docs/)
- [ACME Protocol (RFC 8555)](https://tools.ietf.org/html/rfc8555)
- [Cloudflare SSL/TLS Documentation](https://developers.cloudflare.com/ssl/)
- [DNS Best Practices](https://www.cloudflare.com/learning/dns/dns-security/)
