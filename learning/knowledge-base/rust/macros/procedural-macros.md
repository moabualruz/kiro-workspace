# Procedural Macros

## Overview

Procedural macros are more powerful than declarative macros. They operate on token streams and can generate arbitrary code. This document explains how to write procedural macros.

## Key Concepts

- **Procedural Macro**: A macro that operates on token streams
- **TokenStream**: The input and output of procedural macros
- **Derive Macro**: A special procedural macro for deriving traits
- **Attribute Macro**: A macro that modifies items
- **Function-Like Macro**: A macro that looks like a function call

## Types of Procedural Macros

### Derive Macros

Generate trait implementations:

```rust
#[derive(MyDerive)]
struct MyStruct {
    field: String,
}
```

### Attribute Macros

Modify items:

```rust
#[my_attribute]
fn my_function() {}
```

### Function-Like Macros

Look like function calls:

```rust
my_macro!(input);
```

## Creating Procedural Macros

### Project Setup

Create a procedural macro crate:

```toml
[package]
name = "my_macros"
version = "0.1.0"
edition = "2021"

[lib]
proc-macro = true

[dependencies]
proc-macro2 = "1.0"
quote = "1.0"
syn = "2.0"
```

### Basic Derive Macro

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(MyDerive)]
pub fn my_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    
    let expanded = quote! {
        impl MyTrait for #name {
            fn my_method(&self) {
                println!("MyTrait for {}", stringify!(#name));
            }
        }
    };
    
    TokenStream::from(expanded)
}
```

## Common Patterns

### Debug Derive

Generate Debug implementation:

```rust
#[proc_macro_derive(Debug)]
pub fn derive_debug(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    
    let expanded = quote! {
        impl std::fmt::Debug for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "{}", stringify!(#name))
            }
        }
    };
    
    TokenStream::from(expanded)
}
```

### Builder Macro

Generate builder methods:

```rust
#[proc_macro_derive(Builder)]
pub fn derive_builder(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let builder_name = quote::format_ident!("{}Builder", name);
    
    let expanded = quote! {
        pub struct #builder_name {
            // Builder fields
        }
        
        impl #builder_name {
            pub fn build(self) -> #name {
                // Build implementation
                todo!()
            }
        }
    };
    
    TokenStream::from(expanded)
}
```

## Best Practices

1. **Keep macros simple** - Complex macros are hard to debug
2. **Use syn for parsing** - Don't parse token streams manually
3. **Use quote for generation** - Easier than manual token construction
4. **Test thoroughly** - Macros can be tricky
5. **Document well** - Explain what the macro does
6. **Use cargo expand** - Debug macro expansion

## Related Topics

- [Declarative Macros](./declarative-macros.md) - Pattern-matching macros
- [Derive Macros](./derive-macros.md) - Custom derive implementations
- [Macro Patterns](./macro-patterns.md) - Common macro patterns
