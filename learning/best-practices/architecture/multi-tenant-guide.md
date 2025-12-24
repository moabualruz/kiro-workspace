# Multi-Tenant Architecture Guide

**Purpose**: Comprehensive guidance for designing and implementing multi-tenant systems.

**Applies To**: All projects supporting multiple independent customers/organizations.

---

## Core Concepts

### Multi-Tenancy Models

#### 1. Shared Database, Shared Schema (Recommended for SaaS)
```
┌─────────────────────────────────────┐
│      Single Database                │
├─────────────────────────────────────┤
│  Tenant A Data  │  Tenant B Data    │
│  (tenant_id=1)  │  (tenant_id=2)    │
└─────────────────────────────────────┘
```

**Pros**: Cost-efficient, easy scaling, simple deployment
**Cons**: Data isolation complexity, security critical

#### 2. Shared Database, Separate Schemas
```
┌─────────────────────────────────────┐
│      Single Database                │
├─────────────────────────────────────┤
│  Schema A       │  Schema B         │
│  (tenant_id=1)  │  (tenant_id=2)    │
└─────────────────────────────────────┘
```

**Pros**: Better isolation, easier compliance
**Cons**: Schema management overhead, higher cost

#### 3. Separate Databases (Highest Isolation)
```
┌──────────────────┐  ┌──────────────────┐
│  Database A      │  │  Database B      │
│  (Tenant A)      │  │  (Tenant B)      │
└──────────────────┘  └──────────────────┘
```

**Pros**: Complete isolation, compliance-friendly
**Cons**: Highest cost, complex management

---

## Tenant Identification

### Tenant Context Propagation

**HTTP Header**:
```typescript
// Middleware
app.use((req, res, next) => {
  const tenantId = req.headers['x-tenant-id'] as string;
  
  if (!tenantId) {
    return res.status(400).json({ error: 'Missing tenant ID' });
  }
  
  req.tenantId = tenantId;
  next();
});
```

**JWT Token**:
```typescript
// Token payload
{
  "sub": "user-123",
  "tenant_id": "tenant-456",
  "roles": ["user", "admin"],
  "exp": 1640995200
}

// Middleware
app.use((req, res, next) => {
  const token = req.headers.authorization?.split(' ')[1];
  
  try {
    const decoded = jwt.verify(token, process.env.JWT_SECRET);
    req.tenantId = decoded.tenant_id;
    req.userId = decoded.sub;
    next();
  } catch (error) {
    res.status(401).json({ error: 'Invalid token' });
  }
});
```

**Subdomain**:
```typescript
// Extract from subdomain
const subdomain = req.hostname.split('.')[0];
const tenantId = subdomainToTenantMap[subdomain];

if (!tenantId) {
  return res.status(404).json({ error: 'Tenant not found' });
}

req.tenantId = tenantId;
```

**URL Path**:
```typescript
// Extract from URL
app.get('/tenants/:tenantId/users', (req, res) => {
  const tenantId = req.params.tenantId;
  req.tenantId = tenantId;
  // Handle request
});
```

---

## Data Isolation

### Row-Level Security

**Database Level**:
```sql
-- PostgreSQL RLS
CREATE POLICY tenant_isolation ON users
  USING (tenant_id = current_setting('app.current_tenant_id')::uuid);

ALTER TABLE users ENABLE ROW LEVEL SECURITY;

-- Set tenant context
SET app.current_tenant_id = 'tenant-123';

-- Query automatically filtered
SELECT * FROM users; -- Only returns tenant-123 users
```

**Application Level**:
```typescript
class UserRepository {
  async getUsers(tenantId: string): Promise<User[]> {
    return db.query(
      'SELECT * FROM users WHERE tenant_id = ?',
      [tenantId]
    );
  }

  async getUserById(tenantId: string, userId: string): Promise<User | null> {
    return db.queryOne(
      'SELECT * FROM users WHERE id = ? AND tenant_id = ?',
      [userId, tenantId]
    );
  }
}
```

### Tenant Validation

