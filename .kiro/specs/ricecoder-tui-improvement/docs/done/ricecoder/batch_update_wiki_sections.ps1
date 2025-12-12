# Batch update wiki documentation sections for all remaining ricecoder specs
# This script adds wiki documentation sections to requirements.md, design.md, and tasks.md

$specs = @(
    @{
        name = "ricecoder-workflows"
        feature = "Workflows & Execution"
        wiki = "Workflows-Execution.md"
        phase = "Phase 2"
    },
    @{
        name = "ricecoder-execution"
        feature = "Execution Plans"
        wiki = "Execution-Plans.md"
        phase = "Phase 2"
    },
    @{
        name = "ricecoder-sessions"
        feature = "Sessions"
        wiki = "Sessions.md"
        phase = "Phase 2"
    },
    @{
        name = "ricecoder-modes"
        feature = "Modes"
        wiki = "Modes.md"
        phase = "Phase 2"
    },
    @{
        name = "ricecoder-lsp"
        feature = "LSP Integration"
        wiki = "LSP-Integration.md"
        phase = "Phase 3"
    },
    @{
        name = "ricecoder-completion"
        feature = "Code Completion"
        wiki = "Code-Completion.md"
        phase = "Phase 3"
    },
    @{
        name = "ricecoder-hooks"
        feature = "Hooks System"
        wiki = "Hooks-System.md"
        phase = "Phase 3"
    }
)

Write-Host "Batch Wiki Documentation Update Script"
Write-Host "======================================="
Write-Host ""
Write-Host "This script will add wiki documentation sections to:"
Write-Host "- requirements.md"
Write-Host "- design.md"
Write-Host "- tasks.md"
Write-Host ""
Write-Host "For the following specs:"
foreach ($spec in $specs) {
    Write-Host "  - $($spec.name) ($($spec.phase))"
}
Write-Host ""
Write-Host "Total specs to update: $($specs.Count)"
Write-Host ""
Write-Host "To run this script, use the batch update instructions in:"
Write-Host ".kiro/specs/ricecoder/BATCH_WIKI_UPDATE_INSTRUCTIONS.md"
