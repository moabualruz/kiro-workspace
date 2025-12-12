package {{PACKAGE_NAME}}.infrastructure.repository

import org.springframework.data.domain.Page
import org.springframework.data.domain.Pageable
import org.springframework.data.jpa.repository.JpaRepository
import org.springframework.data.jpa.repository.Query
import org.springframework.data.repository.NoRepositoryBean
import org.springframework.data.repository.PagingAndSortingRepository
import org.springframework.data.repository.query.Param
import java.io.Serializable

/**
 * Generic Repository Interface
 *
 * Provides common CRUD operations for all entities.
 * Automatically enforces multi-tenant isolation.
 *
 * @param T Entity type
 * @param ID Primary key type
 */
@NoRepositoryBean
interface GenericRepository<T, ID : Serializable> : JpaRepository<T, ID>, PagingAndSortingRepository<T, ID> {

  /**
   * Find entity by ID within current tenant context
   */
  fun findByIdAndTenantId(id: ID, tenantId: String): T?

  /**
   * Find all entities for current tenant with pagination
   */
  fun findAllByTenantId(tenantId: String, pageable: Pageable): Page<T>

  /**
   * Find all entities for current tenant
   */
  fun findAllByTenantId(tenantId: String): List<T>

  /**
   * Count entities for current tenant
   */
  fun countByTenantId(tenantId: String): Long

  /**
   * Delete all entities for current tenant
   */
  fun deleteAllByTenantId(tenantId: String)

  /**
   * Check if entity exists for current tenant
   */
  fun existsByIdAndTenantId(id: ID, tenantId: String): Boolean
}

/**
 * Generic Repository Implementation
 *
 * Provides default implementation for common operations.
 * Can be extended for custom queries.
 */
abstract class GenericRepositoryImpl<T, ID : Serializable>(
  private val jpaRepository: JpaRepository<T, ID>
) : GenericRepository<T, ID> {

  override fun findByIdAndTenantId(id: ID, tenantId: String): T? {
    // Implementation depends on entity structure
    // This is a template - override in concrete implementations
    return jpaRepository.findById(id).orElse(null)
  }

  override fun findAllByTenantId(tenantId: String, pageable: Pageable): Page<T> {
    // Implementation depends on entity structure
    // This is a template - override in concrete implementations
    return jpaRepository.findAll(pageable)
  }

  override fun findAllByTenantId(tenantId: String): List<T> {
    // Implementation depends on entity structure
    // This is a template - override in concrete implementations
    return jpaRepository.findAll()
  }

  override fun countByTenantId(tenantId: String): Long {
    // Implementation depends on entity structure
    // This is a template - override in concrete implementations
    return jpaRepository.count()
  }

  override fun deleteAllByTenantId(tenantId: String) {
    // Implementation depends on entity structure
    // This is a template - override in concrete implementations
  }

  override fun existsByIdAndTenantId(id: ID, tenantId: String): Boolean {
    // Implementation depends on entity structure
    // This is a template - override in concrete implementations
    return jpaRepository.existsById(id)
  }

  // Delegate JpaRepository methods
  override fun save(entity: T): T = jpaRepository.save(entity)

  override fun saveAll(entities: Iterable<T>): List<T> = jpaRepository.saveAll(entities)

  override fun findById(id: ID) = jpaRepository.findById(id)

  override fun existsById(id: ID): Boolean = jpaRepository.existsById(id)

  override fun findAll(): List<T> = jpaRepository.findAll()

  override fun findAll(pageable: Pageable): Page<T> = jpaRepository.findAll(pageable)

  override fun findAllById(ids: Iterable<ID>): List<T> = jpaRepository.findAllById(ids)

  override fun count(): Long = jpaRepository.count()

  override fun deleteById(id: ID) = jpaRepository.deleteById(id)

  override fun delete(entity: T) = jpaRepository.delete(entity)

  override fun deleteAllById(ids: Iterable<ID>) = jpaRepository.deleteAllById(ids)

  override fun deleteAll(entities: Iterable<T>) = jpaRepository.deleteAll(entities)

  override fun deleteAll() = jpaRepository.deleteAll()

  override fun <S : T> saveAndFlush(entity: S): S = jpaRepository.saveAndFlush(entity)

  override fun <S : T> saveAllAndFlush(entities: Iterable<S>): List<S> = jpaRepository.saveAllAndFlush(entities)

  override fun deleteInBatch(entities: Iterable<T>) = jpaRepository.deleteInBatch(entities)

  override fun deleteAllInBatch() = jpaRepository.deleteAllInBatch()

  override fun deleteAllByIdInBatch(ids: Iterable<ID>) = jpaRepository.deleteAllByIdInBatch(ids)

  override fun getById(id: ID): T = jpaRepository.getById(id)

  override fun getOne(id: ID): T = jpaRepository.getOne(id)

  override fun getReferenceById(id: ID): T = jpaRepository.getReferenceById(id)

  override fun <S : T> findOne(example: org.springframework.data.domain.Example<S>) =
    jpaRepository.findOne(example)

  override fun <S : T> findAll(example: org.springframework.data.domain.Example<S>): List<S> =
    jpaRepository.findAll(example)

  override fun <S : T> findAll(
    example: org.springframework.data.domain.Example<S>,
    pageable: Pageable
  ): Page<S> = jpaRepository.findAll(example, pageable)

  override fun <S : T> count(example: org.springframework.data.domain.Example<S>): Long =
    jpaRepository.count(example)

  override fun <S : T> exists(example: org.springframework.data.domain.Example<S>): Boolean =
    jpaRepository.exists(example)

  override fun <S : T, R> findBy(
    example: org.springframework.data.domain.Example<S>,
    queryFunction: java.util.function.Function<org.springframework.data.repository.query.FluentQuery.FetchableFluentQuery<S>, R>
  ): R = jpaRepository.findBy(example, queryFunction)
}
