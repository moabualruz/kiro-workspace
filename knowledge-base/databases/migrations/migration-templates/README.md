# Database Migration Templates

This directory contains reusable migration script templates for common database operations.

## Template Files

### SQL Migration Templates

- `V1__initial_schema.sql` - Initial schema creation template
- `V2__add_column.sql` - Adding a new column template
- `V3__rename_column.sql` - Renaming a column template
- `V4__change_column_type.sql` - Changing column type template
- `V5__create_index.sql` - Creating an index template
- `V6__add_constraint.sql` - Adding a constraint template
- `V7__data_migration.sql` - Data migration template
- `R__create_function.sql` - Creating a function template

### Kotlin Configuration Templates

- `FlywayConfiguration.kt` - Flyway configuration template
- `LiquibaseConfiguration.kt` - Liquibase configuration template
- `MultiTenantMigrationService.kt` - Multi-tenant migration service template

## Usage

1. Copy the appropriate template
2. Rename with your migration version and description
3. Customize for your specific needs
4. Test in staging environment before production

## Best Practices

- Keep migrations small and focused
- Use descriptive names
- Include comments explaining the change
- Test rollback procedures
- Validate data before and after migration
- Monitor migration performance
