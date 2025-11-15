package com.example.demo.infrastructure.persistence.entity;

import io.quarkus.hibernate.orm.panache.PanacheEntityBase;
import jakarta.persistence.*;

import java.time.Instant;
import java.util.UUID;

/**
 * JPA entity for Task using Panache.
 * Represents the database table structure.
 */
@Entity
@Table(name = "tasks")
public class TaskPanacheEntity extends PanacheEntityBase {
    
    @Id
    @Column(name = "id", nullable = false)
    public UUID id;
    
    @Column(name = "title", nullable = false, length = 200)
    public String title;
    
    @Column(name = "description", length = 2000)
    public String description;
    
    @Column(name = "completed", nullable = false)
    public boolean completed;
    
    @Column(name = "created_at", nullable = false)
    public Instant createdAt;
    
    @Column(name = "updated_at", nullable = false)
    public Instant updatedAt;
}
