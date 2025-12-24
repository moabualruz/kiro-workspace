# Unified Database and Migration Standards

**Purpose**: Comprehensive guidance for database design, migrations, and data management across all supported technologies in the workspace.

**Applies To**: All projects using relational databases, NoSQL databases, or data persistence layers.

---

## Core Principles

### 1. Schema as Code
- All database schemas defined in version control
- Migrations tracked and reversible
- Schema changes reviewed before deployment
- Documentation generated from schema

### 2. Multi-Tenant Data Isolation
- Tenant ID in all tables (except system tables)
- Row-level security enforced at database level
- Separate schemas per tenant (optional, for extreme isolation)
- Audit trails for all tenant data access

### 3. Data Integrity
- Foreign key constraints enforced
- Unique constraints on business keys
- Check constraints for domain rules
- Triggers for complex validations

### 4. Performance First
- Indexes on all foreign keys
- Indexes on frequently queried columns
- Query optimization before scaling
- Connection pooling configured

---

## Naming Conventions

### Tables
- **Pattern**: `snake_case`, plural names
- **Examples**: `users`, `user_profiles`, `order_items`
- **Tenant Column**: Always include `tenant_id` (except system tables)

### Columns
- **Pattern**: `snake_case`
- **Timestamps**: `created_at`, `updated_at`, `deleted_at`
- **Booleans**: Prefix with `is_`, `has_`, `can_`, `should_`
- **Foreign Keys**: `{table_singular}_id` (e.g., `user_id`, `order_id`)
- **Tenant Column**: Always `tenant_id`

### Indexes
- **Pattern**: `idx_{table}_{columns}`
- **Examples**: `idx_users_email`, `idx_orders_user_id_created_at`
- **Unique Indexes**: `uq_{table}_{columns}`

### Constraints
- **Primary Keys**: `pk_{table}`
- **Foreign Keys**: `fk_{table}_{referenced_table}`
- **Unique Constraints**: `uq_{table}_{columns}`
- **Check Constraints**: `ck_{table}_{constraint_name}`

---

## Multi-Tenant Schema Design

### Option 1: Shared Schema with Tenant ID (Recommended)
```sql
CREATE TABLE users (
  id UUID PRIMARY KEY,
  tenant_id UUID NOT NULL,
  email VARCHAR(255) NOT NULL,
  name VARCHAR(255) NOT NULL,
  is_active BOOLEAN DEFAULT true,
  created_at TIMESTAMP NOT NULL,
  updated_at TIMESTAMP NOT NULL,
  FOREIGN KEY (tenant_id) REFERENCES tenants(id),
  UNIQUE (tenant_id, email)
);

CREATE INDEX idx_users_tenant_id ON users(tenant_id);
CREATE INDEX idx_users_email ON users(tenant_id, email);
```

**Pros**: Simple, efficient, single schema
**Cons**: Requires discipline to filter by tenant_id

### Option 2: Separate Schema per Tenant
```sql
-- For tenant-123
CREATE SCHEMA tenant_123;

CREATE TABLE tenant_123.users (
  id UUID PRIMARY KEY,
  email VARCHAR(255) NOT NULL,
  name VARCHAR(255) NOT NULL,
  is_active BOOLEAN DEFAULT true,
  created_at TIMESTAMP NOT NULL,
  updated_at TIMESTAMP NOT NULL,
  UNIQUE (email)
);
```

**Pros**: Complete isolation, easier compliance
**Cons**: Schema management complexity, migration overhead

### Option 3: Hybrid Approach
```sql
-- System tables (shared)
CREATE TABLE tenants (
  id UUID PRIMARY KEY,
  name VARCHAR(255) NOT NULL,
  is_active BOOLEAN DEFAULT true
);

-- Tenant-specific tables (with tenant_id)
CREATE TABLE users (
  id UUID PRIMARY KEY,
  tenant_id UUID NOT NULL,
  email VARCHAR(255) NOT NULL,
  FOREIGN KEY (tenant_id) REFERENCES tenants(id)
);
```

**Pros**: Flexibility, balanced approach
**Cons**: Moderate complexity

---

## Migration Strategies

### Version Control Format
```
migrations/
├── 001_initial_schema.sql
├── 002_add_users_table.sql
├── 003_add_tenant_id_to_users.sql
├── 004_create_orders_table.sql
└── 005_add_indexes.sql
```

### Migration File Structure
```sql
-- migrations/001_initial_schema.sql

-- Up migration
-- +migrate Up
CREATE TABLE users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id UUID NOT NULL,
  email VARCHAR(255) NOT NULL,
  name VARCHAR(255) NOT NULL,
  is_active BOOLEAN DEFAULT true,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (tenant_id) REFERENCES tenants(id),
  UNIQUE (tenant_id, email)
);

CREATE INDEX idx_users_tenant_id ON users(tenant_id);

-- Down migration
-- +migrate Down
DROP INDEX IF EXISTS idx_users_tenant_id;
DROP TABLE IF EXISTS users;
```

