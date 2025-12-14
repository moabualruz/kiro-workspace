#!/bin/bash

# Profiling Execution Script
# Executes profiling on major execution paths and generates comprehensive reports
# 
# Usage: ./scripts/execute-profiling.sh [workflow] [iterations] [output_dir]
# 
# Examples:
#   ./scripts/execute-profiling.sh generation 10 profiling/reports
#   ./scripts/execute-profiling.sh validation 20 profiling/reports
#   ./scripts/execute-profiling.sh all 10 profiling/reports

set -e

# Configuration
WORKFLOW="${1:-generation}"
ITERATIONS="${2:-10}"
OUTPUT_DIR="${3:-profiling/reports}"
TIMESTAMP=$(date +%Y%m%d-%H%M%S)
REPORT_DIR="${OUTPUT_DIR}/${WORKFLOW}-${TIMESTAMP}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Functions
print_header() {
    echo -e "${BLUE}=== $1 ===${NC}"
}

print_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

print_error() {
    echo -e "${RED}✗ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}⚠ $1${NC}"
}

# Main execution
main() {
    print_header "Profiling Execution Script"
    echo "Workflow: $WORKFLOW"
    echo "Iterations: $ITERATIONS"
    echo "Output Directory: $REPORT_DIR"
    echo ""

    # Create output directory
    mkdir -p "$REPORT_DIR"
    print_success "Created output directory: $REPORT_DIR"

    # Check if profiling tools are available
    print_header "Checking Profiling Tools"
    
    if command -v cargo-flamegraph &> /dev/null; then
        print_success "flamegraph is installed"
    else
        print_warning "flamegraph not found. Install with: cargo install flamegraph"
    fi

    if command -v perf &> /dev/null; then
        print_success "perf is installed"
    else
        print_warning "perf not found. Install with: sudo apt-get install linux-tools-generic"
    fi

    # Execute profiling
    print_header "Executing Profiling"
    echo "Running profiling for workflow: $WORKFLOW"
    echo "Iterations: $ITERATIONS"
    echo ""

    # Build in release mode first
    print_header "Building Release Binary"
    cargo build --release 2>&1 | tail -5
    print_success "Release build completed"

    # Execute profiling command
    print_header "Running Profiling Command"
    
    if [ "$WORKFLOW" = "all" ]; then
        # Profile all major workflows
        for wf in generation validation transformation; do
            echo ""
            echo "Profiling workflow: $wf"
            cargo run --release -- profile \
                --workflow "$wf" \
                --report \
                --output-dir "$REPORT_DIR" \
                --iterations "$ITERATIONS" || print_warning "Profiling for $wf failed"
        done
    else
        # Profile specific workflow
        cargo run --release -- profile \
            --workflow "$WORKFLOW" \
            --report \
            --output-dir "$REPORT_DIR" \
            --iterations "$ITERATIONS" || print_error "Profiling failed"
    fi

    # Generate summary report
    print_header "Generating Summary Report"
    
    SUMMARY_FILE="$REPORT_DIR/PROFILING_SUMMARY.md"
    cat > "$SUMMARY_FILE" << 'EOF'
# Profiling Execution Report

## Execution Details

- **Timestamp**: $(date)
- **Workflow**: $WORKFLOW
- **Iterations**: $ITERATIONS
- **Output Directory**: $REPORT_DIR

## Generated Files

- `profiling-summary.md` - Summary of profiling results
- `profiling-detailed.md` - Detailed profiling metrics
- `flamegraph.svg` - Flamegraph visualization (if available)

## Key Metrics

### Top 10 Functions by CPU Time

See `profiling-summary.md` for detailed metrics.

### Identified Bottlenecks

See `profiling-detailed.md` for bottleneck analysis.

### Optimization Recommendations

See `profiling-detailed.md` for recommendations.

## Next Steps

1. Review the profiling reports in this directory
2. Identify optimization opportunities
3. Implement optimizations
4. Re-run profiling to verify improvements
5. Record baseline for regression detection

## Profiling Tools

- **Flamegraph**: Visualizes CPU time distribution
- **Perf**: Collects hardware performance metrics
- **Baseline Manager**: Tracks performance over time

## References

- [Profiling Setup Guide](../../docs/profiling-setup-guide.md)
- [Profiling Best Practices](../../docs/profiling-best-practices.md)
- [Performance Optimization Guide](../../docs/performance-optimization.md)
EOF

    print_success "Summary report generated: $SUMMARY_FILE"

    # List generated files
    print_header "Generated Files"
    ls -lh "$REPORT_DIR"/ 2>/dev/null || print_warning "No files generated"

    # Print completion message
    print_header "Profiling Execution Complete"
    echo ""
    echo "Reports are available in: $REPORT_DIR"
    echo ""
    echo "To view the summary report:"
    echo "  cat $REPORT_DIR/profiling-summary.md"
    echo ""
    echo "To view the detailed report:"
    echo "  cat $REPORT_DIR/profiling-detailed.md"
    echo ""
    echo "To compare against baseline:"
    echo "  cargo run --release -- profile --workflow $WORKFLOW --baseline compare"
    echo ""
}

# Run main function
main "$@"
