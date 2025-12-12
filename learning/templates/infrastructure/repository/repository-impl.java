package {{package}}.infrastructure.persistence.repository;

import {{package}}.domain.model.entity.{{EntityName}};
import {{package}}.domain.model.valueobject.{{IdType}};
import {{package}}.domain.port.{{EntityName}}Repository;
import {{package}}.infrastructure.persistence.mapper.{{EntityName}}Mapper;
import org.springframework.stereotype.Repository;
import org.springframework.transaction.annotation.Transactional;

import java.util.List;
import java.util.Optional;
import java.util.stream.Collectors;

/**
 * JPA adapter implementing the {{EntityName}}Repository port.
 * Translates between domain and persistence layers using Spring Data JPA.
 */
@Repository
@Transactional
public class Jpa{{EntityName}}RepositoryAdapter implements {{EntityName}}Repository {
    
    private final SpringData{{EntityName}}Repository springDataRepository;
    
    public Jpa{{EntityName}}RepositoryAdapter(SpringData{{EntityName}}Repository springDataRepository) {
        this.springDataRepository = springDataRepository;
    }
    
    @Override
    public {{EntityName}} save({{EntityName}} {{entityName}}) {
        try {
            var jpaEntity = {{EntityName}}Mapper.toJpaEntity({{entityName}});
            var saved = springDataRepository.save(jpaEntity);
            return {{EntityName}}Mapper.toDomain(saved);
        } catch (Exception e) {
            throw new RepositoryException("Failed to save {{entity_name}}: " + e.getMessage(), e);
        }
    }
    
    @Override
    public Optional<{{EntityName}}> findById({{IdType}} id) {
        try {
            return springDataRepository.findById(id.value())
                    .map({{EntityName}}Mapper::toDomain);
        } catch (Exception e) {
            throw new RepositoryException("Failed to find {{entity_name}} by id: " + e.getMessage(), e);
        }
    }
    
    @Override
    public List<{{EntityName}}> findAll() {
        try {
            return springDataRepository.findAll().stream()
                    .map({{EntityName}}Mapper::toDomain)
                    .collect(Collectors.toList());
        } catch (Exception e) {
            throw new RepositoryException("Failed to find all {{entity_name}}s: " + e.getMessage(), e);
        }
    }
    
    @Override
    public void deleteById({{IdType}} id) {
        try {
            if (!springDataRepository.existsById(id.value())) {
                throw new EntityNotFoundException("{{EntityName}} with id " + id.value() + " not found");
            }
            springDataRepository.deleteById(id.value());
        } catch (EntityNotFoundException e) {
            throw e;
        } catch (Exception e) {
            throw new RepositoryException("Failed to delete {{entity_name}}: " + e.getMessage(), e);
        }
    }
    
    @Override
    public boolean exists({{IdType}} id) {
        try {
            return springDataRepository.existsById(id.value());
        } catch (Exception e) {
            throw new RepositoryException("Failed to check {{entity_name}} existence: " + e.getMessage(), e);
        }
    }
    
    // Add custom query methods here
    // Example:
    // @Override
    // public List<{{EntityName}}> findBy{{Property1}}({{Property1Type}} {{property1}}) {
    //     return springDataRepository.findBy{{Property1}}({{property1}}.value()).stream()
    //             .map({{EntityName}}Mapper::toDomain)
    //             .collect(Collectors.toList());
    // }
}

/**
 * Exception thrown when repository operations fail.
 */
class RepositoryException extends RuntimeException {
    public RepositoryException(String message, Throwable cause) {
        super(message, cause);
    }
}

/**
 * Exception thrown when an entity is not found.
 */
class EntityNotFoundException extends RuntimeException {
    public EntityNotFoundException(String message) {
        super(message);
    }
}
