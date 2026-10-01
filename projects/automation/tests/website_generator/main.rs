use workspace_tools::website_generator::*;

#[test]
fn test_default_website_generator_creation() {
    let generator = DefaultWebsiteGenerator::new();
    // Just verify it can be created
    let _ = generator;
}
