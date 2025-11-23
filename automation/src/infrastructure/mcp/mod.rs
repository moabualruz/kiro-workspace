pub mod server;
pub mod tool_definitions;
pub mod tools;
pub mod validation;

// Re-export tool definition types
pub use tool_definitions::ToolDefinition;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::mcp::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Tool definition types
        ToolDefinition,
    };
}
