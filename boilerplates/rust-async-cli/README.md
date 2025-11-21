# Async CLI Boilerplate

An async CLI application demonstrating concurrent task execution with tokio.

## Features

- Async/await with tokio
- Concurrent task spawning
- Error handling in async context
- Graceful shutdown

## Building

```bash
cargo build --release
```

## Running

```bash
# Default (3 tasks)
cargo run

# Custom number of tasks
cargo run -- --tasks 5 --verbose
```

## Key Patterns

1. **Tokio Runtime**: #[tokio::main] macro
2. **Task Spawning**: tokio::spawn for concurrent execution
3. **Async Functions**: async/await syntax
4. **Error Handling**: Result propagation in async code

## Next Steps

- Add timeout handling
- Implement cancellation
- Add progress tracking
- Add result aggregation
