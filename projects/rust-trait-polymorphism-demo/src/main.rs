use rust_trait_polymorphism_demo::{
    BubbleSort, ConsoleLogger, DataProcessor, DoubleProcessor, FileLogger, Logger,
    QuickSort, ReverseProcessor, Sorter, UppercaseProcessor,
};

fn main() {
    println!("=== Trait-Based Polymorphism Demo ===\n");

    // Example 1: Generic trait implementations
    println!("1. Generic Logger (Compile-time Polymorphism):");
    let console = ConsoleLogger;
    log_message(&console, "Hello from generic console logger");

    let file = FileLogger::new("app.log");
    log_message(&file, "Hello from generic file logger");

    // Example 2: Trait objects
    println!("\n2. Trait Objects (Runtime Polymorphism):");
    let loggers: Vec<Box<dyn Logger>> = vec![
        Box::new(ConsoleLogger),
        Box::new(FileLogger::new("runtime.log")),
    ];

    for (i, logger) in loggers.iter().enumerate() {
        logger.log(&format!("Message from logger {}", i));
    }

    // Example 3: Associated types
    println!("\n3. Associated Types:");
    let upper = UppercaseProcessor;
    let result = upper.process("hello world".to_string());
    println!("Uppercase: {} -> {}", "hello world", result);

    let reverse = ReverseProcessor;
    let result = reverse.process("hello world".to_string());
    println!("Reversed: {} -> {}", "hello world", result);

    let double = DoubleProcessor;
    let result = double.process(21);
    println!("Doubled: {} -> {}", 21, result);

    // Example 4: Strategy pattern
    println!("\n4. Strategy Pattern:");
    let data = vec![64, 34, 25, 12, 22, 11, 90];
    println!("Original: {:?}", data);

    let bubble_sorter = Sorter::new(BubbleSort);
    let mut bubble_data = data.clone();
    bubble_sorter.sort(&mut bubble_data);
    println!("Bubble sorted: {:?}", bubble_data);

    let quick_sorter = Sorter::new(QuickSort);
    let mut quick_data = data.clone();
    quick_sorter.sort(&mut quick_data);
    println!("Quick sorted: {:?}", quick_data);

    println!("\n=== Demo Complete ===");
}

/// Generic function demonstrating compile-time polymorphism
fn log_message<L: Logger>(logger: &L, message: &str) {
    logger.log(message);
}