### Migration Tools by Language

**TypeScript/Node.js**:
- Knex.js
- TypeORM
- Prisma
- Sequelize

**Python**:
- Alembic (SQLAlchemy)
- Django Migrations
- Tortoise ORM

**Rust**:
- sqlx
- Diesel
- SeaORM

**Kotlin/Java**:
- Flyway
- Liquibase
- Hibernate

**Go**:
- golang-migrate
- Goose
- sql-migrate

---

## Data Types and Validation

### Standard Data Types
```sql
-- Identifiers
id UUID PRIMARY KEY DEFAULT gen_random_uuid()
tenant_id UUID NOT NULL

-- Strings
email VARCHAR(255) NOT NULL
name VARCHAR(255) NOT NULL
description TEXT

-- Numbers
age INTEGER CHECK (age >= 0 AND age <= 150)
price DECIMAL(10, 2) CHECK (price >= 0)
quantity INTEGER CHECK (quantity >= 0)

-- Booleans
is_active BOOLEAN DEFAULT true
is_verified BOOLEAN DEFAULT false

-- Timestamps
created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
deleted_at TIMESTAMP

-- JSON
metadata JSONB DEFAULT '{}'
settings JSONB
```

### Validation Rules
```sql
-- Email validation
ALTER TABLE users ADD CONSTRAINT ck_users_email_format
  CHECK (email ~ '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}$');

-- Phone validation
ALTER TABLE users ADD CONSTRAINT ck_users_phone_format
  CHECK (phone ~ '^\+?[1-9]\d{1,14}$');

-- URL validation
ALTER TABLE resources ADD CONSTRAINT ck_resources_url_format
  CHECK (url ~ '^https?://');

-- Enum-like validation
ALTER TABLE orders ADD CONSTRAINT ck_orders_status
  CHECK (status IN ('pending', 'processing', 'completed', 'cancelled'));
```

---

## Indexing Strategy

### Index Types

**Single Column Index**:
```sql
CREATE INDEX idx_users_email ON users(email);
```

**Composite Index**:
```sql
CREATE INDEX idx_orders_user_created ON orders(user_id, created_at DESC);
```

**Unique Index**:
```sql
CREATE UNIQUE INDEX uq_users_email ON users(tenant_id, email);
```

**Partial Index**:
```sql
CREATE INDEX idx_active_users ON users(email) WHERE is_active = true;
```

**Full-Text Index**:
```sql
CREATE INDEX idx_users_name_search ON users USING GIN(to_tsvector('english', name));
```

### Indexing Guidelines

**Always Index**:
- Foreign keys
- Columns in WHERE clauses
- Columns in JOIN conditions
- Columns in ORDER BY clauses
- Tenant ID (for multi-tenant queries)

**Consider Indexing**:
- Columns in GROUP BY clauses
- Columns with low cardinality (if frequently filtered)
- Columns in LIKE patterns (if common)

**Don't Index**:
- Columns with very high cardinality (e.g., UUIDs)
- Columns rarely used in queries
- Columns with many NULL values
- Columns in small tables

---

## Query Optimization

### N+1 Query Prevention
```typescript
// ❌ Bad: N+1 queries
const users = await db.query('SELECT * FROM users WHERE tenant_id = ?', [tenantId]);
for (const user of users) {
  user.orders = await db.query('SELECT * FROM orders WHERE user_id = ?', [user.id]);
}

// ✅ Good: Single query with JOIN
const users = await db.query(`
  SELECT u.*, json_agg(o.*) as orders
  FROM users u
  LEFT JOIN orders o ON u.id = o.user_id
  WHERE u.tenant_id = ?
  GROUP BY u.id
`, [tenantId]);
```

### Query Pagination
```sql
-- Offset-based (simple, inefficient for large offsets)
SELECT * FROM users WHERE tenant_id = ? ORDER BY created_at DESC LIMIT 20 OFFSET 40;

-- Cursor-based (efficient, recommended)
SELECT * FROM users 
WHERE tenant_id = ? AND created_at < ?
ORDER BY created_at DESC 
LIMIT 21;
```

### Aggregation Optimization
```sql
-- ❌ Inefficient: Full table scan
SELECT COUNT(*) FROM orders WHERE tenant_id = ? AND status = 'completed';

-- ✅ Efficient: Indexed query
CREATE INDEX idx_orders_tenant_status ON orders(tenant_id, status);
SELECT COUNT(*) FROM orders WHERE tenant_id = ? AND status = 'completed';
```

---

## Backup and Recovery

### Backup Strategy
```bash
# Full backup
pg_dump -U postgres -d mydb > backup_full_$(date +%Y%m%d).sql

# Incremental backup (WAL archiving)
archive_command = 'cp %p /backup/wal_archive/%f'

# Backup verification
pg_restore -l backup_full_20241124.sql | head -20
```

