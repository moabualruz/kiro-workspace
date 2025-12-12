# Repository Pattern Templates

This directory contains reusable repository templates implementing the repository pattern with Spring Data JPA.

## Overview

These templates follow repository pattern best practices including:

- **Generic Repository Interface**: Base interface for common CRUD operations
- **Custom Queries**: Named queries and custom finder methods
- **Pagination Support**: Offset-based and cursor-based pagination
- **Multi-Tenancy**: Automatic tenant filtering
- **Type Safety**: Generic types for reusability
- **Transaction Management**: Proper transaction boundaries

## Templates

- `generic-repository.kt` - Generic repository interface and implementation
- `user-repository.kt` - User-specific repository example
- `product-repository.kt` - Product-specific repository example

## Usage

1. Copy the generic repository template
2. Create domain-specific repositories extending the generic interface
3. Add custom query methods as needed
4. Use in service layer for data access

## Repository Pattern Benefits

- **Abstraction**: Decouples business logic from persistence
- **Testability**: Easy to mock for unit testing
- **Reusability**: Generic operations across entities
- **Maintainability**: Centralized data access logic
- **Flexibility**: Easy to switch persistence mechanisms

## Generic Repository Interface

```kotlin
interface Repository<T, ID> {
  fun save(entity: T): T
  fun saveAll(entities: List<T>): List<T>
  fun findById(id: ID): T?
  fun findAll(): List<T>
  fun findAll(pageable: Pageable): Page<T>
  fun delete(entity: T)
  fun deleteById(id: ID)
  fun count(): Long
  fun exists(id: ID): Boolean
}
```

## Custom Queries

### Named Queries

```kotlin
@Query("SELECT u FROM User u WHERE u.email = :email AND u.tenantId = :tenantId")
fun findByEmail(email: String, tenantId: String): User?
```

### Query Methods

```kotlin
fun findByStatusAndTenantId(status: UserStatus, tenantId: String): List<User>
```

### Pagination

```kotlin
fun findByStatusAndTenantId(
  status: UserStatus,
  tenantId: String,
  pageable: Pageable
): Page<User>
```

## Multi-Tenancy

Repositories automatically filter by tenant:

```kotlin
// Service layer
val users = userRepository.findByStatus(UserStatus.ACTIVE)
// Repository automatically adds: AND tenantId = currentTenantId
```

## DTO Mapping with MapStruct

Repositories work with entities; DTOs are mapped in the service layer:

```kotlin
// Repository returns entity
val user = userRepository.findById(id)

// Service maps to DTO
val userDto = userMapper.toDto(user)
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- Repository implementation
- Custom query methods
- Pagination handling
- Multi-tenant filtering
- Transaction management

## References

- [Spring Data JPA Documentation](https://spring.io/projects/spring-data-jpa)
- [Repository Pattern](https://martinfowler.com/eaaCatalog/repository.html)
- [Domain-Driven Design](https://www.domainlanguage.com/ddd/)
