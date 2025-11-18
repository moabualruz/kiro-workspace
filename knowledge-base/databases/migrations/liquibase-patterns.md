# Liquibase Migration Patterns

## Overview

Liquibase is an open-source database change management solution that provides more advanced features than Flyway, including automatic rollback generation, multiple changelog formats (SQL, XML, YAML, JSON), and sophisticated change tracking. Liquibase is particularly useful for complex multi-tenant environments requiring fine-grained control over migrations.

## Key Concepts

### Liquibase Fundamentals

- **Changelog**: Master file containing all database changes (XML, YAML, JSON, or SQL format)
- **Changeset**: Individual database change with unique ID and author
- **Rollback**: Automatic or custom SQL to undo a changeset
- **Preconditions**: Conditions that must be met before executing a changeset
- **Contexts**: Tags to control which changesets execute in different environments
- **Labels**: Additional metadata for organizing and filtering changesets

### Changelog Formats

**YAML Format** (Recommended for readability):

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - createTable:
            tableName: users
            columns:
              - column:
                  name: id
                  type: UUID
                  constraints:
                    primaryKey: true
```

**XML Format** (Traditional):

```xml
<databaseChangeLog>
  <changeSet id="1" author="dev-team">
    <createTable tableName="users">
      <column name="id" type="UUID">
        <constraints primaryKey="true"/>
      </column>
    </createTable>
  </changeSet>
</databaseChangeLog>
```

**SQL Format** (Simple):

```sql
--liquibase formatted sql
--changeset dev-team:1
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email VARCHAR(255) NOT NULL UNIQUE
);
```

## Changeset Management

### Changeset Structure

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: john.doe
      description: "Create users table"
      context: "prod,staging"
      labels: "core,v1.0"
      preconditions:
        - onFail: MARK_RAN
          - dbms:
              type: postgresql
      changes:
        - createTable:
            tableName: users
            columns:
              - column:
                  name: id
                  type: UUID
                  constraints:
                    primaryKey: true
              - column:
                  name: email
                  type: VARCHAR(255)
                  constraints:
                    nullable: false
                    unique: true
      rollback:
        - dropTable:
            tableName: users
```

### Best Practices for Changesets

1. **One Change Per Changeset**: Each changeset should represent a single logical change
2. **Unique IDs**: Use meaningful, unique IDs (e.g., `1`, `2`, `add_user_status`)
3. **Author Attribution**: Always include author for accountability
4. **Descriptions**: Add clear descriptions of what the change does
5. **Preconditions**: Use preconditions to handle edge cases
6. **Rollback Definitions**: Always define rollback for production safety

### Preconditions

Control changeset execution with preconditions:

```yaml
databaseChangeLog:
  - changeSet:
      id: 2
      author: dev-team
      preconditions:
        - onFail: MARK_RAN
          - tableExists:
              tableName: users
      changes:
        - addColumn:
            tableName: users
            columns:
              - column:
                  name: status
                  type: VARCHAR(20)
                  defaultValue: "active"
```

### Contexts and Labels

Use contexts for environment-specific changes:

```yaml
databaseChangeLog:
  # Runs in all environments
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - createTable:
            tableName: users

  # Only runs in production
  - changeSet:
      id: 2
      author: dev-team
      context: "prod"
      changes:
        - createIndex:
            indexName: idx_users_email
            tableName: users
            columns:
              - column:
                  name: email

  # Only runs in development
  - changeSet:
      id: 3
      author: dev-team
      context: "dev"
      changes:
        - insert:
            tableName: users
            columns:
              - column:
                  name: email
                  value: "test@example.com"
```

## Rollback Strategies

### Automatic Rollback

Liquibase can automatically generate rollback SQL for many operations:

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - createTable:
            tableName: users
            columns:
              - column:
                  name: id
                  type: UUID
                  constraints:
                    primaryKey: true
      # Liquibase automatically generates: DROP TABLE users
```

### Custom Rollback

For complex changes, define custom rollback:

```yaml
databaseChangeLog:
  - changeSet:
      id: 2
      author: dev-team
      changes:
        - sql:
            sql: "UPDATE users SET status = 'active' WHERE status IS NULL"
      rollback:
        - sql:
            sql: "UPDATE users SET status = NULL WHERE status = 'active'"
```

### Rollback Commands

```bash
# Rollback last changeset
liquibase rollback-one-changeset

# Rollback to specific tag
liquibase rollback --tag=v1.0

# Rollback N changesets
liquibase rollback-count --count=3

# Rollback to date
liquibase rollback-to-date --date=2024-01-01

# Preview rollback SQL
liquibase rollback-sql --tag=v1.0
```

### Rollback Safety Nets

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      failOnError: true  # Stop on error
      changes:
        - createTable:
            tableName: users
      rollback:
        - dropTable:
            tableName: users
```

## Multi-Tenant Patterns

### Schema-per-Tenant

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - sql:
            sql: "CREATE SCHEMA IF NOT EXISTS tenant_${tenantId}"
        - sql:
            sql: "SET search_path TO tenant_${tenantId}"
        - createTable:
            tableName: users
            schemaName: "tenant_${tenantId}"
            columns:
              - column:
                  name: id
                  type: UUID
                  constraints:
                    primaryKey: true
```

### Tenant-Specific Contexts

```yaml
databaseChangeLog:
  # Core schema changes (all tenants)
  - changeSet:
      id: 1
      author: dev-team
      context: "all-tenants"
      changes:
        - createTable:
            tableName: users

  # Tenant-specific changes
  - changeSet:
      id: 2
      author: dev-team
      context: "tenant-premium"
      changes:
        - addColumn:
            tableName: users
            columns:
              - column:
                  name: premium_features
                  type: JSONB
