pub mod server;
pub mod tool_definitions;
pub mod tools;
pub mod validation;

// Re-export tool definition types

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::mcp::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
