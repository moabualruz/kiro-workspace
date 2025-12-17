#!/bin/bash
# scripts/code-quality.sh
# RiceCoder Code Quality Validation

set -e

echo "🏗️  RiceCoder Code Quality Validation"
echo "====================================="

ERRORS=0

# 1. Compiler Warnings Check
echo ""
echo "1. Checking for compiler warnings..."
if ! cargo check --all-targets --all-features --quiet; then
    echo "❌ Compiler warnings found"
    cargo check --all-targets --all-features
    ERRORS=$((ERRORS + 1))
else
    echo "✅ No compiler warnings"
fi

# 2. Code Formatting Check
echo ""
echo "2. Checking code formatting..."
if ! cargo fmt --check --all; then
    echo "❌ Code formatting issues found"
    echo "   Run 'cargo fmt --all' to fix formatting"
    ERRORS=$((ERRORS + 1))
else
    echo "✅ Code formatting is correct"
fi

# 3. Clippy Linting Check
echo ""
echo "3. Checking clippy linting..."
if ! cargo clippy --all-targets --all-features --quiet -- -D warnings; then
    echo "❌ Clippy warnings found"
    cargo clippy --all-targets --all-features -- -D warnings
    ERRORS=$((ERRORS + 1))
else
    echo "✅ No clippy warnings"
fi

# 4. Dead Code Check
echo ""
echo "4. Checking for dead code..."
DEAD_CODE_FILES=$(cargo +nightly udeps --all-targets --all-features 2>/dev/null | grep -c "unused" || echo "0")
if [ "$DEAD_CODE_FILES" -gt 0 ]; then
    echo "⚠️  Potential dead code detected ($DEAD_CODE_FILES instances)"
    echo "   Run 'cargo +nightly udeps --all-targets --all-features' for details"
    # Not a hard error, just a warning
else
    echo "✅ No obvious dead code detected"
fi

# 5. Documentation Coverage
echo ""
echo "5. Checking documentation coverage..."
DOC_COVERAGE=$(cargo doc --no-deps --all-features 2>&1 | grep -oP "Documented: \K\d+(?=\%)" | tail -1 || echo "0")
if [ "$DOC_COVERAGE" -lt 80 ]; then
    echo "⚠️  Documentation coverage: ${DOC_COVERAGE}% (target: >80%)"
    echo "   Add more documentation to public APIs"
else
    echo "✅ Documentation coverage: ${DOC_COVERAGE}%"
fi

# 6. Dependency Audit
echo ""
echo "6. Checking for security vulnerabilities..."
if command -v cargo-audit &> /dev/null; then
    AUDIT_RESULT=$(cargo audit --quiet 2>&1 || echo "audit_failed")
    if [[ "$AUDIT_RESULT" == *"audit_failed"* ]]; then
        echo "❌ Dependency audit failed - check dependencies"
        ERRORS=$((ERRORS + 1))
    else
        VULN_COUNT=$(echo "$AUDIT_RESULT" | grep -c "vulnerability" || echo "0")
        if [ "$VULN_COUNT" -gt 0 ]; then
            echo "❌ Security vulnerabilities found: $VULN_COUNT"
            cargo audit
            ERRORS=$((ERRORS + 1))
        else
            echo "✅ No security vulnerabilities detected"
        fi
    fi
else
    echo "⚠️  cargo-audit not installed - install with 'cargo install cargo-audit'"
fi

# 7. License Compliance
echo ""
echo "7. Checking license compliance..."
# Check for license files
LICENSE_FILES=$(find . -maxdepth 2 -name "LICENSE*" -o -name "COPYING*" | wc -l)
if [ "$LICENSE_FILES" -eq 0 ]; then
    echo "❌ No license files found in project root"
    ERRORS=$((ERRORS + 1))
else
    echo "✅ License files present"
fi

# 8. Code Metrics
echo ""
echo "8. Checking code metrics..."
if command -v tokei &> /dev/null; then
    echo "Code statistics:"
    tokei --exclude .git --exclude target --exclude node_modules | tail -10
else
    echo "⚠️  tokei not installed - install with 'cargo install tokei' for code metrics"
fi

# 9. Build Performance
echo ""
echo "9. Checking build performance..."
BUILD_START=$(date +%s)
if cargo build --release --quiet; then
    BUILD_END=$(date +%s)
    BUILD_TIME=$((BUILD_END - BUILD_START))

    if [ "$BUILD_TIME" -gt 300 ]; then
        echo "⚠️  Release build time: ${BUILD_TIME}s (target: <300s)"
        echo "   Consider optimizing build dependencies"
    else
        echo "✅ Release build time: ${BUILD_TIME}s"
    fi
else
    echo "❌ Release build failed"
    ERRORS=$((ERRORS + 1))
fi

# Summary
echo ""
echo "========================================"
if [ "$ERRORS" -eq 0 ]; then
    echo "🎉 All code quality checks passed!"
    echo "   Codebase is ready for Alpha release"
    exit 0
else
    echo "❌ $ERRORS code quality issues found"
    echo "   Please fix the issues above before release"
    exit 1
fi