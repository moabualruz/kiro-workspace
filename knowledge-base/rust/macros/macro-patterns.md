# Macro Patterns

## Overview

This document covers common patterns and idioms for writing macros in Rust.

## Key Concepts

- **Builder Macros**: Generating builder code
- **DSL Macros**: Creating domain-specific languages
- **Repetition Macros**: Handling repeated patterns
- **Conditional Macros**: Generating code conditionally

## Common Patterns

### Builder Pattern

Generate builder code:

```rust
macro_rules! builder {
    ($name:ident { $($field:ident: $ty:ty),* }) => {
        pub struct $name {
            $($field: $ty),*
        }
        
        impl $name {
            pub fn new() -> Self {
                $name {
                    $($field: Default::default()),*
                }
            }
        }
    };
}

builder!(Point { x: i32, y: i32 });
```

### DSL Pattern

Create domain-specific languages:

```rust
macro_rules! html {
    (div { $($content:tt)* }) => {
        format!("<div>{}</div>", html!($($content)*))
    };
    (p { $text:expr }) => {
        format!("<p>{}</p>", $text)
    };
}

let page = html!(div { p { "Hello" } });
```

### Repetition Pattern

Handle repeated patterns:

```rust
macro_rules! vec_macro {
    ($($x:expr),*) => {
        {
            let mut v = Vec::new();
            $(v.push($x);)*
            v
        }
    };
}

let v = vec_macro!(1, 2, 3);
```

## Best Practices

1. **Keep macros simple** - Complex macros are hard to understand
2. **Document macros** - Explain what they do
3. **Test macros** - Ensure they work correctly
4. **Use cargo expand** - Debug macro expansion
5. **Avoid side effects** - Macros should be predictable

## Related Topics

- [Declarative Macros](./declarative-macros.md) - Pattern-matching macros
- [Procedural Macros](./procedural-macros.md) - More powerful macros
- [Derive Macros](./derive-macros.md) - Custom derive implementations
