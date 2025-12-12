# ECS (Entity-Component-System) Patterns in Rust

## Overview

Entity-Component-System (ECS) is a data-oriented architecture pattern that separates data from behavior. Instead of organizing code around objects with methods, ECS organizes data into components and behavior into systems.

Rust's type system and ownership model make ECS particularly effective, enabling high-performance, cache-friendly, and massively parallel systems.

## Key Concepts

### Entities

Entities are unique identifiers representing objects in the system.

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Entity(u64);

impl Entity {
    pub fn new(id: u64) -> Self {
        Entity(id)
    }
}
```

### Components

Components are data containers. Each entity can have multiple components.

```rust
// Position component
#[derive(Clone, Copy, Debug)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

// Velocity component
#[derive(Clone, Copy, Debug)]
pub struct Velocity {
    pub dx: f32,
    pub dy: f32,
}

// Health component
#[derive(Clone, Copy, Debug)]
pub struct Health {
    pub current: u32,
    pub max: u32,
}
```

### Systems

Systems are functions that operate on entities with specific components.

```rust
pub struct PhysicsSystem;

impl PhysicsSystem {
    pub fn update(
        positions: &mut [Position],
        velocities: &[Velocity],
        dt: f32,
    ) {
        for (pos, vel) in positions.iter_mut().zip(velocities.iter()) {
            pos.x += vel.dx * dt;
            pos.y += vel.dy * dt;
        }
    }
}
```

### World

The world manages all entities and components.

```rust
pub struct World {
    entities: Vec<Entity>,
    positions: Vec<Option<Position>>,
    velocities: Vec<Option<Velocity>>,
    healths: Vec<Option<Health>>,
}

impl World {
    pub fn new() -> Self {
        World {
            entities: Vec::new(),
            positions: Vec::new(),
            velocities: Vec::new(),
            healths: Vec::new(),
        }
    }

    pub fn create_entity(&mut self) -> Entity {
        let id = self.entities.len() as u64;
        let entity = Entity::new(id);
        self.entities.push(entity);
        self.positions.push(None);
        self.velocities.push(None);
        self.healths.push(None);
        entity
    }

    pub fn add_component<C: Component>(&mut self, entity: Entity, component: C) {
        // Implementation depends on component type
    }
}
```

## Patterns and Examples

### Pattern 1: Simple ECS Implementation

A basic ECS with dense storage for cache efficiency.

```rust
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Entity(u64);

#[derive(Clone, Copy, Debug)]
pub struct Position { pub x: f32, pub y: f32 }

#[derive(Clone, Copy, Debug)]
pub struct Velocity { pub dx: f32, pub dy: f32 }

pub struct World {
    next_entity_id: u64,
    positions: HashMap<Entity, Position>,
    velocities: HashMap<Entity, Velocity>,
}

impl World {
    pub fn new() -> Self {
        World {
            next_entity_id: 0,
            positions: HashMap::new(),
            velocities: HashMap::new(),
        }
    }

    pub fn create_entity(&mut self) -> Entity {
        let entity = Entity(self.next_entity_id);
        self.next_entity_id += 1;
        entity
    }

    pub fn add_position(&mut self, entity: Entity, pos: Position) {
        self.positions.insert(entity, pos);
    }

    pub fn add_velocity(&mut self, entity: Entity, vel: Velocity) {
        self.velocities.insert(entity, vel);
    }

    pub fn update(&mut self, dt: f32) {
        for (entity, vel) in self.velocities.iter() {
            if let Some(pos) = self.positions.get_mut(entity) {
                pos.x += vel.dx * dt;
                pos.y += vel.dy * dt;
            }
        }
    }
}

// Usage
fn main() {
    let mut world = World::new();
    
    let entity = world.create_entity();
    world.add_position(entity, Position { x: 0.0, y: 0.0 });
    world.add_velocity(entity, Velocity { dx: 1.0, dy: 1.0 });
    
    world.update(0.016); // 60 FPS
}
```

### Pattern 2: Archetype-Based Storage

Use archetypes for cache-friendly storage (like Bevy ECS).

```rust
use std::any::{Any, TypeId};
use std::collections::HashMap;

pub struct Archetype {
    entities: Vec<Entity>,
    components: HashMap<TypeId, Vec<Box<dyn Any>>>,
}

impl Archetype {
    pub fn new() -> Self {
        Archetype {
            entities: Vec::new(),
            components: HashMap::new(),
        }
    }

    pub fn add_entity<C: Any + 'static>(&mut self, entity: Entity, component: C) {
        self.entities.push(entity);
        self.components
            .entry(TypeId::of::<C>())
            .or_insert_with(Vec::new)
            .push(Box::new(component));
    }

    pub fn get_components<C: Any + 'static>(&self) -> Option<Vec<&C>> {
        self.components
            .get(&TypeId::of::<C>())
            .map(|components| {
                components
                    .iter()
                    .filter_map(|c| c.downcast_ref::<C>())
                    .collect()
            })
    }
}