```

### Spring Boot Integration

```kotlin
// LiquibaseConfiguration.kt
@Configuration
class LiquibaseConfiguration {
    
    @Bean
    fun liquibase(dataSource: DataSource): Liquibase {
        val liquibase = Liquibase(
            "db/changelog/db.changelog-master.yaml",
            ClassPathResource("db/changelog/"),
            dataSource
        )
        
        // Set context for current environment
        val context = System.getenv("LIQUIBASE_CONTEXT") ?: "dev"
        liquibase.contexts = context
        
        return liquibase
    }
}
```

## Advanced Features

### Stored Procedures

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - createProcedure:
            procedureName: get_user_count
            procedureBody: |
              BEGIN
                SELECT COUNT(*) FROM users;
              END;
```

### Triggers

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - sql:
            sql: |
              CREATE TRIGGER users_audit_trigger
              AFTER INSERT OR UPDATE ON users
              FOR EACH ROW
              EXECUTE FUNCTION audit_trigger_func();
```

### Data Migrations

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - insert:
            tableName: users
            columns:
              - column:
                  name: id
                  value: "550e8400-e29b-41d4-a716-446655440000"
              - column:
                  name: email
                  value: "admin@example.com"
```

### Batch Updates

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      changes:
        - update:
            tableName: users
            columns:
              - column:
                  name: status
                  value: "active"
            where: "status IS NULL"
```

## Validation and Checks

### Precondition Checks

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      preconditions:
        - onFail: HALT
          - dbms:
              type: postgresql
          - runningAs:
              username: postgres
      changes:
        - createTable:
            tableName: users
```

### Custom Validation

```kotlin
// CustomPrecondition.kt
class TenantExistsPrecondition : CustomPrecondition {
    override fun check(database: Database?) {
        // Validate tenant exists before applying migration
        val tenantId = System.getenv("TENANT_ID")
        if (tenantId == null) {
            throw PreconditionFailedException("TENANT_ID not set")
        }
    }
}
```

## Monitoring and Reporting

### Migration History

```kotlin
// LiquibaseHistoryService.kt
@Service
class LiquibaseHistoryService(
    private val dataSource: DataSource
) {
    
    fun getMigrationHistory(): List<ChangeSetInfo> {
        return dataSource.connection.use { connection ->
            val statement = connection.createStatement()
            val resultSet = statement.executeQuery(
                "SELECT * FROM databasechangelog ORDER BY orderexecuted DESC"
            )
            
            val history = mutableListOf<ChangeSetInfo>()
            while (resultSet.next()) {
                history.add(
                    ChangeSetInfo(
                        id = resultSet.getString("id"),
                        author = resultSet.getString("author"),
                        filename = resultSet.getString("filename"),
                        dateexecuted = resultSet.getTimestamp("dateexecuted").toLocalDateTime(),
                        orderexecuted = resultSet.getInt("orderexecuted"),
                        exectype = resultSet.getString("exectype"),
                        md5sum = resultSet.getString("md5sum"),
                        description = resultSet.getString("description")
                    )
                )
            }
            history
        }
    }
}

data class ChangeSetInfo(
    val id: String,
    val author: String,
    val filename: String,
    val dateexecuted: LocalDateTime,
    val orderexecuted: Int,
    val exectype: String,
    val md5sum: String,
    val description: String
)
```

### Status Report

```bash
# Show pending changesets
liquibase status

# Show detailed status
liquibase status --verbose

# Generate status report
liquibase status --format=json > migration-status.json
```

## Troubleshooting

### Common Issues

**Issue**: Changeset checksum mismatch

- **Solution**: Use `liquibase clearCheckSums` to recalculate checksums (use with caution)

**Issue**: Rollback fails

- **Solution**: Ensure rollback SQL is defined and tested. Use `liquibase rollback-sql` to preview.

**Issue**: Precondition prevents changeset execution

- **Solution**: Check precondition logic and database state. Use `onFail: MARK_RAN` to skip on failure.

### Debugging

Enable debug logging:

```yaml
logging:
  level:
    liquibase: DEBUG
```

## Best Practices Summary

1. **Use YAML Format**: More readable than XML, easier to maintain
2. **One Change Per Changeset**: Simplifies rollback and debugging
3. **Always Define Rollback**: Essential for production safety
4. **Use Preconditions**: Handle edge cases and database state variations
5. **Test Rollbacks**: Always test rollback procedures before production
6. **Version Control**: Store all changelogs in version control
7. **Use Contexts**: Separate environment-specific changes
8. **Document Changes**: Include descriptions and comments
9. **Monitor Execution**: Track migration history and failures
10. **Automate Validation**: Use preconditions to validate database state

## Comparison: Flyway vs Liquibase

| Feature | Flyway | Liquibase |
|---------|--------|-----------|
| Rollback | Manual | Automatic/Custom |
| Formats | SQL only | SQL, XML, YAML, JSON |
| Preconditions | Limited | Advanced |
| Contexts | No | Yes |
| Complexity | Simple | Advanced |
| Learning Curve | Low | Medium |
| Multi-tenant | Good | Excellent |
| Enterprise Features | Limited | Extensive |

## References

- [Liquibase Official Documentation](https://docs.liquibase.com/)
- [Liquibase Best Practices](https://docs.liquibase.com/concepts/bestpractices.html)
- [Liquibase Changelog Formats](https://docs.liquibase.com/concepts/changelogs/home.html)
- [Spring Boot Liquibase Integration](https://docs.spring.io/spring-boot/docs/current/reference/html/howto.html#howto.data-initialization.migration-tool.liquibase)
