package com.example.demo.infrastructure.persistence.repository;

import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.port.TaskRepository;
import com.example.demo.infrastructure.persistence.entity.TaskPanacheEntity;
import com.example.demo.infrastructure.persistence.mapper.TaskMapper;
import jakarta.enterprise.context.ApplicationScoped;

import java.util.List;
import java.util.Objects;
import java.util.Optional;
import java.util.stream.Collectors;

/**
 * Adapter implementing the TaskRepository port using Hibernate Panache.
 * Translates between domain and persistence models.
 */
@ApplicationScoped
public class PanacheTaskRepositoryAdapter implements TaskRepository {
    
    private final TaskMapper mapper;

    public PanacheTaskRepositoryAdapter(TaskMapper mapper) {
        this.mapper = Objects.requireNonNull(mapper);
    }

    @Override
    public Task save(Task task) {
        TaskPanacheEntity entity = mapper.toPanacheEntity(task);
        entity.persist();
        return mapper.toDomain(entity);
    }

    @Override
    public Optional<Task> findById(TaskId id) {
        return TaskPanacheEntity.<TaskPanacheEntity>findByIdOptional(id.getValue())
            .map(mapper::toDomain);
    }

    @Override
    public List<Task> findAll() {
        return TaskPanacheEntity.<TaskPanacheEntity>listAll()
            .stream()
            .map(mapper::toDomain)
            .collect(Collectors.toList());
    }

    @Override
    public void deleteById(TaskId id) {
        TaskPanacheEntity.deleteById(id.getValue());
    }

    @Override
    public boolean existsById(TaskId id) {
        return TaskPanacheEntity.findByIdOptional(id.getValue()).isPresent();
    }
}
