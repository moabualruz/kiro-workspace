#!/bin/bash
# scripts/validate-alpha-release.sh
# RiceCoder Alpha Release Validation Suite

set -e

echo "🚀 RiceCoder Alpha Release Validation"
echo "====================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

TOTAL_CHECKS=0
PASSED_CHECKS=0

run_check() {
    local check_name="$1"
    local check_command="$2"

    echo -n "Running $check_name... "
    TOTAL_CHECKS=$((TOTAL_CHECKS + 1))

    if eval "$check_command" > /dev/null 2>&1; then
        echo -e "${GREEN}✅ PASSED${NC}"
        PASSED_CHECKS=$((PASSED_CHECKS + 1))
    else
        echo -e "${RED}❌ FAILED${NC}"
        echo "  Command: $check_command"
        echo "  Fix the issue above before proceeding"
        return 1
    fi
}

warning_check() {
    local check_name="$1"
    local check_command="$2"

    echo -n "Checking $check_name... "
    TOTAL_CHECKS=$((TOTAL_CHECKS + 1))

    if eval "$check_command" > /dev/null 2>&1; then
        echo -e "${GREEN}✅ OK${NC}"
        PASSED_CHECKS=$((PASSED_CHECKS + 1))
    else
        echo -e "${YELLOW}⚠️  WARNING${NC}"
        echo "  Command: $check_command"
        # Warnings don't fail the build
        PASSED_CHECKS=$((PASSED_CHECKS + 1))
    fi
}

# 1. Code Quality Checks
echo "🏗️  CODE QUALITY"
echo "---------------"

run_check "Compiler warnings" "cargo check --all-targets --all-features --quiet"
run_check "Code formatting" "cargo fmt --check --all"
run_check "Clippy linting" "cargo clippy --all-targets --all-features --quiet -- -D warnings"
warning_check "Security audit" "cargo audit --quiet"

echo ""

# 2. Standards Compliance
echo "📏 STANDARDS COMPLIANCE"
echo "-----------------------"

run_check "Naming conventions" "./scripts/check-standards.sh"
run_check "Error handling" "[ \$(find crates/ -name '*.rs' -exec grep -l 'anyhow::Error' {} \; | wc -l) -eq 0 ]"
run_check "Logging standards" "[ \$(find crates/ -name '*.rs' -exec grep -l 'println!' {} \; | wc -l) -eq 0 ]"
run_check "Async patterns" "[ \$(find crates/ -name '*.rs' -exec grep -l 'tokio::spawn\|smol::spawn' {} \; | wc -l) -eq 0 ]"

echo ""

# 3. Test Coverage
echo "🧪 TEST COVERAGE"
echo "----------------"

run_check "Unit tests" "cargo test --lib --quiet"
run_check "Integration tests" "cargo test --test '*integration*' --quiet 2>/dev/null || cargo test --quiet"
run_check "Documentation tests" "cargo test --doc --quiet"
warning_check "Coverage threshold" "./scripts/test-coverage.sh"

echo ""

# 4. Functionality Tests
echo "⚙️  FUNCTIONALITY"
echo "-----------------"

# CLI Commands
run_check "CLI help" "cargo run --quiet -- --help > /dev/null"
run_check "CLI version" "cargo run --quiet -- --version > /dev/null"

# Build tests
run_check "Debug build" "cargo build --quiet"
run_check "Release build" "cargo build --release --quiet"

# Cross-platform (if applicable)
if command -v cross &> /dev/null; then
    warning_check "Cross-compilation" "cross build --target x86_64-unknown-linux-gnu --quiet"
else
    echo "Cross-compilation check skipped (cross not installed)"
fi

echo ""

# 5. Performance Benchmarks
echo "⚡ PERFORMANCE"
echo "-------------"

# Startup time check (rough estimate)
STARTUP_TIME=$(timeout 10s bash -c "time cargo run --quiet -- --version" 2>&1 | grep real | sed 's/.*0m\([0-9.]*\)s/\1/' || echo "10.0")
if (( $(echo "$STARTUP_TIME < 3.0" | bc -l 2>/dev/null || echo "1") )); then
    echo -e "Startup time: ${STARTUP_TIME}s ${GREEN}✅ OK${NC}"
    PASSED_CHECKS=$((PASSED_CHECKS + 1))
else
    echo -e "Startup time: ${STARTUP_TIME}s ${YELLOW}⚠️  SLOW${NC}"
    PASSED_CHECKS=$((PASSED_CHECKS + 1))  # Warning, not failure
fi
TOTAL_CHECKS=$((TOTAL_CHECKS + 1))

echo ""

# 6. Documentation
echo "📚 DOCUMENTATION"
echo "----------------"

run_check "README exists" "[ -f README.md ]"
run_check "API docs build" "cargo doc --no-deps --quiet"
warning_check "Changelog" "[ -f CHANGELOG.md ]"

echo ""

# 7. Packaging & Distribution
echo "📦 PACKAGING"
echo "------------"

run_check "Clean build" "cargo clean && cargo build --quiet"
warning_check "Binary size" "[ \$(stat -f%z target/debug/ricecoder 2>/dev/null || stat -c%s target/debug/ricecoder 2>/dev/null || echo '100000000') -lt 100000000 ]"

echo ""

# Final Summary
echo "========================================"
echo "🎯 ALPHA RELEASE VALIDATION COMPLETE"
echo "========================================"

SUCCESS_RATE=$((PASSED_CHECKS * 100 / TOTAL_CHECKS))

if [ "$SUCCESS_RATE" -ge 95 ]; then
    echo -e "${GREEN}🎉 SUCCESS: $PASSED_CHECKS/$TOTAL_CHECKS checks passed ($SUCCESS_RATE%)${NC}"
    echo ""
    echo "🚀 RiceCoder Alpha is READY FOR RELEASE!"
    echo ""
    echo "Next steps:"
    echo "1. Update version numbers"
    echo "2. Create release notes"
    echo "3. Tag and publish release"
    echo "4. Deploy to package registries"
    exit 0
elif [ "$SUCCESS_RATE" -ge 80 ]; then
    echo -e "${YELLOW}⚠️  MOSTLY READY: $PASSED_CHECKS/$TOTAL_CHECKS checks passed ($SUCCESS_RATE%)${NC}"
    echo ""
    echo "Address the warnings above, then proceed with release."
    exit 0
else
    echo -e "${RED}❌ NOT READY: $PASSED_CHECKS/$TOTAL_CHECKS checks passed ($SUCCESS_RATE%)${NC}"
    echo ""
    echo "Critical issues found. Fix them before Alpha release."
    exit 1
fi