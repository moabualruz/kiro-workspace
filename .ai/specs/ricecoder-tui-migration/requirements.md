# RiceCoder TUI Migration Requirements

**Spec**: ricecoder-tui-migration  
**Source**: OpenCode TUI (TypeScript/Ink)  
**Target**: RiceCoder TUI (Rust/Ratatui)

---

## R1: Complete Feature Parity

Migrate ALL 58 OpenCode TUI files to Rust equivalents with:
- Same functionality
- Same user experience
- RiceCoder branding

## R2: Faithful Translation

Per `.ai/control-sack/grains/faithful-translation-steering.md`:
- ADD NOT SUBTRACT principle
- All parameters preserved
- All behaviors preserved
- All error cases handled

## R3: Ratatui-First Research

Before implementing any component:
1. Search crates.io for existing ratatui widgets
2. Use existing crates when available
3. Only write from scratch if no suitable crate exists

## R4: Branding

All OpenCode references replaced:
- `opencode` → `ricecoder`
- `OpenCode` → `RiceCoder`
- `opencode.ai` → `github.com/moabualruz/ricecoder`

## R5: Parallel Execution

Execute with 5 background agents + main agent:
- Per `.ai/control-sack/grains/task-parallelization-steering.md`
- Independent tasks run simultaneously
- Main agent orchestrates and verifies

## R6: Integration

Final result:
- `rice` command launches TUI
- `rice tui` command launches TUI
- All routes render correctly
- All dialogs function correctly
- All keybindings work

---

## Acceptance Criteria

- [ ] All 58 source files translated
- [ ] `cargo build -p ricecoder --release` succeeds
- [ ] `rice` launches functional TUI
- [ ] All dialogs open/close correctly
- [ ] Navigation between routes works
- [ ] No OpenCode branding remains
