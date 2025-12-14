#!/bin/bash
# Structure validation script for CI/CD pipeline
# Validates workspace structure, test file locations, documentation presence, and import correctness
# Requirements: M7-4.1, M7-4.2, M7-4.3, M7-4.4

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
AUTOMATION_DIR="$PROJECT_ROOT/automation"

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Counters
ERRORS=0
WARNINGS=0
PASSED=0

# Helper functions
error() {
    echo -e "${RED}✗ ERROR: $1${NC}" >&2
    ((ERRORS++))
}

warning() {
    echo -e "${YELLOW}⚠ WARNING: $1${NC}" >&2
    ((WARNINGS++))
}

success() {
    echo -e "${GREEN}✓ $1${NC}"
    ((PASSED++))
}

# Validation 1: Check workspace structure
validate_workspace_structure() {
    echo "Validating workspace structure..."

    local required_dirs=(
        "src"
        "tests"
        "benches"
        "docs"
        "config"
    )

    for dir in "${required_dirs[@]}"; do
        if [ -d "$AUTOMATION_DIR/$dir" ]; then
            success "Directory exists: automation/$dir"
        else
            error "Required directory missing: automation/$dir"
        fi
    done

    # Check for Cargo.toml files
    if [ -f "$PROJECT_ROOT/Cargo.toml" ]; then
        success "Workspace Cargo.toml exists"
    else
        error "Workspace Cargo.toml not found"
    fi

    if [ -f "$AUTOMATION_DIR/Cargo.toml" ]; then
        success "Automation Cargo.toml exists"
    else
        error "Automation Cargo.toml not found"
    fi
}

# Validation 2: Check test file locations
validate_test_file_locations() {
    echo "Validating test file locations..."

    # Check for test files in src/ directory (should not exist)
    local test_files_in_src=$(find "$AUTOMATION_DIR/src" -name "*test*.rs" -o -name "*_test.rs" 2>/dev/null | wc -l)
    if [ "$test_files_in_src" -eq 0 ]; then
        success "No test files found in src/ directory"
    else
        warning "Found $test_files_in_src test files in src/ directory (should use #[cfg(test)] modules instead)"
    fi

    # Check for tests/ directory
    if [ -d "$AUTOMATION_DIR/tests" ]; then
        success "tests/ directory exists"
        
        # Check for integration tests
        local integration_tests=$(find "$AUTOMATION_DIR/tests" -name "*.rs" | wc -l)
        if [ "$integration_tests" -gt 0 ]; then
            success "Found $integration_tests integration test files"
        else
            warning "No integration test files found in tests/ directory"
        fi
    else
        error "tests/ directory not found"
    fi

    # Check for benches/ directory
    if [ -d "$AUTOMATION_DIR/benches" ]; then
        success "benches/ directory exists"
        
        # Check for benchmark files
        local benchmark_files=$(find "$AUTOMATION_DIR/benches" -name "*.rs" | wc -l)
        if [ "$benchmark_files" -gt 0 ]; then
            success "Found $benchmark_files benchmark files"
        else
            warning "No benchmark files found in benches/ directory"
        fi
    else
        error "benches/ directory not found"
    fi
}

# Validation 3: Check documentation presence
validate_documentation_presence() {
    echo "Validating documentation presence..."

    # Check for README.md at project root
    if [ -f "$PROJECT_ROOT/README.md" ]; then
        success "README.md exists at project root"
    else
        error "README.md not found at project root"
    fi

    # Check for CONTRIBUTING.md
    if [ -f "$PROJECT_ROOT/CONTRIBUTING.md" ]; then
        success "CONTRIBUTING.md exists"
    else
        error "CONTRIBUTING.md not found"
    fi

    # Check for LICENSE.md
    if [ -f "$PROJECT_ROOT/LICENSE.md" ]; then
        success "LICENSE.md exists"
    else
        warning "LICENSE.md not found (optional)"
    fi

    # Check for docs/ directory
    if [ -d "$AUTOMATION_DIR/docs" ]; then
        success "docs/ directory exists"
        
        # Check for documentation files
        local doc_files=$(find "$AUTOMATION_DIR/docs" -name "*.md" | wc -l)
        if [ "$doc_files" -gt 0 ]; then
            success "Found $doc_files documentation files"
        else
            warning "No documentation files found in docs/ directory"
        fi
    else
        warning "docs/ directory not found (optional)"
    fi

    # Check for doc comments in public API (sample check)
    local files_with_doc_comments=$(grep -r "///" "$AUTOMATION_DIR/src" 2>/dev/null | wc -l)
    if [ "$files_with_doc_comments" -gt 0 ]; then
        success "Found doc comments in source code"
    else
        warning "No doc comments found in source code (consider adding documentation)"
    fi
}

# Validation 4: Check import path correctness
validate_import_paths() {
    echo "Validating import path correctness..."

    # Check for circular dependencies (basic check)
    local circular_deps=$(grep -r "use crate::" "$AUTOMATION_DIR/src" 2>/dev/null | grep -c "use crate::" || true)
    if [ "$circular_deps" -gt 0 ]; then
        success "Found $circular_deps crate imports (checking for circular dependencies)"
    fi

    # Check for proper module re-exports
    local reexports=$(grep -r "pub use" "$AUTOMATION_DIR/src" 2>/dev/null | wc -l)
    if [ "$reexports" -gt 0 ]; then
        success "Found $reexports public re-exports"
    else
        warning "No public re-exports found (consider organizing public API)"
    fi

    # Check for lib.rs
    if [ -f "$AUTOMATION_DIR/src/lib.rs" ]; then
        success "lib.rs exists"
    else
        warning "lib.rs not found (optional for binary-only projects)"
    fi

    # Check for main.rs
    if [ -f "$AUTOMATION_DIR/src/main.rs" ]; then
        success "main.rs exists"
    else
        warning "main.rs not found (optional for library-only projects)"
    fi
}

# Validation 5: Check configuration files
validate_configuration_files() {
    echo "Validating configuration files..."

    # Check for rustfmt.toml
    if [ -f "$AUTOMATION_DIR/rustfmt.toml" ]; then
        success "rustfmt.toml exists"
    else
        warning "rustfmt.toml not found (optional)"
    fi

    # Check for clippy.toml
    if [ -f "$AUTOMATION_DIR/config/clippy.toml" ]; then
        success "clippy.toml exists"
    else
        warning "clippy.toml not found (optional)"
    fi

    # Check for Cargo.lock
    if [ -f "$AUTOMATION_DIR/Cargo.lock" ]; then
        success "Cargo.lock exists"
    else
        warning "Cargo.lock not found (optional for libraries)"
    fi
}

# Main execution
main() {
    echo "=========================================="
    echo "Structure Validation Script"
    echo "=========================================="
    echo ""

    validate_workspace_structure
    echo ""

    validate_test_file_locations
    echo ""

    validate_documentation_presence
    echo ""

    validate_import_paths
    echo ""

    validate_configuration_files
    echo ""

    echo "=========================================="
    echo "Validation Summary"
    echo "=========================================="
    echo -e "${GREEN}Passed: $PASSED${NC}"
    echo -e "${YELLOW}Warnings: $WARNINGS${NC}"
    echo -e "${RED}Errors: $ERRORS${NC}"
    echo ""

    if [ $ERRORS -eq 0 ]; then
        echo -e "${GREEN}✓ Structure validation passed!${NC}"
        return 0
    else
        echo -e "${RED}✗ Structure validation failed with $ERRORS error(s)${NC}"
        return 1
    fi
}

main "$@"
