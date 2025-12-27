//! Generate command - Generate OpenAPI specs with code samples
//!
//! Translated from: packages/opencode/src/cli/cmd/generate.ts

// use crate::server::server::Server;

pub async fn generate_command() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // let mut specs = Server::openapi().await?;

    // if let Some(paths) = specs.get_mut("paths") {
    //     if let Some(paths_obj) = paths.as_object_mut() {
    //         for path_value in paths_obj.values_mut() {
    //             if let Some(path_obj) = path_value.as_object_mut() {
    //                 for method in &["get", "post", "put", "delete", "patch"] {
    //                     if let Some(operation) = path_obj.get_mut(method) {
    //                         if let Some(op_obj) = operation.as_object_mut() {
    //                             if let Some(operation_id) = op_obj.get("operationId") {
    //                                 if let Some(op_id_str) = operation_id.as_str() {
    //                                     let code_sample = serde_json::json!([{
    //                                         "lang": "js",
    //                                         "source": format!("import {{ createOpencodeClient }} from \"@opencode-ai/sdk\"\n\nconst client = createOpencodeClient()\nawait client.{}( {{\n  ...\n}})", op_id_str)
    //                                     }]);
    //                                     op_obj.insert("x-codeSamples".to_string(), code_sample);
    //                                 }
    //                             }
    //                         }
    //                     }
    //                 }
    //             }
    //         }
    //     }
    // }

    // let json = serde_json::to_string_pretty(&specs)?;
    // println!("{}", json);

    Ok(())
}

// Command definition would go here
// pub const GENERATE_COMMAND: CommandDefinition = cmd! {
//     command: "generate",
//     handler: |_| generate_command()
// };