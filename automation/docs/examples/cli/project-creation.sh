#!/bin/bash

# AutoHelper CLI Example: Project Creation
# This example demonstrates how to create a new project using the CLI

set -e

echo "=== AutoHelper Project Creation Example ==="
echo ""

# Example 1: Create a basic Rust/Axum project
echo "Example 1: Create a basic Rust/Axum project"
echo "Command: wst scaffold --name my-api --technology rust-axum"
echo ""
echo "Expected output:"
echo "  ✓ Project created: my-api"
echo "  ✓ Metadata initialized"
echo "  ✓ Specifications generated"
echo "  ✓ Ready for review"
echo ""
echo "To run this example:"
echo "  wst scaffold --name my-api --technology rust-axum"
echo ""

# Example 2: Create a TypeScript/NestJS project with custom location
echo "Example 2: Create a TypeScript/NestJS project with custom location"
echo "Command: wst scaffold --name web-app --technology typescript-nestjs --location projects/product-1/"
echo ""
echo "Expected output:"
echo "  ✓ Project created: web-app"
echo "  ✓ Location: projects/product-1/web-app"
echo "  ✓ Metadata initialized"
echo "  ✓ Specifications generated"
echo ""
echo "To run this example:"
echo "  wst scaffold --name web-app --technology typescript-nestjs --location projects/product-1/"
echo ""

# Example 3: Create a project without installing dependencies
echo "Example 3: Create a project without installing dependencies"
echo "Command: wst scaffold --name my-project --technology python-fastapi --skip-deps"
echo ""
echo "Expected output:"
echo "  ✓ Project created: my-project"
echo "  ✓ Skipped dependency installation"
echo "  ✓ Metadata initialized"
echo ""
echo "To run this example:"
echo "  wst scaffold --name my-project --technology python-fastapi --skip-deps"
echo ""

# Example 4: Create a project and skip initial tests
echo "Example 4: Create a project and skip initial tests"
echo "Command: wst scaffold --name my-project --technology go-gin --skip-tests"
echo ""
echo "Expected output:"
echo "  ✓ Project created: my-project"
echo "  ✓ Skipped initial tests"
echo "  ✓ Metadata initialized"
echo ""
echo "To run this example:"
echo "  wst scaffold --name my-project --technology go-gin --skip-tests"
echo ""

# Example 5: Interactive project creation
echo "Example 5: Interactive project creation"
echo "Command: wst scaffold"
echo ""
echo "Expected prompts:"
echo "  ? Project name: my-api"
echo "  ? Technology: (rust-axum / typescript-nestjs / python-fastapi / go-gin / ...)"
echo "  ? Location: (default: projects/)"
echo "  ? Skip dependencies? (y/n)"
echo "  ? Skip tests? (y/n)"
echo ""
echo "To run this example:"
echo "  wst scaffold"
echo ""

# Example 6: Create a project with all options
echo "Example 6: Create a project with all options"
echo "Command: wst scaffold --name enterprise-api --technology kotlin-spring-boot --location projects/enterprise/ --skip-deps --skip-tests"
echo ""
echo "Expected output:"
echo "  ✓ Project created: enterprise-api"
echo "  ✓ Location: projects/enterprise/enterprise-api"
echo "  ✓ Skipped dependency installation"
echo "  ✓ Skipped initial tests"
echo "  ✓ Metadata initialized"
echo ""
echo "To run this example:"
echo "  wst scaffold --name enterprise-api --technology kotlin-spring-boot --location projects/enterprise/ --skip-deps --skip-tests"
echo ""

echo "=== Next Steps ==="
echo ""
echo "After creating a project, you can:"
echo "  1. Add entities: wst entity add <project-name>"
echo "  2. Generate code: wst generate-code <project-name>"
echo "  3. Review specifications: wst spec review <project-name>"
echo "  4. Run tests: wst test --filter <project-name>"
echo ""

