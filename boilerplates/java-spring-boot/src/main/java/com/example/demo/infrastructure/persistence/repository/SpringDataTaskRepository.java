package com.example.demo.infrastructure.persistence.repository;

import com.example.demo.infrastructure.persistence.entity.TaskJpaEntity;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.stereotype.Repository;

import java.util.UUID;

/**
 * Spring Data JPA repository interface.
 * Provides CRUD operations out of the box.
 */
@Repository
public interface SpringDataTaskRepository extends JpaRepository<TaskJpaEntity, UUID> {
}
