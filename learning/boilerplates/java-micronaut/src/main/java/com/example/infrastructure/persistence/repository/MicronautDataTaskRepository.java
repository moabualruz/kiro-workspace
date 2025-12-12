package com.example.infrastructure.persistence.repository;

import com.example.infrastructure.persistence.entity.TaskEntity;
import io.micronaut.data.jdbc.annotation.JdbcRepository;
import io.micronaut.data.model.query.builder.sql.Dialect;
import io.micronaut.data.repository.CrudRepository;

import java.util.UUID;

/**
 * Micronaut Data repository interface for TaskEntity.
 * Provides CRUD operations through Micronaut Data.
 */
@JdbcRepository(dialect = Dialect.POSTGRES)
public interface MicronautDataTaskRepository extends CrudRepository<TaskEntity, UUID> {
}