```typescript
class TenantGuard {
  async canActivate(context: ExecutionContext): Promise<boolean> {
    const request = context.switchToHttp().getRequest();
    const tenantId = request.tenantId;
    const userId = request.userId;

    // Verify user belongs to tenant
    const user = await this.userService.getUser(userId);
    
    if (user.tenantId !== tenantId) {
      throw new ForbiddenException('User does not belong to this tenant');
    }

    return true;
  }
}

@Controller('/users')
@UseGuards(TenantGuard)
export class UserController {
  // Routes automatically validated
}
```

---

## Tenant Configuration

### Per-Tenant Settings

**Database Storage**:
```sql
CREATE TABLE tenant_settings (
  id UUID PRIMARY KEY,
  tenant_id UUID NOT NULL UNIQUE,
  settings JSONB NOT NULL,
  created_at TIMESTAMP NOT NULL,
  updated_at TIMESTAMP NOT NULL,
  FOREIGN KEY (tenant_id) REFERENCES tenants(id)
);

-- Example settings
{
  "theme": "dark",
  "language": "en",
  "timezone": "UTC",
  "features": {
    "advanced_reporting": true,
    "api_access": true,
    "custom_branding": false
  },
  "limits": {
    "users": 100,
    "storage_gb": 50,
    "api_calls_per_day": 10000
  }
}
```

**In-Memory Cache**:
```typescript
class TenantConfigService {
  private cache = new Map<string, TenantConfig>();

  async getConfig(tenantId: string): Promise<TenantConfig> {
    // Check cache
    if (this.cache.has(tenantId)) {
      return this.cache.get(tenantId)!;
    }

    // Load from database
    const config = await this.db.query(
      'SELECT settings FROM tenant_settings WHERE tenant_id = ?',
      [tenantId]
    );

    // Cache
    this.cache.set(tenantId, config);

    return config;
  }

  invalidateCache(tenantId: string): void {
    this.cache.delete(tenantId);
  }
}
```

---

## Tenant Onboarding

### Tenant Creation Flow

```typescript
class TenantOnboardingService {
  async createTenant(request: CreateTenantRequest): Promise<Tenant> {
    // 1. Create tenant record
    const tenant = await this.tenantRepository.create({
      id: generateId(),
      name: request.name,
      email: request.email,
      status: 'active',
      createdAt: new Date()
    });

    // 2. Create tenant schema (if using separate schemas)
    if (this.useSeparateSchemas) {
      await this.createTenantSchema(tenant.id);
    }

    // 3. Create default settings
    await this.settingsService.createDefaults(tenant.id);

    // 4. Create admin user
    const adminUser = await this.userService.createUser(tenant.id, {
      email: request.email,
      name: request.name,
      role: 'admin'
    });

    // 5. Send welcome email
    await this.emailService.sendWelcome(tenant.id, adminUser.email);

    // 6. Initialize features
    await this.featureService.initializeFeatures(tenant.id);

    return tenant;
  }

  private async createTenantSchema(tenantId: string): Promise<void> {
    const schemaName = `tenant_${tenantId.replace(/-/g, '_')}`;
    
    await this.db.query(`CREATE SCHEMA ${schemaName}`);
    
    // Create tables in tenant schema
    await this.db.query(`
      CREATE TABLE ${schemaName}.users (
        id UUID PRIMARY KEY,
        email VARCHAR(255) NOT NULL,
        name VARCHAR(255) NOT NULL,
        created_at TIMESTAMP NOT NULL
      )
    `);
    
    // Create other tables...
  }
}
```

---

## Tenant Isolation Verification

### Testing Isolation

