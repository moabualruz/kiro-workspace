# Usage Examples

## Basic Examples

### 1. Scaffold a New TypeScript API

```bash
# Interactive mode
wst scaffold

# Select: typescript-nestjs
# Enter name: my-api
# Select: projects/my-api/

# Non-interactive mode
wst scaffold \
  --name my-api \
  --technology typescript-nestjs \
  --location projects/my-api
```

### 2. Generate an Entity

```bash
# Interactive mode
wst generate

# Select: domain/entity
# Select: TypeScript
# Enter name: User

# Non-interactive mode
wst generate \
  --template domain/entity \
  --language TypeScript \
  --name User \
  --output projects/my-api/src/domain/entities/user.entity.ts
```

### 3. Run Tests for All Projects

```bash
# Run all tests
wst test

# Run tests for specific project
wst test --filter my-api

# Run with verbose output
wst test --verbose

# Stop on first failure
wst test --stop-on-failure
```

### 4. Lint and Fix Code

```bash
# Lint all projects
wst lint

# Auto-fix issues
wst lint --fix

# Lint specific project with auto-fix
wst lint --filter my-api --fix
```

### 5. Validate Schemas

```bash
# Validate all schemas
wst validate-schemas

# Validate specific path
wst validate-schemas --path shared/product-1/schemas

# Check for breaking changes
wst validate-schemas --check-breaking
```

## Advanced Examples

### Multi-Project Workflow

```bash
# 1. Create a product with multiple projects
wst scaffold --name backend --technology typescript-nestjs --location projects/my-product/backend
wst scaffold --name frontend --technology react-vite --location projects/my-product/frontend
wst scaffold --name mobile --technology flutter --location projects/my-product/mobile

# 2. Generate shared entities
wst generate --template domain/entity --language TypeScript --name User --output projects/my-product/backend/src/domain/entities/user.entity.ts
wst generate --template domain/entity --language Dart --name User --output projects/my-product/mobile/lib/domain/entities/user.dart

# 3. Run tests for the entire product
wst test --filter my-product

# 4. Lint all projects in the product
wst lint --filter my-product --fix
```

### CI/CD Pipeline

```bash
#!/bin/bash
# ci-test.sh

set -e

echo "Running workspace validation..."

# Run tests
wst test --stop-on-failure

# Run linters
wst lint --stop-on-failure

# Validate schemas
wst validate-schemas

echo "All checks passed!"
```

### Pre-commit Hook

```bash
#!/bin/bash
# .git/hooks/pre-commit

# Get list of changed projects
CHANGED_PROJECTS=$(git diff --cached --name-only | grep "^projects/" | cut -d'/' -f2 | sort -u)

if [ -z "$CHANGED_PROJECTS" ]; then
  echo "No project changes detected"
  exit 0
fi

echo "Running checks on changed projects..."

for project in $CHANGED_PROJECTS; do
  echo "Checking $project..."
  
  # Run tests
  wst test --filter "$project" || exit 1
  
  # Run linter with auto-fix
  wst lint --filter "$project" --fix || exit 1
done

echo "All checks passed!"
```

### Batch Operations

```bash
# Test all API projects
wst test --filter api

# Lint all backend projects
wst lint --filter backend --fix

# Test all projects with verbose output
wst test --verbose 2>&1 | tee test-output.log
```

## Real-World Scenarios

### Scenario 1: Starting a New Microservice

```bash
# 1. Scaffold the service
wst scaffold --name user-service --technology typescript-nestjs

# 2. Generate domain entities
wst generate --template domain/entity --language TypeScript --name User
wst generate --template domain/entity --language TypeScript --name Profile

# 3. Generate use cases
wst generate --template application/use-case --language TypeScript --name CreateUser
wst generate --template application/use-case --language TypeScript --name GetUser

# 4. Generate controllers
wst generate --template infrastructure/controller --language TypeScript --name UserController

# 5. Run initial tests
wst test --filter user-service

# 6. Lint and fix
wst lint --filter user-service --fix
```

### Scenario 2: Adding a New Feature to Existing Project

```bash
# 1. Generate new entity
wst generate \
  --template domain/entity \
  --language TypeScript \
  --name Order \
  --output projects/my-api/src/domain/entities/order.entity.ts

# 2. Generate repository
wst generate \
  --template infrastructure/repository \
  --language TypeScript \
  --name OrderRepository \
  --output projects/my-api/src/infrastructure/repositories/order.repository.ts

# 3. Generate use case
wst generate \
  --template application/use-case \
  --language TypeScript \
  --name CreateOrder \
  --output projects/my-api/src/application/use-cases/create-order.use-case.ts

# 4. Run tests
wst test --filter my-api

# 5. Lint
wst lint --filter my-api --fix
```

