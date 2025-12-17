#!/bin/bash
# scripts/test-coverage.sh
# RiceCoder Test Coverage Validation

set -e

echo "🧪 RiceCoder Test Coverage Validation"
echo "====================================="

# Check if tarpaulin is installed
if ! command -v cargo-tarpaulin &> /dev/null; then
    echo "Installing cargo-tarpaulin for coverage analysis..."
    cargo install cargo-tarpaulin
fi

# Run tests first to ensure they pass
echo ""
echo "Running test suite..."
if ! cargo test --all-targets --all-features --quiet; then
    echo "❌ Tests are failing - fix test failures before checking coverage"
    exit 1
fi
echo "✅ All tests pass"

# Generate coverage report
echo ""
echo "Generating coverage report..."
cargo tarpaulin --out Json --output-dir coverage/ --all-targets --all-features

# Parse coverage data
COVERAGE_FILE="coverage/coverage.json"
if [ ! -f "$COVERAGE_FILE" ]; then
    echo "❌ Coverage report not generated"
    exit 1
fi

# Extract coverage percentage
COVERAGE_PERCENT=$(jq -r '.coverage | tonumber * 100 | floor / 100' "$COVERAGE_FILE" 2>/dev/null || echo "0")

echo "Current coverage: ${COVERAGE_PERCENT}%"

# Check coverage thresholds
LINE_THRESHOLD=90.0
BRANCH_THRESHOLD=85.0

# Get detailed coverage breakdown
echo ""
echo "Coverage Breakdown:"
jq -r '.files[] | select(.coverage > 0) | "\(.name): \(.coverage * 100 | floor / 100)%"' "$COVERAGE_FILE" | sort -k2 -nr | head -20

# Check for uncovered files
echo ""
echo "Files with <50% coverage:"
jq -r '.files[] | select(.coverage < 0.5 and .coverage > 0) | "\(.name): \(.coverage * 100 | floor / 100)%"' "$COVERAGE_FILE"

# Validate thresholds
if (( $(echo "$COVERAGE_PERCENT < $LINE_THRESHOLD" | bc -l) )); then
    echo ""
    echo "❌ Line coverage too low: ${COVERAGE_PERCENT}% (required: ${LINE_THRESHOLD}%)"
    echo "   Add more unit tests to reach the target"
    exit 1
fi

# Generate HTML report for manual review
echo ""
echo "Generating HTML coverage report..."
cargo tarpaulin --out Html --output-dir coverage/ --all-targets --all-features

echo ""
echo "✅ Coverage requirements met: ${COVERAGE_PERCENT}%"
echo "   HTML report available at: coverage/tarpaulin-report.html"

# Additional test quality checks
echo ""
echo "Running additional test quality checks..."

# Check for test files
TEST_FILES=$(find . -name "*test*.rs" -o -name "*spec*.rs" | wc -l)
echo "Test files found: $TEST_FILES"

# Check for integration tests
INTEGRATION_TESTS=$(find . -name "*integration*test*.rs" | wc -l)
echo "Integration test files: $INTEGRATION_TESTS"

# Check for property tests
PROPERTY_TESTS=$(find . -name "*proptest*.rs" | wc -l)
echo "Property test files: $PROPERTY_TESTS"

# Check test execution time (rough estimate)
echo ""
echo "Test execution time check..."
TEST_START=$(date +%s)
cargo test --all-targets --all-features --quiet > /dev/null 2>&1
TEST_END=$(date +%s)
TEST_DURATION=$((TEST_END - TEST_START))

if [ "$TEST_DURATION" -gt 300 ]; then
    echo "⚠️  Test execution time: ${TEST_DURATION}s (target: <300s)"
    echo "   Consider optimizing slow tests"
else
    echo "✅ Test execution time: ${TEST_DURATION}s (within target)"
fi

echo ""
echo "========================================"
echo "🎉 All test validation checks passed!"
echo "   Coverage: ${COVERAGE_PERCENT}%"
echo "   Test files: $TEST_FILES"
echo "   Execution time: ${TEST_DURATION}s"