```typescript
describe('Tenant Isolation', () => {
  it('should not allow cross-tenant data access', async () => {
    // Create two tenants
    const tenant1 = await createTenant('Tenant 1');
    const tenant2 = await createTenant('Tenant 2');

    // Create user in tenant 1
    const user1 = await createUser(tenant1.id, { name: 'User 1' });

    // Try to access from tenant 2
    const result = await getUser(tenant2.id, user1.id);

    expect(result).toBeNull();
  });

  it('should enforce row-level security', async () => {
    const tenant1 = await createTenant('Tenant 1');
    const tenant2 = await createTenant('Tenant 2');

    const user1 = await createUser(tenant1.id, { name: 'User 1' });
    const user2 = await createUser(tenant2.id, { name: 'User 2' });

    // Query as tenant 1
    const users = await listUsers(tenant1.id);

    expect(users).toHaveLength(1);
    expect(users[0].id).toBe(user1.id);
  });

  it('should prevent SQL injection across tenants', async () => {
    const tenant1 = await createTenant('Tenant 1');
    const tenant2 = await createTenant('Tenant 2');

    const user1 = await createUser(tenant1.id, { name: 'User 1' });

    // Attempt SQL injection
    const maliciousQuery = `' OR tenant_id = '${tenant2.id}`;
    const result = await getUser(tenant1.id, maliciousQuery);

    expect(result).toBeNull();
  });
});
```

---

## Multi-Tenant Observability

### Tenant-Scoped Metrics

```typescript
class TenantMetricsService {
  recordRequest(tenantId: string, method: string, path: string, statusCode: number): void {
    const counter = new Counter({
      name: 'http_requests_total',
      help: 'Total HTTP requests',
      labelNames: ['tenant_id', 'method', 'path', 'status']
    });

    counter.inc({
      tenant_id: tenantId,
      method,
      path,
      status: statusCode
    });
  }

  recordLatency(tenantId: string, endpoint: string, latencyMs: number): void {
    const histogram = new Histogram({
      name: 'http_request_duration_ms',
      help: 'HTTP request latency',
      labelNames: ['tenant_id', 'endpoint'],
      buckets: [10, 50, 100, 500, 1000, 5000]
    });

    histogram.observe(
      { tenant_id: tenantId, endpoint },
      latencyMs
    );
  }

  recordError(tenantId: string, errorType: string): void {
    const counter = new Counter({
      name: 'errors_total',
      help: 'Total errors',
      labelNames: ['tenant_id', 'error_type']
    });

    counter.inc({
      tenant_id: tenantId,
      error_type: errorType
    });
  }
}
```

### Tenant-Scoped Logging

```typescript
class TenantLogger {
  log(tenantId: string, level: string, message: string, context?: any): void {
    const logEntry = {
      timestamp: new Date().toISOString(),
      level,
      tenant_id: tenantId,
      message,
      context,
      correlation_id: this.getCorrelationId()
    };

    console.log(JSON.stringify(logEntry));
  }

  error(tenantId: string, message: string, error: Error): void {
    this.log(tenantId, 'ERROR', message, {
      error: error.message,
      stack: error.stack
    });
  }

  info(tenantId: string, message: string, context?: any): void {
    this.log(tenantId, 'INFO', message, context);
  }
}
```

---

## Tenant Billing and Quotas

### Usage Tracking

```typescript
class UsageTracker {
  async recordUsage(tenantId: string, metric: string, value: number): Promise<void> {
    await this.db.query(
      `INSERT INTO usage_logs (tenant_id, metric, value, recorded_at)
       VALUES (?, ?, ?, ?)`,
      [tenantId, metric, value, new Date()]
    );
  }

  async getUsage(tenantId: string, metric: string, period: 'day' | 'month'): Promise<number> {
    const result = await this.db.queryOne(
      `SELECT SUM(value) as total FROM usage_logs
       WHERE tenant_id = ? AND metric = ? AND recorded_at > ?`,
      [tenantId, metric, this.getPeriodStart(period)]
    );

    return result?.total || 0;
  }

  async checkQuota(tenantId: string, metric: string): Promise<boolean> {
    const usage = await this.getUsage(tenantId, metric, 'month');
    const quota = await this.getQuota(tenantId, metric);

    return usage < quota;
  }

  private async getQuota(tenantId: string, metric: string): Promise<number> {
    const settings = await this.settingsService.getSettings(tenantId);
    return settings.limits[metric] || 0;
  }
}
```

### Quota Enforcement

