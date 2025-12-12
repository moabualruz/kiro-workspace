package com.example.infrastructure.persistence.repository;

import com.example.domain.model.entity.Task;
import com.example.domain.model.valueobject.TaskId;
import com.example.domain.port.TaskRepository;
import com.example.infrastructure.persistence.entity.TaskEntity;
import com.example.infrastructure.persistence.mapper.TaskMapper;
import jakarta.inject.Singleton;

import java.util.List;
import java.util.Objects;
import java.util.Optional;
import java.util.stream.Collectors;
import java.util.stream.StreamSupport;

/**
 * Adapter implementing the TaskRepository port using Micronaut Data.
 * Translates between domain and persistence models.
 */
@Singleton
public class TaskRepositoryAdapter implements TaskRepository {
    
    private final MicronautDataTaskRepository dataRepository;
    private final TaskMapper mapper;

    public TaskRepositoryAdapter(MicronautDataTaskRepository dataRepository, TaskMapper mapper) {
        this.dataRepository = Objects.requireNonNull(dataRepository);
        this.mapper = Objects.requireNonNull(mapper);
    }

    @Override
    public Task save(Task task) {
        TaskEntity entity = mapper.toEntity(task);
        TaskEntity saved = dataRepository.save(entity);
        return mapper.toDomain(saved);
    }

    @Override
    public Optional<Task> findById(TaskId id) {
        return dataRepository.findById(id.getValue())
            .map(mapper::toDomain);
    }

    @Override
    public List<Task> findAll() {
        return StreamSupport.stream(dataRepository.findAll().spliterator(), false)
            .map(mapper::toDomain)
            .collect(Collectors.toList());
    }

    @Override
    public void deleteById(TaskId id) {
        dataRepository.deleteById(id.getValue());
    }

    @Override
    public boolean existsById(TaskId id) {
        return dataRepository.existsById(id.getValue());
    }
}
