// Workspace Tools Rust SDK Example: Code Generation
// This example demonstrates how to generate code using the Rust SDK

use workspace_tools::infrastructure::generation::CodeGenerator;
use workspace_tools::core::workspace::Workspace;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize the workspace and code generator
    let workspace = Workspace::new("my-workspace")?;
    let project = workspace.get_project("my-api")?;
    let generator = CodeGenerator::new();

    // Example 1: Generate code from templates
    println!("Example 1: Generate code from templates");
    let context = std::collections::HashMap::new();
    let code = generator.generate("template", &context).await?;

    println!("✓ Code generated");
    println!("  Generated code length: {} bytes", code.len());
    println!();

    // Example 2: Generate code with custom context
    println!("Example 2: Generate code with custom context");
    let mut context = std::collections::HashMap::new();
    context.insert("entity_name".to_string(), "User".to_string());
    context.insert("fields".to_string(), "id, name, email".to_string());
    
    let code = generator.generate("entity_template", &context).await?;

    println!("✓ Code generated with context");
    println!("  Generated code length: {} bytes", code.len());
    println!();

    // Example 3: Generate code for multiple entities
    println!("Example 3: Generate code for multiple entities");
    let entities = project.list_entities()?;

    for entity in entities {
        let mut context = std::collections::HashMap::new();
        context.insert("entity_name".to_string(), entity.name().to_string());
        
        match generator.generate("entity_template", &context).await {
            Ok(code) => {
                println!("✓ Code generated for entity: {}", entity.name());
                println!("  Generated code length: {} bytes", code.len());
            }
            Err(e) => {
                eprintln!("✗ Failed to generate code for entity {}: {}", entity.name(), e);
            }
        }
    }
    println!();

    // Example 4: Generate and validate code
    println!("Example 4: Generate and validate code");
    let context = std::collections::HashMap::new();
    let code = generator.generate("template", &context).await?;

    println!("✓ Code generated");
    println!("  Generated code length: {} bytes", code.len());
    println!();

    Ok(())
}

// Additional helper functions

/// Generate code with error handling
async fn generate_code_with_error_handling(generator: &CodeGenerator) -> Result<()> {
    let context = std::collections::HashMap::new();

    match generator.generate("template", &context).await {
        Ok(code) => {
            println!("✓ Code generated");
            println!("  Generated code length: {} bytes", code.len());
            Ok(())
        }
        Err(e) => {
            eprintln!("✗ Failed to generate code: {}", e);
            Err(e)
        }
    }
}

/// Generate code for multiple templates
async fn generate_code_for_multiple_templates(generator: &CodeGenerator) -> Result<()> {
    let templates = vec!["template1", "template2", "template3"];
    let context = std::collections::HashMap::new();

    for template in templates {
        match generator.generate(template, &context).await {
            Ok(code) => {
                println!("✓ Code generated for template: {}", template);
                println!("  Generated code length: {} bytes", code.len());
            }
            Err(e) => {
                eprintln!("✗ Failed to generate code for template {}: {}", template, e);
            }
        }
    }

    Ok(())
}

/// Complete generation workflow
async fn complete_generation_workflow(generator: &CodeGenerator) -> Result<()> {
    // Step 1: Generate code
    println!("Step 1: Generating code...");
    let context = std::collections::HashMap::new();
    let code = generator.generate("template", &context).await?;
    println!("✓ Code generated");
    println!("  Generated code length: {} bytes", code.len());

    // Step 2: Validate generated code
    println!("\nStep 2: Validating code...");
    if code.is_empty() {
        return Err(anyhow::anyhow!("Generated code is empty"));
    }
    println!("✓ Validation complete");

    println!("\n✓ Generation workflow complete!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_generate_code() -> Result<()> {
        let generator = CodeGenerator::new();
        let context = std::collections::HashMap::new();
        let code = generator.generate("template", &context).await?;

        assert!(!code.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn test_generate_code_with_context() -> Result<()> {
        let generator = CodeGenerator::new();
        let mut context = std::collections::HashMap::new();
        context.insert("entity_name".to_string(), "User".to_string());
        
        let code = generator.generate("entity_template", &context).await?;

        assert!(!code.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn test_generate_multiple_templates() -> Result<()> {
        let generator = CodeGenerator::new();
        let context = std::collections::HashMap::new();
        
        let code1 = generator.generate("template1", &context).await?;
        let code2 = generator.generate("template2", &context).await?;

        assert!(!code1.is_empty());
        assert!(!code2.is_empty());
        Ok(())
    }
}
