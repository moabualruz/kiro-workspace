use crate::plugin::{Plugin, PluginContext};
use crate::tool::{Tool, tool};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct MyToolArgs {
    #[validate(length(min = 1))]
    pub foo: String,
}

pub async fn example_plugin(ctx: PluginContext) -> Result<HashMap<String, Box<dyn Tool>>, Box<dyn std::error::Error + Send + Sync>> {
    let my_tool = tool(
        "This is a custom tool",
        |args: MyToolArgs| async move {
            Ok(format!("Hello {}!", args.foo))
        },
    );

    let mut tools = HashMap::new();
    tools.insert("mytool".to_string(), Box::new(my_tool) as Box<dyn Tool>);

    Ok(tools)
}