```typescript
@Injectable()
export class QuotaGuard {
  constructor(private usageTracker: UsageTracker) {}

  async canActivate(context: ExecutionContext): Promise<boolean> {
    const request = context.switchToHttp().getRequest();
    const tenantId = request.tenantId;

    // Check API call quota
    const hasQuota = await this.usageTracker.checkQuota(tenantId, 'api_calls');

    if (!hasQuota) {
      throw new QuotaExceededException('API call quota exceeded');
    }

    // Record usage
    await this.usageTracker.recordUsage(tenantId, 'api_calls', 1);

    return true;
  }
}
```

---

## Language-Specific Implementation

### TypeScript/NestJS
```typescript
@Injectable()
export class TenantService {
  constructor(private db: Database) {}

  async getTenant(tenantId: string): Promise<Tenant> {
    return this.db.queryOne(
      'SELECT * FROM tenants WHERE id = ?',
      [tenantId]
    );
  }

  async createTenant(request: CreateTenantRequest): Promise<Tenant> {
    const tenant = {
      id: generateId(),
      name: request.name,
      createdAt: new Date()
    };

    await this.db.query(
      'INSERT INTO tenants (id, name, created_at) VALUES (?, ?, ?)',
      [tenant.id, tenant.name, tenant.createdAt]
    );

    return tenant;
  }
}

@Controller('/users')
@UseGuards(TenantGuard)
export class UserController {
  constructor(private userService: UserService) {}

  @Get()
  async getUsers(@Req() req: Request): Promise<User[]> {
    return this.userService.getUsers(req.tenantId);
  }
}
```

### Python/FastAPI
```python
class TenantService:
    def __init__(self, db: Database):
        self.db = db

    async def get_tenant(self, tenant_id: str) -> Tenant:
        return await self.db.query_one(
            'SELECT * FROM tenants WHERE id = ?',
            [tenant_id]
        )

    async def create_tenant(self, request: CreateTenantRequest) -> Tenant:
        tenant = {
            'id': generate_id(),
            'name': request.name,
            'created_at': datetime.utcnow()
        }

        await self.db.query(
            'INSERT INTO tenants (id, name, created_at) VALUES (?, ?, ?)',
            [tenant['id'], tenant['name'], tenant['created_at']]
        )

        return tenant

async def get_current_tenant(request: Request) -> str:
    tenant_id = request.headers.get('x-tenant-id')
    if not tenant_id:
        raise HTTPException(status_code=400, detail='Missing tenant ID')
    return tenant_id

@app.get('/users')
async def get_users(tenant_id: str = Depends(get_current_tenant)):
    return await user_service.get_users(tenant_id)
```

### Rust/Axum
```rust
pub struct TenantService {
    db: Arc<Database>,
}

impl TenantService {
    pub async fn get_tenant(&self, tenant_id: &str) -> Result<Tenant> {
        self.db.query_one(
            "SELECT * FROM tenants WHERE id = ?",
            [tenant_id],
        ).await
    }

    pub async fn create_tenant(&self, request: CreateTenantRequest) -> Result<Tenant> {
        let tenant = Tenant {
            id: generate_id(),
            name: request.name,
            created_at: Utc::now(),
        };

        self.db.query(
            "INSERT INTO tenants (id, name, created_at) VALUES (?, ?, ?)",
            [&tenant.id, &tenant.name, &tenant.created_at.to_string()],
        ).await?;

        Ok(tenant)
    }
}

async fn get_users(
    Extension(tenant_id): Extension<String>,
    State(service): State<Arc<UserService>>,
) -> Result<Json<Vec<User>>> {
    let users = service.get_users(&tenant_id).await?;
    Ok(Json(users))
}
```

---

## Related Documents

- [Architecture Standards](../../.ai/control-sack/architecture-standards.md) - Architectural guidance
- [Database Standards](../databases/unified-standards.md) - Database patterns
- [Security Compliance](../../.ai/control-sack/security-compliance.md) - Security requirements
- [Observability Standards](../../.ai/control-sack/observability.md) - Monitoring guidance
- [White-Labeling Standards](../../.ai/control-sack/white-labeling-standards.md) - Branding guidance
