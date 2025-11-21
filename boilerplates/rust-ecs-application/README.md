# ECS Application Boilerplate

An Entity-Component-System application demonstrating data-oriented design.

## Features

- Entity creation and management
- Component storage and retrieval
- System updates
- Type-safe component access

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run
```

## Key Patterns

1. **Entities**: Unique identifiers for game objects
2. **Components**: Data containers for entity properties
3. **Systems**: Logic that operates on components
4. **Storage**: Efficient component lookup

## Next Steps

- Add more systems (rendering, physics, etc.)
- Implement parallel system execution
- Add component queries
- Add event system integration
