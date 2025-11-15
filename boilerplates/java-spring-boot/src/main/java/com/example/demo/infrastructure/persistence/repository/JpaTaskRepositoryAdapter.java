package com.example.demo.infrastructure.persistence.repository;

import com.example.demo.domain.model.entity.Task;
import com.example.demo.domain.model.valueobject.TaskId;
import com.example.demo.domain.port.TaskRepository;
import com.example.demo.infrastructure.persistence.entity.TaskJpaEntity;
import com.example.demo.infrastructure.persistence.mapper.TaskMapper;
import org.springframework.stereotype.Repository;

import java.util.List;
import java.util.Objects;
import java.util.Optional;
import java.util.stream.Collectors;

/**
 * Adapter implementing the TaskRepository port using Spring Data JPA.
 * Translates between domain and persistence models.
 */
@Repository
public class JpaTaskRepositoryAdapter implements TaskRepository {
    
    private final SpringDataTaskRepository springDataRepository;
    private final TaskMapper mapper;

    public JpaTaskRepositoryAdapter(SpringDataTaskRepository springDataRepository, 
                                    TaskMapper mapper) {
        this.springDataRepository = Objects.requireNonNull(springDataRepository);
        this.mapper = Objects.requireNonNull(mapper);
    }

    @Override
    public Task save(Task task) {
        TaskJpaEntity entity = mapper.toJpaEntity(task);
        TaskJpaEntity saved = springDataRepository.save(entity);
        return mapper.toDomain(saved);
    }

    @Override
    public Optional<Task> findById(TaskId id) {
        return springDataRepository.findById(id.getValue())
            .map(mapper::toDomain);
    }

    @Override
    public List<Task> findAll() {
        return springDataRepository.findAll()
            .stream()
            .map(mapper::toDomain)
            .collect(Collectors.toList());
    }

    @Override
    public void deleteById(TaskId id) {
        springDataRepository.deleteById(id.getValue());
    }

    @Override
    public boolean existsById(TaskId id) {
        return springDataRepository.existsById(id.getValue());
    }
}