// Advantages:
// - Cache-friendly: components of same type stored contiguously
// - Fast iteration: iterate only entities with specific components
// - Efficient queries: skip entities without required components
```

### Pattern 3: Query System

Efficiently query entities with specific components.

```rust
pub struct Query<'w> {
    world: &'w World,
}

impl<'w> Query<'w> {
    pub fn iter_positions_velocities(&self) -> impl Iterator<Item = (&Position, &Velocity)> {
        self.world
            .positions
            .iter()
            .zip(self.world.velocities.iter())
            .filter_map(|(pos, vel)| {
                match (pos, vel) {
                    (Some(p), Some(v)) => Some((p, v)),
                    _ => None,
                }
            })
    }
}

// Usage
let query = Query { world: &world };
for (pos, vel) in query.iter_positions_velocities() {
    println!("Position: ({}, {}), Velocity: ({}, {})", pos.x, pos.y, vel.dx, vel.dy);
}
```

### Pattern 4: System Scheduling

Execute systems in dependency order with parallelization.

```rust
pub trait System: Send + Sync {
    fn run(&mut self, world: &mut World);
}

pub struct PhysicsSystem;
impl System for PhysicsSystem {
    fn run(&mut self, world: &mut World) {
        // Update positions based on velocities
    }
}

pub struct CollisionSystem;
impl System for CollisionSystem {
    fn run(&mut self, world: &mut World) {
        // Detect and resolve collisions
    }
}

pub struct Scheduler {
    systems: Vec<Box<dyn System>>,
}

impl Scheduler {
    pub fn new() -> Self {
        Scheduler {
            systems: Vec::new(),
        }
    }

    pub fn add_system(&mut self, system: Box<dyn System>) {
        self.systems.push(system);
    }

    pub fn run(&mut self, world: &mut World) {
        for system in &mut self.systems {
            system.run(world);
        }
    }
}

// Usage
let mut scheduler = Scheduler::new();
scheduler.add_system(Box::new(PhysicsSystem));
scheduler.add_system(Box::new(CollisionSystem));
scheduler.run(&mut world);
```

### Pattern 5: Sparse Set Storage

Efficient storage for sparse components.

```rust
pub struct SparseSet<T> {
    dense: Vec<T>,
    sparse: Vec<Option<usize>>,
}

impl<T> SparseSet<T> {
    pub fn new() -> Self {
        SparseSet {
            dense: Vec::new(),
            sparse: Vec::new(),
        }
    }

    pub fn insert(&mut self, entity_id: usize, value: T) {
        // Expand sparse array if needed
        if entity_id >= self.sparse.len() {
            self.sparse.resize(entity_id + 1, None);
        }

        // Add to dense array
        let dense_index = self.dense.len();
        self.dense.push(value);
        self.sparse[entity_id] = Some(dense_index);
    }

    pub fn get(&self, entity_id: usize) -> Option<&T> {
        self.sparse
            .get(entity_id)
            .and_then(|idx| idx.and_then(|i| self.dense.get(i)))
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.dense.iter()
    }
}

// Advantages:
// - O(1) lookup by entity ID
// - Dense iteration (cache-friendly)
// - Efficient for sparse components
```

## Performance Optimization

### 1. Cache Locality

Store components contiguously for better cache performance.

```rust
// ✅ Cache-friendly: components stored together
pub struct World {
    positions: Vec<Position>,
    velocities: Vec<Velocity>,
}

// ❌ Cache-unfriendly: scattered memory access
pub struct World {
    entities: Vec<Entity>,
}

pub struct Entity {
    position: Position,
    velocity: Velocity,
    health: Health,
}
```

### 2. Batch Processing

Process multiple entities at once for better performance.

```rust
// ✅ Batch processing
pub fn update_physics(
    positions: &mut [Position],
    velocities: &[Velocity],
    dt: f32,
) {
    for (pos, vel) in positions.iter_mut().zip(velocities.iter()) {
        pos.x += vel.dx * dt;
        pos.y += vel.dy * dt;
    }
}

// ❌ Individual processing
pub fn update_physics(world: &mut World, dt: f32) {
    for entity in &world.entities {
        if let (Some(pos), Some(vel)) = (world.get_position(entity), world.get_velocity(entity)) {
            // Update individually
        }
    }
}
```

### 3. Parallel Execution

Use rayon for parallel system execution.

```rust
use rayon::prelude::*;

pub fn update_physics_parallel(
    positions: &mut [Position],
    velocities: &[Velocity],
    dt: f32,
) {
    positions
        .par_iter_mut()
        .zip(velocities.par_iter())
        .for_each(|(pos, vel)| {
            pos.x += vel.dx * dt;
            pos.y += vel.dy * dt;
        });
}
```

### 4. Component Filtering

Only process entities with required components.

```rust
// ✅ Efficient: only process entities with both components
pub fn update(world: &World) {
    for (pos, vel) in world.query_positions_velocities() {
        // Process
    }
}