### Point-in-Time Recovery
```sql
-- Restore to specific timestamp
SELECT pg_wal_replay_pause();
-- Restore from backup
-- Replay WAL files up to target time
SELECT pg_wal_replay_resume();
```

### Disaster Recovery Plan
1. **RTO (Recovery Time Objective)**: 1 hour
2. **RPO (Recovery Point Objective)**: 15 minutes
3. **Backup Frequency**: Every 6 hours
4. **WAL Archiving**: Continuous
5. **Test Recovery**: Monthly

---

## Performance Monitoring

### Key Metrics
```sql
-- Slow queries
SELECT query, calls, mean_time, max_time
FROM pg_stat_statements
WHERE mean_time > 1000
ORDER BY mean_time DESC;

-- Index usage
SELECT schemaname, tablename, indexname, idx_scan
FROM pg_stat_user_indexes
WHERE idx_scan = 0
ORDER BY idx_size DESC;

-- Table bloat
SELECT schemaname, tablename, 
  pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) as size
FROM pg_tables
WHERE schemaname NOT IN ('pg_catalog', 'information_schema')
ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC;
```

### Query Analysis
```sql
-- Explain plan
EXPLAIN (ANALYZE, BUFFERS) 
SELECT * FROM users WHERE email = 'user@example.com';

-- Query statistics
SELECT query, calls, total_time, mean_time
FROM pg_stat_statements
ORDER BY total_time DESC
LIMIT 10;
```

---

## Language-Specific Implementation Patterns

### TypeScript/Node.js (Prisma)
```typescript
// schema.prisma
model User {
  id        String   @id @default(cuid())
  tenantId  String
  tenant    Tenant   @relation(fields: [tenantId], references: [id])
  email     String
  name      String
  isActive  Boolean  @default(true)
  createdAt DateTime @default(now())
  updatedAt DateTime @updatedAt
  orders    Order[]

  @@unique([tenantId, email])
  @@index([tenantId])
}

// Migration
// npx prisma migrate dev --name add_users_table
```

### Python (SQLAlchemy + Alembic)
```python
# models.py
from sqlalchemy import Column, String, Boolean, DateTime, ForeignKey
from sqlalchemy.dialects.postgresql import UUID
from datetime import datetime

class User(Base):
    __tablename__ = 'users'
    
    id = Column(UUID(as_uuid=True), primary_key=True, default=uuid4)
    tenant_id = Column(UUID(as_uuid=True), ForeignKey('tenants.id'), nullable=False)
    email = Column(String(255), nullable=False)
    name = Column(String(255), nullable=False)
    is_active = Column(Boolean, default=True)
    created_at = Column(DateTime, default=datetime.utcnow)
    updated_at = Column(DateTime, default=datetime.utcnow, onupdate=datetime.utcnow)
    
    __table_args__ = (
        UniqueConstraint('tenant_id', 'email', name='uq_users_tenant_email'),
        Index('idx_users_tenant_id', 'tenant_id'),
    )

# Migration
# alembic revision --autogenerate -m "Add users table"
# alembic upgrade head
```

### Rust (SQLx)
```rust
// migrations/001_create_users.sql
CREATE TABLE users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id UUID NOT NULL REFERENCES tenants(id),
  email VARCHAR(255) NOT NULL,
  name VARCHAR(255) NOT NULL,
  is_active BOOLEAN DEFAULT true,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE (tenant_id, email)
);

CREATE INDEX idx_users_tenant_id ON users(tenant_id);

// Code
#[derive(sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub email: String,
    pub name: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Run migrations
// sqlx migrate run
```

### Kotlin (Spring Data JPA)
```kotlin
@Entity
@Table(name = "users", uniqueConstraints = [
    UniqueConstraint(columnNames = ["tenant_id", "email"])
])
data class User(
    @Id
    @GeneratedValue(strategy = GenerationType.UUID)
    val id: UUID = UUID.randomUUID(),
    
    @Column(nullable = false)
    val tenantId: UUID,
    
    @Column(nullable = false, length = 255)
    val email: String,
    
    @Column(nullable = false, length = 255)
    val name: String,
    
    @Column(nullable = false)
    val isActive: Boolean = true,
    
    @CreationTimestamp
    val createdAt: LocalDateTime = LocalDateTime.now(),
    
    @UpdateTimestamp
    val updatedAt: LocalDateTime = LocalDateTime.now()
)

// Migration (Flyway)
// V001__Create_users_table.sql
```

---

## Related Documents

- [API Design Standards](./unified-standards.md) - REST API patterns
- [Architecture Standards](../../.ai/control-sack/architecture-standards.md) - Architectural guidance
- [Security Compliance](../../.ai/control-sack/security-compliance.md) - Security requirements
- [Observability Standards](../../.ai/control-sack/observability.md) - Monitoring guidance
