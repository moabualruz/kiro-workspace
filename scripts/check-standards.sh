#!/bin/bash
# scripts/check-standards.sh
# RiceCoder Standards Compliance Checker

set -e

echo "🔍 RiceCoder Standards Compliance Check"
echo "========================================"

ERRORS=0

# 1. Naming Conventions Check
echo ""
echo "1. Checking naming conventions..."
NON_RICECODER_TYPES=$(find crates/ -name "*.rs" -exec grep -l "pub struct [A-Z]" {} \; | xargs grep -L "RiceCoder" 2>/dev/null | wc -l)
if [ "$NON_RICECODER_TYPES" -gt 0 ]; then
    echo "❌ Found $NON_RICECODER_TYPES files with non-RiceCoder prefixed types"
    find crates/ -name "*.rs" -exec grep -l "pub struct [A-Z]" {} \; | xargs grep -L "RiceCoder" 2>/dev/null
    ERRORS=$((ERRORS + 1))
else
    echo "✅ All public types follow RiceCoder naming conventions"
fi

# 2. Error Handling Check
echo ""
echo "2. Checking error handling standards..."
ANYHOW_USAGE=$(find crates/ -name "*.rs" -exec grep -l "anyhow::Error" {} \; | wc -l)
BOX_ERROR_USAGE=$(find crates/ -name "*.rs" -exec grep -l "Box<dyn std::error::Error>" {} \; | wc -l)

if [ "$ANYHOW_USAGE" -gt 0 ] || [ "$BOX_ERROR_USAGE" -gt 0 ]; then
    echo "❌ Found non-standard error handling:"
    if [ "$ANYHOW_USAGE" -gt 0 ]; then
        echo "  - $ANYHOW_USAGE files using anyhow::Error"
    fi
    if [ "$BOX_ERROR_USAGE" -gt 0 ]; then
        echo "  - $BOX_ERROR_USAGE files using Box<dyn std::error::Error>"
    fi
    ERRORS=$((ERRORS + 1))
else
    echo "✅ All error handling follows RiceCoder standards"
fi

# 3. Logging Standards Check
echo ""
echo "3. Checking logging standards..."
DIRECT_TRACING=$(find crates/ -name "*.rs" -exec grep -l "tracing::" {} \; | wc -l)
PRINTLN_USAGE=$(find crates/ -name "*.rs" -exec grep -l "println!" {} \; | wc -l)

if [ "$DIRECT_TRACING" -gt 0 ] || [ "$PRINTLN_USAGE" -gt 0 ]; then
    echo "❌ Found non-standard logging:"
    if [ "$DIRECT_TRACING" -gt 0 ]; then
        echo "  - $DIRECT_TRACING files using direct tracing::*"
    fi
    if [ "$PRINTLN_USAGE" -gt 0 ]; then
        echo "  - $PRINTLN_USAGE files using println!"
    fi
    ERRORS=$((ERRORS + 1))
else
    echo "✅ All logging follows RiceCoder standards"
fi

# 4. Async Runtime Check
echo ""
echo "4. Checking async runtime usage..."
DIRECT_TOKIO=$(find crates/ -name "*.rs" -exec grep -l "tokio::spawn\|tokio::task" {} \; | wc -l)
DIRECT_SMOL=$(find crates/ -name "*.rs" -exec grep -l "smol::spawn" {} \; | wc -l)

if [ "$DIRECT_TOKIO" -gt 0 ] || [ "$DIRECT_SMOL" -gt 0 ]; then
    echo "❌ Found direct async runtime usage:"
    if [ "$DIRECT_TOKIO" -gt 0 ]; then
        echo "  - $DIRECT_TOKIO files using direct tokio::*"
    fi
    if [ "$DIRECT_SMOL" -gt 0 ]; then
        echo "  - $DIRECT_SMOL files using direct smol::*"
    fi
    ERRORS=$((ERRORS + 1))
else
    echo "✅ All async operations use RiceCoder runtime"
fi

# 5. DI Usage Check
echo ""
echo "5. Checking dependency injection usage..."
# This is harder to automate, so we'll check for manual construction patterns
MANUAL_ARC=$(find crates/ -name "*.rs" -exec grep -l "Arc<.*>::new" {} \; | wc -l)
if [ "$MANUAL_ARC" -gt 0 ]; then
    echo "⚠️  Found $MANUAL_ARC files with manual Arc construction (review for DI compliance)"
    echo "   Manual Arc construction may indicate missing DI integration"
fi

# 6. Configuration Check
echo ""
echo "6. Checking configuration standards..."
LOCAL_CONFIGS=$(find crates/ -name "*.rs" -exec grep -l "#\[derive.*Deserialize.*\]" {} \; | xargs grep -l "pub struct.*Config" | wc -l)
if [ "$LOCAL_CONFIGS" -gt 0 ]; then
    echo "⚠️  Found $LOCAL_CONFIGS files with local config structs (review for ricecoder-config usage)"
fi

# Summary
echo ""
echo "========================================"
if [ "$ERRORS" -eq 0 ]; then
    echo "✅ All automated standards checks passed!"
    echo "   (Manual review still recommended for complex cases)"
    exit 0
else
    echo "❌ $ERRORS standards violations found"
    echo "   Please fix the issues above before proceeding"
    exit 1
fi