// ❌ Inefficient: check every entity
pub fn update(world: &World) {
    for entity in &world.entities {
        if let (Some(pos), Some(vel)) = (world.get_position(entity), world.get_velocity(entity)) {
            // Process
        }
    }
}
```

## Best Practices

### 1. Keep Components Small

Components should be lightweight data containers.

```rust
// ✅ Small, focused components
#[derive(Clone, Copy)]
pub struct Position { pub x: f32, pub y: f32 }

#[derive(Clone, Copy)]
pub struct Velocity { pub dx: f32, pub dy: f32 }

// ❌ Large, unfocused components
pub struct Entity {
    position: Position,
    velocity: Velocity,
    health: Health,
    inventory: Vec<Item>,
    ai_state: AiState,
    // ... many more fields
}
```

### 2. Separate Data from Behavior

Systems operate on components, not entities.

```rust
// ✅ Separate data and behavior
pub struct Position { pub x: f32, pub y: f32 }

pub fn update_positions(positions: &mut [Position], velocities: &[Velocity], dt: f32) {
    // System operates on data
}

// ❌ Mixed data and behavior
pub struct Entity {
    position: Position,
    velocity: Velocity,
    
    pub fn update(&mut self, dt: f32) {
        // Behavior mixed with data
    }
}
```

### 3. Use Queries for Flexibility

Queries make it easy to find entities with specific components.

```rust
// ✅ Flexible queries
let moving_entities = world.query::<(&Position, &Velocity)>();
let damaged_entities = world.query::<(&Health, &Damage)>();

// ❌ Hardcoded iteration
for entity in &world.entities {
    if world.has_position(entity) && world.has_velocity(entity) {
        // Process
    }
}
```

### 4. Document Component Relationships

Make component dependencies explicit.

```rust
/// Position component
///
/// Represents the 2D position of an entity.
/// Often paired with Velocity for moving entities.
#[derive(Clone, Copy, Debug)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

/// Velocity component
///
/// Represents the velocity of an entity.
/// Requires Position component for meaningful use.
#[derive(Clone, Copy, Debug)]
pub struct Velocity {
    pub dx: f32,
    pub dy: f32,
}
```

## Common Pitfalls

### Pitfall 1: Large Components

Don't put too much data in a single component.

```rust
// ❌ Too large
pub struct GameEntity {
    position: Position,
    velocity: Velocity,
    health: Health,
    inventory: Vec<Item>,
    ai_state: AiState,
    animation_state: AnimationState,
}

// ✅ Focused components
pub struct Position { pub x: f32, pub y: f32 }
pub struct Velocity { pub dx: f32, pub dy: f32 }
pub struct Health { pub current: u32, pub max: u32 }
pub struct Inventory { pub items: Vec<Item> }
pub struct AiState { pub state: State }
pub struct AnimationState { pub frame: u32 }
```

### Pitfall 2: Tight Coupling Between Systems

Don't make systems depend on each other's implementation.

```rust
// ❌ Tightly coupled
pub fn physics_system(world: &mut World) {
    // Update positions
}

pub fn collision_system(world: &mut World) {
    // Depends on physics_system having run
}

// ✅ Loosely coupled
pub fn physics_system(positions: &mut [Position], velocities: &[Velocity]) {
    // Update positions
}

pub fn collision_system(positions: &[Position], colliders: &[Collider]) {
    // Independent of physics_system
}
```

### Pitfall 3: Inefficient Queries

Don't iterate all entities when you can query specific components.

```rust
// ❌ Inefficient
for entity in &world.entities {
    if let (Some(pos), Some(vel)) = (world.get_position(entity), world.get_velocity(entity)) {
        // Process
    }
}

// ✅ Efficient
for (pos, vel) in world.query::<(&Position, &Velocity)>() {
    // Process
}
```

### Pitfall 4: Ignoring Cache Locality

Don't scatter component data across memory.

```rust
// ❌ Poor cache locality
pub struct World {
    entities: Vec<Entity>,
}

pub struct Entity {
    position: Position,
    velocity: Velocity,
    health: Health,
}

// ✅ Good cache locality
pub struct World {
    positions: Vec<Position>,
    velocities: Vec<Velocity>,
    healths: Vec<Health>,
}
```

## Related Topics

- [Bevy ECS Documentation](https://docs.rs/bevy_ecs/)
- [Data-Oriented Design](../../knowledge-base/rust/memory-model/)
- [Performance Optimization](../../best-practices/rust/performance-optimization.md)

## Summary

ECS provides:

- **Performance**: Cache-friendly data layout, parallel execution
- **Flexibility**: Easy to add/remove components and systems
- **Scalability**: Handles thousands of entities efficiently
- **Maintainability**: Clear separation of data and behavior

Trade-offs:

- **Complexity**: More complex than OOP for simple cases
- **Learning Curve**: Different mental model than traditional OOP
- **Debugging**: Harder to trace execution flow

Use ECS when you need:

- High performance with many entities
- Flexible composition of behaviors
- Parallel system execution
- Cache-friendly data layout

