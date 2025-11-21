use rust_ecs_demo::{Damage, DamageSystem, Health, MovementSystem, Position, Velocity, World};

fn main() {
    println!("=== ECS Architecture Demo ===\n");

    let mut world = World::new();

    // Create entities
    println!("Creating entities...");
    let player = world.create_entity();
    let enemy = world.create_entity();

    // Add components to player
    world.add_position(player, Position { x: 0.0, y: 0.0 });
    world.add_velocity(player, Velocity { dx: 5.0, dy: 0.0 });
    world.add_health(player, Health { current: 100, max: 100 });

    // Add components to enemy
    world.add_position(enemy, Position { x: 100.0, y: 100.0 });
    world.add_velocity(enemy, Velocity { dx: -2.0, dy: 0.0 });
    world.add_health(enemy, Health { current: 50, max: 50 });
    world.add_damage(enemy, Damage { amount: 10 });

    println!("Created player (entity {}) and enemy (entity {})\n", player, enemy);

    // Simulate movement
    println!("Simulating movement (5 frames):");
    for frame in 1..=5 {
        MovementSystem::update(&mut world, 1.0);

        let player_pos = world.get_position(player).unwrap();
        let enemy_pos = world.get_position(enemy).unwrap();

        println!(
            "  Frame {}: Player at ({:.1}, {:.1}), Enemy at ({:.1}, {:.1})",
            frame, player_pos.x, player_pos.y, enemy_pos.x, enemy_pos.y
        );
    }

    // Simulate damage
    println!("\nSimulating damage:");
    let player_health = world.get_health(player).unwrap();
    println!("  Player health before: {}/{}", player_health.current, player_health.max);

    DamageSystem::update(&mut world);

    let player_health = world.get_health(player).unwrap();
    println!("  Player health after: {}/{}", player_health.current, player_health.max);

    let enemy_health = world.get_health(enemy).unwrap();
    println!("  Enemy health: {}/{}", enemy_health.current, enemy_health.max);

    println!("\n=== Demo Complete ===");
}
