use anyhow::Result;
use std::collections::HashMap;

/// Entity ID
type EntityId = u64;

/// Component trait
pub trait Component: Send + Sync {}

/// Position component
#[derive(Debug, Clone)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Component for Position {}

/// Velocity component
#[derive(Debug, Clone)]
pub struct Velocity {
    pub dx: f32,
    pub dy: f32,
}

impl Component for Velocity {}

/// Component storage
pub struct ComponentStorage<T: Component> {
    components: HashMap<EntityId, T>,
}

impl<T: Component> ComponentStorage<T> {
    pub fn new() -> Self {
        ComponentStorage {
            components: HashMap::new(),
        }
    }

    pub fn insert(&mut self, entity: EntityId, component: T) {
        self.components.insert(entity, component);
    }

    pub fn get(&self, entity: EntityId) -> Option<&T> {
        self.components.get(&entity)
    }

    pub fn get_mut(&mut self, entity: EntityId) -> Option<&mut T> {
        self.components.get_mut(&entity)
    }

    pub fn iter(&self) -> impl Iterator<Item = (EntityId, &T)> {
        self.components.iter().map(|(k, v)| (*k, v))
    }
}

impl<T: Component> Default for ComponentStorage<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// World containing all entities and components
pub struct World {
    next_entity_id: EntityId,
    positions: ComponentStorage<Position>,
    velocities: ComponentStorage<Velocity>,
}

impl World {
    pub fn new() -> Self {
        World {
            next_entity_id: 0,
            positions: ComponentStorage::new(),
            velocities: ComponentStorage::new(),
        }
    }

    pub fn create_entity(&mut self) -> EntityId {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        id
    }

    pub fn add_position(&mut self, entity: EntityId, pos: Position) {
        self.positions.insert(entity, pos);
    }

    pub fn add_velocity(&mut self, entity: EntityId, vel: Velocity) {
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

    pub fn get_position(&self, entity: EntityId) -> Option<&Position> {
        self.positions.get(entity)
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> Result<()> {
    let mut world = World::new();

    // Create entities
    let entity1 = world.create_entity();
    world.add_position(entity1, Position { x: 0.0, y: 0.0 });
    world.add_velocity(entity1, Velocity { dx: 1.0, dy: 0.0 });

    let entity2 = world.create_entity();
    world.add_position(entity2, Position { x: 10.0, y: 10.0 });
    world.add_velocity(entity2, Velocity { dx: 0.0, dy: 1.0 });

    // Update world
    world.update(1.0);

    // Print positions
    if let Some(pos) = world.get_position(entity1) {
        println!("Entity 1 position: ({}, {})", pos.x, pos.y);
    }

    if let Some(pos) = world.get_position(entity2) {
        println!("Entity 2 position: ({}, {})", pos.x, pos.y);
    }

    Ok(())
}
