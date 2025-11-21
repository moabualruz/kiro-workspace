use rust_plugin_loader_demo::{
    PluginRegistry, ReversePlugin, UppercasePlugin, WordCountPlugin,
};

fn main() {
    println!("=== Plugin Architecture Demo ===\n");

    let mut registry = PluginRegistry::new();

    // Register plugins
    println!("Registering plugins...");
    registry
        .register(Box::new(UppercasePlugin))
        .expect("Failed to register uppercase plugin");
    registry
        .register(Box::new(ReversePlugin))
        .expect("Failed to register reverse plugin");
    registry
        .register(Box::new(WordCountPlugin))
        .expect("Failed to register word-count plugin");

    println!("Registered {} plugins\n", registry.plugin_count());

    // List plugins
    println!("Available plugins:");
    for (name, version) in registry.list_plugins() {
        println!("  - {} (v{})", name, version);
    }
    println!();

    // Execute plugins
    let test_input = "hello world";
    println!("Test input: \"{}\"\n", test_input);

    println!("Executing plugins:");
    match registry.execute("uppercase", test_input) {
        Ok(result) => println!("  uppercase: {}", result),
        Err(e) => println!("  uppercase error: {}", e),
    }

    match registry.execute("reverse", test_input) {
        Ok(result) => println!("  reverse: {}", result),
        Err(e) => println!("  reverse error: {}", e),
    }

    match registry.execute("word-count", test_input) {
        Ok(result) => println!("  word-count: {}", result),
        Err(e) => println!("  word-count error: {}", e),
    }

    // Unregister a plugin
    println!("\nUnregistering 'reverse' plugin...");
    registry
        .unregister("reverse")
        .expect("Failed to unregister plugin");
    println!("Remaining plugins: {}\n", registry.plugin_count());

    println!("=== Demo Complete ===");
}
