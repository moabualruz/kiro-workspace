# Rust ECS (Entity-Component-System) Demo

A comprehensive demonstration of Entity-Component-System architecture in Rust.

## Architecture

### Entities

Unique identifiers for game objects:

```rust
let player = world.create_entity();
let enemy = world.create_entity();
```

### Components

Data associated with entities:

```rust
pub struct Position { pub x: f32, pub y: f32 }
pub struct Velocity { pub dx: f32, pub dy: f32 }
pub struct Health { pub current: i32, pub max: i32 }
```

### Systems

Logic that operates on components:

```rust
pub struct MovementSystem;
impl MovementSystem {
    pub fn update(world: &mut World, delta_time: f32) {
        // Update positions based on velocities
    }
}
```

## Running the Demo

```bash
# Run the main program
cargo run

# Run tests
cargo test
```

## Key Concepts

### Data-Oriented Design

ECS separates data from behavior:

- **Data**: Components stored in dense arrays
- **Behavior**: Systems iterate over components

### Cache Efficiency

Dense component storage improves cache locality:

```rust
pub struct ComponentStorage<C: Component> {
    components: HashMap<EntityId, C>,
}
```

### Composition Over Inheritance

Entities are composed of components:

```rust
world.add_position(entity, Position { x: 0.0, y: 0.0 });
world.add_velocity(entity, Velocity { dx: 1.0, dy: 0.0 });
world.add_health(entity, Health { current: 100, max: 100 });
```

### System Execution

Systems process entities with specific components:

```rust
for (entity, velocity) in world.velocities.iter() {
    if let Some(pos) = world.get_position_mut(entity) {
        // Update position
    }
}
```

## Performance Considerations

### Memory Layout

- Components stored in HashMap for flexibility
- Can be optimized to dense arrays for better cache locality
- Minimal overhead per entity

### Execution

- Systems iterate over components
- No virtual dispatch overhead
- Efficient parallel execution possible

### Scalability

- Thousands of entities
- Hundreds of systems
- Efficient memory usage

## Optimization Patterns

### Spatial Partitioning

For collision detection:

```rust
pub struct SpatialGrid {
    cells: HashMap<(i32, i32), Vec<EntityId>>,
}
```

### Batch Processing

Process multiple entities efficiently:

```rust
for (entity, velocity) in world.velocities.iter() {
    // Process in batches
}
```

### Lazy Evaluation

Defer expensive computations:

```rust
pub struct DirtyFlag {
    pub dirty: bool,
}
```

## Testing

The project includes tests for:

```bash
cargo test
```

Tests verify:
- Entity creation works
- Components can be added
- Systems update correctly
- Multiple entities work together

## Further Reading

- [ECS Architecture](https://www.gamedev.net/tutorials/programming/general/understanding-component-entity-systems-r3013/)
- [Bevy ECS](https://bevyengine.org/)
- [Legion ECS](https://github.com/amethyst/legion)

## License

MIT