### Scenario 3: Validating Shared Schemas Before Release

```bash
# 1. Validate all schemas
wst validate-schemas --verbose

# 2. Check for breaking changes
wst validate-schemas --check-breaking

# 3. Generate SDK if needed
wst validate-schemas --generate-sdk

# 4. Run tests to ensure compatibility
wst test
```

### Scenario 4: Onboarding New Developer

```bash
# 1. Clone repository
git clone https://github.com/your-org/your-workspace.git
cd your-workspace

# 2. Build workspace tools
cd automation
cargo build --release
cd ..

# 3. Run all tests to verify setup
./automation/target/release/wst test

# 4. Lint all projects
./automation/target/release/wst lint

# 5. Validate schemas
./automation/target/release/wst validate-schemas

# Everything should pass!
```

## Scripting Examples

### Bash Script: Test Changed Projects

```bash
#!/bin/bash
# test-changed.sh

# Get changed projects from git
CHANGED=$(git diff --name-only HEAD~1 | grep "^projects/" | cut -d'/' -f2 | sort -u)

if [ -z "$CHANGED" ]; then
  echo "No projects changed"
  exit 0
fi

echo "Testing changed projects: $CHANGED"

for project in $CHANGED; do
  echo "Testing $project..."
  wst test --filter "$project" || exit 1
done

echo "All tests passed!"
```

### PowerShell Script: Nightly Build

```powershell
# nightly-build.ps1

Write-Host "Starting nightly build..." -ForegroundColor Cyan

# Run all tests
Write-Host "`nRunning tests..." -ForegroundColor Yellow
& wst test --verbose
if ($LASTEXITCODE -ne 0) {
    Write-Host "Tests failed!" -ForegroundColor Red
    exit 1
}

# Run all linters
Write-Host "`nRunning linters..." -ForegroundColor Yellow
& wst lint
if ($LASTEXITCODE -ne 0) {
    Write-Host "Linting failed!" -ForegroundColor Red
    exit 1
}

# Validate schemas
Write-Host "`nValidating schemas..." -ForegroundColor Yellow
& wst validate-schemas
if ($LASTEXITCODE -ne 0) {
    Write-Host "Schema validation failed!" -ForegroundColor Red
    exit 1
}

Write-Host "`nNightly build completed successfully!" -ForegroundColor Green
```

### Python Script: Generate Multiple Entities

```python
#!/usr/bin/env python3
# generate-entities.py

import subprocess
import sys

entities = [
    ("User", "projects/my-api/src/domain/entities/user.entity.ts"),
    ("Product", "projects/my-api/src/domain/entities/product.entity.ts"),
    ("Order", "projects/my-api/src/domain/entities/order.entity.ts"),
    ("Payment", "projects/my-api/src/domain/entities/payment.entity.ts"),
]

for name, output in entities:
    print(f"Generating {name}...")
    result = subprocess.run([
        "wst", "generate",
        "--template", "domain/entity",
        "--language", "TypeScript",
        "--name", name,
        "--output", output
    ])
    
    if result.returncode != 0:
        print(f"Failed to generate {name}")
        sys.exit(1)

print("All entities generated successfully!")
```

## Tips and Tricks

### 1. Use Aliases

```bash
# Add to ~/.bashrc or ~/.zshrc
alias wst-test='wst test --verbose'
alias wst-lint='wst lint --fix'
alias wst-validate='wst validate-schemas'
```

### 2. Create Project-Specific Scripts

```bash
# projects/my-api/scripts/dev.sh
#!/bin/bash
cd "$(dirname "$0")/.."
wst test --filter my-api && wst lint --filter my-api --fix
```

### 3. Use with Make

```makefile
# Makefile
.PHONY: test lint validate all

test:
 wst test

lint:
 wst lint --fix

validate:
 wst validate-schemas

all: test lint validate
```

### 4. Integrate with VS Code Tasks

```json
// .vscode/tasks.json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "Test All",
      "type": "shell",
      "command": "wst test",
      "group": "test"
    },
    {
      "label": "Lint and Fix",
      "type": "shell",
      "command": "wst lint --fix",
      "group": "build"
    }
  ]
}
```

## Getting Help

```bash
# General help
wst --help

# Command-specific help
wst scaffold --help
wst generate --help
wst test --help
wst lint --help
wst validate-schemas --help

# Version information
wst --version
```
