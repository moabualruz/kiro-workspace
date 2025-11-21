//! Entity-Component-System (ECS) Demo
//!
//! This library demonstrates ECS architecture in Rust.
//! ECS separates data (components) from behavior (systems).

use std::collections::HashMap;

/// Entity ID
pub type EntityId = u64;

/// Component trait
pub trait Component: Send + Sync + 'static {}

/// Position component
#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Component for Position {}

/// Velocity component
#[derive(Debug, Clone, Copy)]
pub struct Velocity {
    pub dx: f32,
    pub dy: f32,
}

impl Component for Velocity {}

/// Health component
#[derive(Debug, Clone, Copy)]
pub struct Health {
    pub current: i32,
    pub max: i32,
}

impl Component for Health {}

/// Damage component
#[derive(Debug, Clone, Copy)]
pub struct Damage {
    pub amount: i32,
}

impl Component for Damage {}

/// Component storage
pub struct ComponentStorage<C: Component> {
    components: HashMap<EntityId, C>,
}

impl<C: Component> ComponentStorage<C> {
    pub fn new() -> Self {
        Self {
            components: HashMap::new(),
        }
    }

    pub fn insert(&mut self, entity: EntityId, component: C) {
        self.components.insert(entity, component);
    }

    pub fn get(&self, entity: EntityId) -> Option<&C> {
        self.components.get(&entity)
    }

    pub fn get_mut(&mut self, entity: EntityId) -> Option<&mut C> {
        self.components.get_mut(&entity)
    }

    pub fn remove(&mut self, entity: EntityId) -> Option<C> {
        self.components.remove(&entity)
    }

    pub fn iter(&self) -> impl Iterator<Item = (EntityId, &C)> {
        self.components.iter().map(|(k, v)| (*k, v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (EntityId, &mut C)> {
        self.components.iter_mut().map(|(k, v)| (*k, v))
    }
}

impl<C: Component> Default for ComponentStorage<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// World containing all entities and components
pub struct World {
    next_entity_id: EntityId,
    positions: ComponentStorage<Position>,
    velocities: ComponentStorage<Velocity>,
    healths: ComponentStorage<Health>,
    damages: ComponentStorage<Damage>,
}

impl World {
    pub fn new() -> Self {
        Self {
            next_entity_id: 1,
            positions: ComponentStorage::new(),
            velocities: ComponentStorage::new(),
            healths: ComponentStorage::new(),
            damages: ComponentStorage::new(),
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

    pub fn add_health(&mut self, entity: EntityId, health: Health) {
        self.healths.insert(entity, health);
    }

    pub fn add_damage(&mut self, entity: EntityId, damage: Damage) {
        self.damages.insert(entity, damage);
    }

    pub fn get_position(&self, entity: EntityId) -> Option<&Position> {
        self.positions.get(entity)
    }

    pub fn get_position_mut(&mut self, entity: EntityId) -> Option<&mut Position> {
        self.positions.get_mut(entity)
    }

    pub fn get_health(&self, entity: EntityId) -> Option<&Health> {
        self.healths.get(entity)
    }

    pub fn get_health_mut(&mut self, entity: EntityId) -> Option<&mut Health> {
        self.healths.get_mut(entity)
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// Systems that operate on components

pub struct MovementSystem;

impl MovementSystem {
    pub fn update(world: &mut World, delta_time: f32) {
        let velocities: Vec<(EntityId, Velocity)> = world
            .velocities
            .iter()
            .map(|(e, v)| (e, *v))
            .collect();

        for (entity, velocity) in velocities {
            if let Some(pos) = world.get_position_mut(entity) {
                pos.x += velocity.dx * delta_time;
                pos.y += velocity.dy * delta_time;
            }
        }
    }
}

pub struct DamageSystem;

impl DamageSystem {
    pub fn update(world: &mut World) {
        let damages: Vec<(EntityId, Damage)> = world
            .damages
            .iter()
            .map(|(e, d)| (e, *d))
            .collect();

        for (entity, damage) in damages {
            if let Some(health) = world.get_health_mut(entity) {
                health.current = (health.current - damage.amount).max(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_creation() {
        let mut world = World::new();
        let entity1 = world.create_entity();
        let entity2 = world.create_entity();
        assert_ne!(entity1, entity2);
    }

    #[test]
    fn test_add_components() {
        let mut world = World::new();
        let entity = world.create_entity();

        world.add_position(entity, Position { x: 0.0, y: 0.0 });
        world.add_velocity(entity, Velocity { dx: 1.0, dy: 1.0 });

        assert!(world.get_position(entity).is_some());
    }

    #[test]
    fn test_movement_system() {
        let mut world = World::new();
        let entity = world.create_entity();

        world.add_position(entity, Position { x: 0.0, y: 0.0 });
        world.add_velocity(entity, Velocity { dx: 10.0, dy: 20.0 });

        MovementSystem::update(&mut world, 1.0);

        let pos = world.get_position(entity).unwrap();
        assert_eq!(pos.x, 10.0);
        assert_eq!(pos.y, 20.0);
    }

    #[test]
    fn test_damage_system() {
        let mut world = World::new();
        let entity = world.create_entity();

        world.add_health(entity, Health { current: 100, max: 100 });
        world.add_damage(entity, Damage { amount: 30 });

        DamageSystem::update(&mut world);

        let health = world.get_health(entity).unwrap();
        assert_eq!(health.current, 70);
    }
}
