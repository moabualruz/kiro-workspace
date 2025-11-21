use rust_library::Processor;

fn main() -> rust_library::Result<()> {
    // Create a processor
    let processor = Processor::new();

    // Process a single input
    let result = processor.process("hello world")?;
    println!("Result: {}", result);

    // Process multiple inputs
    let results = processor.process_batch(&["foo", "bar", "baz"])?;
    println!("Batch results: {:?}", results);

    // Create a processor with custom config
    let lowercase_processor = Processor::with_config(false);
    let result = lowercase_processor.process("HELLO")?;
    println!("Lowercase result: {}", result);

    Ok(())
}
