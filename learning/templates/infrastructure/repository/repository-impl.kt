package {{package}}.infrastructure.persistence.repository

import {{package}}.domain.model.entity.{{EntityName}}
import {{package}}.domain.model.valueobject.{{IdType}}
import {{package}}.domain.port.{{EntityName}}Repository
import {{package}}.infrastructure.persistence.mapper.{{EntityName}}Mapper
import org.springframework.stereotype.Repository
import org.springframework.transaction.annotation.Transactional

/**
 * JPA adapter implementing the {{EntityName}}Repository port.
 * Translates between domain and persistence layers using Spring Data JPA.
 */
@Repository
@Transactional
class Jpa{{EntityName}}RepositoryAdapter(
    private val springDataRepository: SpringData{{EntityName}}Repository
) : {{EntityName}}Repository {
    
    override fun save({{entityName}}: {{EntityName}}): {{EntityName}} {
        return try {
            val jpaEntity = {{EntityName}}Mapper.toJpaEntity({{entityName}})
            val saved = springDataRepository.save(jpaEntity)
            {{EntityName}}Mapper.toDomain(saved)
        } catch (e: Exception) {
            throw RepositoryException("Failed to save {{entityName}}: ${e.message}", e)
        }
    }
    
    override fun findById(id: {{IdType}}): {{EntityName}}? {
        return try {
            springDataRepository.findById(id.value)
                .map { {{EntityName}}Mapper.toDomain(it) }
                .orElse(null)
        } catch (e: Exception) {
            throw RepositoryException("Failed to find {{entityName}} by id: ${e.message}", e)
        }
    }
    
    override fun findAll(): List<{{EntityName}}> {
        return try {
            springDataRepository.findAll()
                .map { {{EntityName}}Mapper.toDomain(it) }
        } catch (e: Exception) {
            throw RepositoryException("Failed to find all {{entityName}}s: ${e.message}", e)
        }
    }
    
    override fun deleteById(id: {{IdType}}) {
        try {
            if (!springDataRepository.existsById(id.value)) {
                throw EntityNotFoundException("{{EntityName}} with id ${id.value} not found")
            }
            springDataRepository.deleteById(id.value)
        } catch (e: EntityNotFoundException) {
            throw e
        } catch (e: Exception) {
            throw RepositoryException("Failed to delete {{entityName}}: ${e.message}", e)
        }
    }
    
    override fun exists(id: {{IdType}}): Boolean {
        return try {
            springDataRepository.existsById(id.value)
        } catch (e: Exception) {
            throw RepositoryException("Failed to check {{entityName}} existence: ${e.message}", e)
        }
    }
    
    // Add custom query methods here
    // Example:
    // override fun findBy{{Property1}}({{property1}}: {{Property1Type}}): List<{{EntityName}}> {
    //     return springDataRepository.findBy{{Property1}}({{property1}}.value)
    //         .map { {{EntityName}}Mapper.toDomain(it) }
    // }
}

/**
 * Spring Data JPA repository interface.
 * Provides database operations using Spring Data conventions.
 */
interface SpringData{{EntityName}}Repository : org.springframework.data.jpa.repository.JpaRepository<{{EntityName}}JpaEntity, String> {
    // Add custom query methods here
    // Example:
    // fun findBy{{Property1}}({{property1}}: String): List<{{EntityName}}JpaEntity>
}

/**
 * Exception thrown when repository operations fail.
 */
class RepositoryException(message: String, cause: Throwable? = null) : RuntimeException(message, cause)

/**
 * Exception thrown when an entity is not found.
 */
class EntityNotFoundException(message: String) : RuntimeException(message)
