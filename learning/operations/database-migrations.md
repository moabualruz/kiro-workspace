# Database Migrations Guide

## Overview

This guide covers database migration strategies, tools, and best practices for managing schema evolution across different technologies and databases.

## Table of Contents

- [Migration Tools by Technology](#migration-tools-by-technology)
- [Migration Strategies](#migration-strategies)
- [Zero-Downtime Migrations](#zero-downtime-migrations)
- [Rollback Procedures](#rollback-procedures)
- [Testing Migrations](#testing-migrations)
- [Data Migrations](#data-migrations)
- [Schema Evolution](#schema-evolution)
- [Best Practices](#best-practices)

## Migration Tools by Technology

### Java/Kotlin - Flyway

**Setup (Gradle):**

```kotlin
// build.gradle.kts
plugins {
    id("org.flywaydb.flyway") version "10.0.0"
}

dependencies {
    implementation("org.flywaydb:flyway-core:10.0.0")
    implementation("org.flywaydb:flyway-database-postgresql:10.0.0")
}

flyway {
    url = "jdbc:postgresql://localhost:5432/mydb"
    user = "postgres"
    password = "password"
    locations = arrayOf("classpath:db/migration")
}
```

**Migration File Structure:**

```
src/main/resources/db/migration/
├── V1__create_users_table.sql
├── V2__add_email_to_users.sql
├── V3__create_orders_table.sql
└── R__refresh_user_stats_view.sql  # Repeatable migration
```

**Example Migration:**

```sql
-- V1__create_users_table.sql
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_users_email ON users(email);
```

**Running Migrations:**

```bash
# Command line
./gradlew flywayMigrate

# Programmatically
Flyway.configure()
    .dataSource(url, user, password)
    .load()
    .migrate()
```

### Java/Kotlin - Liquibase

**Setup (Gradle):**

```kotlin
// build.gradle.kts
plugins {
    id("org.liquibase.gradle") version "2.2.0"
}

dependencies {
    implementation("org.liquibase:liquibase-core:4.24.0")
    liquibaseRuntime("org.postgresql:postgresql:42.6.0")
}

liquibase {
    activities.register("main") {
        arguments = mapOf(
            "changeLogFile" to "src/main/resources/db/changelog/db.changelog-master.xml",
            "url" to "jdbc:postgresql://localhost:5432/mydb",
            "username" to "postgres",
            "password" to "password"
        )
    }
}
```

**Changelog Structure:**

```xml
<!-- db.changelog-master.xml -->
<?xml version="1.0" encoding="UTF-8"?>
<databaseChangeLog
    xmlns="http://www.liquibase.org/xml/ns/dbchangelog"
    xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
    xsi:schemaLocation="http://www.liquibase.org/xml/ns/dbchangelog
    http://www.liquibase.org/xml/ns/dbchangelog/dbchangelog-4.24.xsd">

    <include file="db/changelog/changes/001-create-users-table.xml"/>
    <include file="db/changelog/changes/002-add-email-index.xml"/>
</databaseChangeLog>
```

**Example Changeset:**

```xml
<!-- 001-create-users-table.xml -->
<?xml version="1.0" encoding="UTF-8"?>
<databaseChangeLog
    xmlns="http://www.liquibase.org/xml/ns/dbchangelog"
    xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
    xsi:schemaLocation="http://www.liquibase.org/xml/ns/dbchangelog
    http://www.liquibase.org/xml/ns/dbchangelog/dbchangelog-4.24.xsd">

    <changeSet id="1" author="developer">
        <createTable tableName="users">
            <column name="id" type="BIGINT" autoIncrement="true">
                <constraints primaryKey="true" nullable="false"/>
            </column>
            <column name="username" type="VARCHAR(255)">
                <constraints nullable="false" unique="true"/>
            </column>
            <column name="email" type="VARCHAR(255)">
                <constraints nullable="false"/>
            </column>
            <column name="created_at" type="TIMESTAMP" defaultValueComputed="CURRENT_TIMESTAMP">
                <constraints nullable="false"/>
            </column>
        </createTable>
        
        <rollback>
            <dropTable tableName="users"/>
        </rollback>
    </changeSet>
</databaseChangeLog>
```

**Running Migrations:**

```bash
# Command line
./gradlew update

# Programmatically
Database database = DatabaseFactory.getInstance()
    .findCorrectDatabaseImplementation(new JdbcConnection(connection));
Liquibase liquibase = new Liquibase("db/changelog/db.changelog-master.xml", 
    new ClassLoaderResourceAccessor(), database);
liquibase.update(new Contexts());
```

### Python - Alembic

**Setup:**

```bash
pip install alembic psycopg2-binary
alembic init alembic
```

**Configuration (alembic.ini):**

```ini
[alembic]
script_location = alembic
sqlalchemy.url = postgresql://postgres:password@localhost/mydb
```

**Creating Migrations:**

```bash
# Auto-generate migration from models
alembic revision --autogenerate -m "create users table"

# Create empty migration
alembic revision -m "add custom index"
```

**Example Migration:**

```python
# alembic/versions/001_create_users_table.py
"""create users table

Revision ID: 001
Revises: 
Create Date: 2024-01-01 10:00:00.000000
"""
from alembic import op
import sqlalchemy as sa

# revision identifiers
revision = '001'
down_revision = None
branch_labels = None
depends_on = None

def upgrade() -> None:
    op.create_table(
        'users',
        sa.Column('id', sa.BigInteger(), nullable=False),
        sa.Column('username', sa.String(255), nullable=False),
        sa.Column('email', sa.String(255), nullable=False),
        sa.Column('created_at', sa.DateTime(), server_default=sa.text('now()'), nullable=False),
        sa.Column('updated_at', sa.DateTime(), server_default=sa.text('now()'), nullable=False),
        sa.PrimaryKeyConstraint('id'),
        sa.UniqueConstraint('username')
    )
    op.create_index('idx_users_email', 'users', ['email'])

def downgrade() -> None:
    op.drop_index('idx_users_email', table_name='users')
    op.drop_table('users')
```

**Running Migrations:**

```bash
# Upgrade to latest
alembic upgrade head

# Upgrade to specific revision
alembic upgrade 001

# Downgrade one revision
alembic downgrade -1

# Show current revision
alembic current

# Show migration history
alembic history
```

### TypeScript - TypeORM

**Setup:**

```typescript
// ormconfig.ts
import { DataSource } from 'typeorm';

export const AppDataSource = new DataSource({
  type: 'postgres',
  host: 'localhost',
  port: 5432,
  username: 'postgres',
  password: 'password',
  database: 'mydb',
  entities: ['src/entities/**/*.ts'],
  migrations: ['src/migrations/**/*.ts'],
  synchronize: false, // Never use in production
});
```

**Creating Migrations:**

```bash
# Generate migration from entities
npm run typeorm migration:generate -- -n CreateUsersTable

# Create empty migration
npm run typeorm migration:create -- -n AddEmailIndex
```

**Example Migration:**

```typescript
// src/migrations/1704110400000-CreateUsersTable.ts
import { MigrationInterface, QueryRunner, Table, TableIndex } from 'typeorm';

export class CreateUsersTable1704110400000 implements MigrationInterface {
  public async up(queryRunner: QueryRunner): Promise<void> {
    await queryRunner.createTable(
      new Table({
        name: 'users',
        columns: [
          {
            name: 'id',
            type: 'bigint',
            isPrimary: true,
            isGenerated: true,
            generationStrategy: 'increment',
          },
          {
            name: 'username',
            type: 'varchar',
            length: '255',
            isUnique: true,
            isNullable: false,
          },
          {
            name: 'email',
            type: 'varchar',
            length: '255',
            isNullable: false,
          },
          {
            name: 'created_at',
            type: 'timestamp',
            default: 'CURRENT_TIMESTAMP',
            isNullable: false,
          },
          {
            name: 'updated_at',
            type: 'timestamp',
            default: 'CURRENT_TIMESTAMP',
            isNullable: false,
          },
        ],
      }),
      true,
    );

    await queryRunner.createIndex(
      'users',
      new TableIndex({
        name: 'idx_users_email',
        columnNames: ['email'],
      }),
    );
  }

  public async down(queryRunner: QueryRunner): Promise<void> {
    await queryRunner.dropIndex('users', 'idx_users_email');
    await queryRunner.dropTable('users');
  }
}
```

**Running Migrations:**

```bash
# Run all pending migrations
npm run typeorm migration:run

# Revert last migration
npm run typeorm migration:revert

# Show migrations
npm run typeorm migration:show
```

### Rust - Diesel

**Setup:**

```bash
cargo install diesel_cli --no-default-features --features postgres
diesel setup
```

**Configuration (diesel.toml):**

```toml
[print_schema]
file = "src/schema.rs"

[migrations_directory]
dir = "migrations"
```

**Creating Migrations:**

```bash
# Create new migration
diesel migration generate create_users_table
```

**Example Migration:**

```sql
-- migrations/2024-01-01-100000_create_users_table/up.sql
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_users_email ON users(email);

-- migrations/2024-01-01-100000_create_users_table/down.sql
DROP INDEX idx_users_email;
DROP TABLE users;
```

**Running Migrations:**

```bash
# Run all pending migrations
diesel migration run

# Revert last migration
diesel migration revert

# Redo last migration
diesel migration redo

# List migrations
diesel migration list
```

**Programmatic Migrations:**

```rust
use diesel::prelude::*;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

pub fn run_migrations(connection: &mut PgConnection) -> Result<(), Box<dyn std::error::Error>> {
    connection.run_pending_migrations(MIGRATIONS)?;
    Ok(())
}
```

### Go - GORM AutoMigrate

**Basic Usage:**

```go
package main

import (
    "gorm.io/driver/postgres"
    "gorm.io/gorm"
)

type User struct {
    ID        uint      `gorm:"primaryKey"`
    Username  string    `gorm:"uniqueIndex;not null"`
    Email     string    `gorm:"index;not null"`
    CreatedAt time.Time
    UpdatedAt time.Time
}

func main() {
    dsn := "host=localhost user=postgres password=password dbname=mydb port=5432"
    db, err := gorm.Open(postgres.Open(dsn), &gorm.Config{})
    if err != nil {
        panic("failed to connect database")
    }

    // Auto migrate schema
    db.AutoMigrate(&User{})
}
```

**Using golang-migrate for Better Control:**

```bash
# Install
go install -tags 'postgres' github.com/golang-migrate/migrate/v4/cmd/migrate@latest

# Create migration
migrate create -ext sql -dir migrations -seq create_users_table
```

**Example Migration:**

```sql
-- migrations/000001_create_users_table.up.sql
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_users_email ON users(email);

-- migrations/000001_create_users_table.down.sql
DROP INDEX idx_users_email;
DROP TABLE users;
```

**Running Migrations:**

```bash
# Run migrations
migrate -path migrations -database "postgresql://postgres:password@localhost:5432/mydb?sslmode=disable" up

# Rollback
migrate -path migrations -database "postgresql://postgres:password@localhost:5432/mydb?sslmode=disable" down 1
```

### PHP - Doctrine Migrations

**Setup:**

```bash
composer require doctrine/migrations
```

**Configuration (migrations.php):**

```php
<?php

use Doctrine\Migrations\Configuration\Migration\PhpFile;
use Doctrine\Migrations\Configuration\EntityManager\ExistingEntityManager;

$config = new PhpFile('migrations.php');
return $config->getConfiguration();
```

**Creating Migrations:**

```bash
# Generate migration
php vendor/bin/doctrine-migrations generate

# Diff from entities
php vendor/bin/doctrine-migrations diff
```

**Example Migration:**

```php
<?php

declare(strict_types=1);

namespace DoctrineMigrations;

use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

final class Version20240101100000 extends AbstractMigration
{
    public function getDescription(): string
    {
        return 'Create users table';
    }

    public function up(Schema $schema): void
    {
        $this->addSql('CREATE TABLE users (
            id BIGSERIAL PRIMARY KEY,
            username VARCHAR(255) NOT NULL UNIQUE,
            email VARCHAR(255) NOT NULL,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        )');
        
        $this->addSql('CREATE INDEX idx_users_email ON users(email)');
    }

    public function down(Schema $schema): void
    {
        $this->addSql('DROP INDEX idx_users_email');
        $this->addSql('DROP TABLE users');
    }
}
```

**Running Migrations:**

```bash
# Run all pending migrations
php vendor/bin/doctrine-migrations migrate

# Rollback to specific version
php vendor/bin/doctrine-migrations migrate prev

# Show status
php vendor/bin/doctrine-migrations status
```

### Dart/Flutter - Drift Migrations

**Setup:**

```yaml
# pubspec.yaml
dependencies:
  drift: ^2.14.0
  sqlite3_flutter_libs: ^0.5.0
  path_provider: ^2.1.0
  path: ^1.8.0

dev_dependencies:
  drift_dev: ^2.14.0
  build_runner: ^2.4.0
```

**Database Definition:**

```dart
// database.dart
import 'package:drift/drift.dart';
import 'package:drift/native.dart';
import 'package:path_provider/path_provider.dart';
import 'package:path/path.dart' as p;
import 'dart:io';

part 'database.g.dart';

class Users extends Table {
  IntColumn get id => integer().autoIncrement()();
  TextColumn get username => text().unique()();
  TextColumn get email => text()();
  DateTimeColumn get createdAt => dateTime().withDefault(currentDateAndTime)();
  DateTimeColumn get updatedAt => dateTime().withDefault(currentDateAndTime)();
}

@DriftDatabase(tables: [Users])
class AppDatabase extends _$AppDatabase {
  AppDatabase() : super(_openConnection());

  @override
  int get schemaVersion => 2;

  @override
  MigrationStrategy get migration {
    return MigrationStrategy(
      onCreate: (Migrator m) async {
        await m.createAll();
      },
      onUpgrade: (Migrator m, int from, int to) async {
        if (from < 2) {
          // Migration from version 1 to 2
          await m.addColumn(users, users.email);
        }
      },
    );
  }
}

LazyDatabase _openConnection() {
  return LazyDatabase(() async {
    final dbFolder = await getApplicationDocumentsDirectory();
    final file = File(p.join(dbFolder.path, 'app.db'));
    return NativeDatabase(file);
  });
}
```

**Running Migrations:**

```bash
# Generate code
flutter pub run build_runner build
```

## Migration Strategies

### Versioned Migrations

Sequential, numbered migrations that run in order:

```
V1__initial_schema.sql
V2__add_users_table.sql
V3__add_orders_table.sql
```

**Pros:**

- Clear history
- Easy to track
- Predictable order

**Cons:**

- Merge conflicts in version numbers
- Requires coordination in teams

### Timestamp-Based Migrations

Migrations named with timestamps:

```
20240101100000_create_users_table.sql
20240101110000_add_email_index.sql
```

**Pros:**

- No merge conflicts
- Works well with multiple developers
- Natural ordering

**Cons:**

- Harder to read version numbers
- Potential race conditions

### Repeatable Migrations

Migrations that run every time (views, procedures):

```
R__refresh_user_stats_view.sql
```

## Zero-Downtime Migrations

### Expand-Contract Pattern

**Phase 1: Expand** - Add new schema without removing old:

```sql
-- Add new column (nullable initially)
ALTER TABLE users ADD COLUMN full_name VARCHAR(255);

-- Deploy application code that writes to both old and new columns
```

**Phase 2: Migrate Data:**

```sql
-- Backfill data
UPDATE users SET full_name = CONCAT(first_name, ' ', last_name) WHERE full_name IS NULL;
```

**Phase 3: Contract** - Remove old schema:

```sql
-- Make new column non-nullable
ALTER TABLE users ALTER COLUMN full_name SET NOT NULL;

-- Remove old columns
ALTER TABLE users DROP COLUMN first_name;
ALTER TABLE users DROP COLUMN last_name;
```

### Adding Columns

**Safe approach:**

```sql
-- Step 1: Add column as nullable
ALTER TABLE users ADD COLUMN phone VARCHAR(20);

-- Step 2: Deploy code that populates the column

-- Step 3: Make it non-nullable (if needed)
ALTER TABLE users ALTER COLUMN phone SET NOT NULL;
```

### Renaming Columns

**Safe approach using views:**

```sql
-- Step 1: Add new column
ALTER TABLE users ADD COLUMN email_address VARCHAR(255);

-- Step 2: Create view with old name
CREATE OR REPLACE VIEW users_compat AS
SELECT id, username, email_address AS email, created_at
FROM users;

-- Step 3: Migrate data
UPDATE users SET email_address = email WHERE email_address IS NULL;

-- Step 4: Deploy new code using email_address

-- Step 5: Drop view and old column
DROP VIEW users_compat;
ALTER TABLE users DROP COLUMN email;
```

### Changing Column Types

**Safe approach:**

```sql
-- Step 1: Add new column with new type
ALTER TABLE users ADD COLUMN user_id_new BIGINT;

-- Step 2: Backfill data
UPDATE users SET user_id_new = user_id::BIGINT;

-- Step 3: Create indexes on new column
CREATE INDEX idx_users_user_id_new ON users(user_id_new);

-- Step 4: Deploy code using new column

-- Step 5: Drop old column and rename new
ALTER TABLE users DROP COLUMN user_id;
ALTER TABLE users RENAME COLUMN user_id_new TO user_id;
```

## Rollback Procedures

### Automatic Rollbacks

Most migration tools support automatic rollbacks:

```bash
# Flyway
flyway undo

# Alembic
alembic downgrade -1

# TypeORM
npm run typeorm migration:revert

# Diesel
diesel migration revert
```

### Manual Rollback Strategy

Always write down migrations with rollback in mind:

```sql
-- up.sql
CREATE TABLE orders (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id),
    total DECIMAL(10,2) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- down.sql
DROP TABLE orders;
```

### Testing Rollbacks

```bash
# Test migration up and down
alembic upgrade head
alembic downgrade base
alembic upgrade head

# Or use redo
diesel migration redo
```

## Testing Migrations

### Local Testing

```bash
# Create test database
createdb mydb_test

# Run migrations
alembic -c alembic_test.ini upgrade head

# Run tests
pytest

# Clean up
dropdb mydb_test
```

### CI/CD Integration

**GitHub Actions Example:**

```yaml
name: Test Migrations

on: [push, pull_request]

jobs:
  test-migrations:
    runs-on: ubuntu-latest
    
    services:
      postgres:
        image: postgres:15
        env:
          POSTGRES_PASSWORD: password
          POSTGRES_DB: test_db
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 5432:5432
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Run migrations
      env:
        DATABASE_URL: postgresql://postgres:password@localhost:5432/test_db
      run: |
        alembic upgrade head
    
    - name: Test rollback
      env:
        DATABASE_URL: postgresql://postgres:password@localhost:5432/test_db
      run: |
        alembic downgrade base
        alembic upgrade head
    
    - name: Run application tests
      run: pytest
```

### Migration Testing Checklist

- [ ] Migration runs successfully on empty database
- [ ] Migration runs successfully on database with existing data
- [ ] Rollback works correctly
- [ ] No data loss during migration
- [ ] Indexes are created
- [ ] Foreign keys are maintained
- [ ] Application works with new schema
- [ ] Performance is acceptable
- [ ] Migration is idempotent (can run multiple times safely)

## Data Migrations

### Separating Schema and Data Migrations

**Schema Migration:**

```sql
-- V1__add_status_column.sql
ALTER TABLE orders ADD COLUMN status VARCHAR(20);
```

**Data Migration:**

```sql
-- V2__populate_order_status.sql
UPDATE orders SET status = 'completed' WHERE completed_at IS NOT NULL;
UPDATE orders SET status = 'pending' WHERE completed_at IS NULL;
ALTER TABLE orders ALTER COLUMN status SET NOT NULL;
```

### Large Data Migrations

For large tables, use batching:

```sql
-- Batch update to avoid locking table
DO $$
DECLARE
    batch_size INTEGER := 1000;
    rows_updated INTEGER;
BEGIN
    LOOP
        UPDATE orders
        SET status = 'completed'
        WHERE id IN (
            SELECT id FROM orders
            WHERE status IS NULL AND completed_at IS NOT NULL
            LIMIT batch_size
        );
        
        GET DIAGNOSTICS rows_updated = ROW_COUNT;
        EXIT WHEN rows_updated = 0;
        
        COMMIT;
        PERFORM pg_sleep(0.1); -- Pause between batches
    END LOOP;
END $$;
```

### Background Data Migrations

For very large datasets, use background jobs:

```python
# Python example with Celery
from celery import shared_task

@shared_task
def migrate_user_data(batch_size=1000):
    while True:
        users = User.query.filter(User.migrated == False).limit(batch_size).all()
        if not users:
            break
        
        for user in users:
            user.full_name = f"{user.first_name} {user.last_name}"
            user.migrated = True
        
        db.session.commit()
        time.sleep(1)  # Rate limiting
```

## Schema Evolution

### Adding Tables

Safe and straightforward:

```sql
CREATE TABLE orders (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id),
    total DECIMAL(10,2) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_orders_user_id ON orders(user_id);
CREATE INDEX idx_orders_created_at ON orders(created_at);
```

### Dropping Tables

Use caution - ensure no code references the table:

```sql
-- Step 1: Remove foreign keys referencing this table
ALTER TABLE order_items DROP CONSTRAINT fk_order_items_orders;

-- Step 2: Drop the table
DROP TABLE orders;
```

### Adding Indexes

Add indexes concurrently to avoid locking (PostgreSQL):

```sql
-- Standard (locks table)
CREATE INDEX idx_users_email ON users(email);

-- Concurrent (no lock, but slower)
CREATE INDEX CONCURRENTLY idx_users_email ON users(email);
```

### Dropping Indexes

Safe operation:

```sql
DROP INDEX CONCURRENTLY IF EXISTS idx_users_email;
```

### Adding Foreign Keys

Add without validation first, then validate:

```sql
-- Step 1: Add constraint without validation (fast)
ALTER TABLE orders 
ADD CONSTRAINT fk_orders_users 
FOREIGN KEY (user_id) REFERENCES users(id) 
NOT VALID;

-- Step 2: Validate constraint (can be done later)
ALTER TABLE orders VALIDATE CONSTRAINT fk_orders_users;
```

### Handling Breaking Changes

**Option 1: Versioned APIs**

Maintain multiple API versions during transition:

```
/api/v1/users  (uses old schema)
/api/v2/users  (uses new schema)
```

**Option 2: Feature Flags**

Use feature flags to toggle between old and new behavior:

```python
if feature_flags.is_enabled('new_user_schema'):
    return user.full_name
else:
    return f"{user.first_name} {user.last_name}"
```

## Database-Specific Considerations

### PostgreSQL

**Advantages:**

- CONCURRENT index creation
- Transactional DDL
- Rich data types

**Example:**

```sql
-- Use CONCURRENTLY for indexes
CREATE INDEX CONCURRENTLY idx_users_email ON users(email);

-- Use IF NOT EXISTS
CREATE TABLE IF NOT EXISTS users (...);

-- Use CHECK constraints
ALTER TABLE users ADD CONSTRAINT check_email_format 
CHECK (email ~* '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}$');
```

### MySQL

**Considerations:**

- No transactional DDL
- Online DDL available in 5.6+
- Use ALGORITHM and LOCK clauses

**Example:**

```sql
-- Online DDL (MySQL 5.6+)
ALTER TABLE users 
ADD COLUMN phone VARCHAR(20),
ALGORITHM=INPLACE, LOCK=NONE;

-- Add index online
CREATE INDEX idx_users_email ON users(email) ALGORITHM=INPLACE, LOCK=NONE;
```

### SQL Server

**Considerations:**

- Use online index operations
- Consider table partitioning for large tables

**Example:**

```sql
-- Online index creation
CREATE INDEX idx_users_email ON users(email) WITH (ONLINE = ON);

-- Add column with default (optimized in SQL Server 2012+)
ALTER TABLE users ADD phone VARCHAR(20) NOT NULL DEFAULT '';
```

### MongoDB

**Schema-less but still needs migrations:**

```javascript
// Migration script
db.users.updateMany(
  { full_name: { $exists: false } },
  [{
    $set: {
      full_name: { $concat: ["$first_name", " ", "$last_name"] }
    }
  }]
);

// Remove old fields
db.users.updateMany(
  {},
  { $unset: { first_name: "", last_name: "" } }
);
```

## Best Practices

### General Guidelines

1. **Always write reversible migrations** - Include down/rollback scripts
2. **Test migrations thoroughly** - On copy of production data
3. **Use transactions** - When supported by database
4. **Make migrations idempotent** - Safe to run multiple times
5. **Keep migrations small** - One logical change per migration
6. **Never modify committed migrations** - Create new migration instead
7. **Document complex migrations** - Add comments explaining why
8. **Backup before migrating** - Always have a recovery plan

### Migration Naming

Use descriptive names:

```
✅ Good:
V1__create_users_table.sql
V2__add_email_index_to_users.sql
V3__add_orders_table_with_foreign_keys.sql

❌ Bad:
V1__migration.sql
V2__update.sql
V3__fix.sql
```

### Version Control

- Commit migrations with code changes
- Review migrations in pull requests
- Tag releases with migration versions
- Document breaking changes

### Performance Considerations

1. **Add indexes concurrently** - Avoid table locks
2. **Batch large updates** - Don't lock tables for long periods
3. **Use appropriate data types** - Avoid unnecessary conversions
4. **Monitor migration duration** - Set timeouts
5. **Test on production-sized data** - Performance issues appear at scale

### Security

1. **Use parameterized queries** - Prevent SQL injection
2. **Limit migration user permissions** - Only what's needed
3. **Audit migration execution** - Log who ran what when
4. **Encrypt sensitive data** - During migration
5. **Review migrations for data exposure** - No sensitive data in logs

### Team Coordination

1. **Communicate breaking changes** - Notify team in advance
2. **Coordinate deployment timing** - Align with code deployments
3. **Document migration dependencies** - What must run first
4. **Use migration locks** - Prevent concurrent execution
5. **Maintain migration changelog** - Track what changed when

## Troubleshooting

### Common Issues

**Migration fails midway:**

```bash
# Check migration status
alembic current

# Fix the issue, then resume
alembic upgrade head
```

**Dirty database state:**

```bash
# Mark migration as complete manually (use with caution)
alembic stamp head
```

**Merge conflicts in migrations:**

```bash
# Create merge migration
alembic merge -m "merge heads" head1 head2
```

**Performance issues:**

```sql
-- Add index concurrently
CREATE INDEX CONCURRENTLY idx_name ON table(column);

-- Use batching for large updates
-- See "Large Data Migrations" section above
```

**Rollback not working:**

- Ensure down migration is properly written
- Check for data dependencies
- May need manual intervention for data migrations

## Resources

- [Flyway Documentation](https://flywaydb.org/documentation/)
- [Liquibase Documentation](https://docs.liquibase.com/)
- [Alembic Documentation](https://alembic.sqlalchemy.org/)
- [TypeORM Migrations](https://typeorm.io/migrations)
- [Diesel Migrations](https://diesel.rs/guides/getting-started)
- [Doctrine Migrations](https://www.doctrine-project.org/projects/migrations.html)
- [PostgreSQL Online DDL](https://www.postgresql.org/docs/current/sql-createindex.html)
