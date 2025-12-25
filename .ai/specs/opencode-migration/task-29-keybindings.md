# Task 29: Keybindings - Gap Analysis

## Executive Summary
- Total Gaps: 16
- Critical: 3 | High: 6 | Medium: 5 | Low: 2

## OpenCode Features (Source of Truth)
- Config-driven keybind map (action name → one or more bindings) loaded at runtime from `sync.data.config.keybinds` (`KeybindProvider`)
- Keybind string syntax parsing:
  - Supports `ctrl`, `alt`/`meta`/`option`, `shift`, `super`
  - Supports `<leader>` marker (internally normalized to `leader+`)
  - Supports comma-separated alternatives (e.g. `ctrl+k,ctrl+p`)
  - Supports disabling with `none` (parses to empty binding list)
- Matching semantics:
  - Converts `ParsedKey` → `Keybind.Info` (`name`, `ctrl`, `meta`, `shift`, `super`, plus `leader`)
  - Exact match with normalization (`super: undefined` treated as `false`)
- Display/printing:
  - `Keybind.toString()` canonicalizes modifier order and normalizes key names (e.g. `delete` → `del`)
  - `print()` renders `<leader>` by substituting the configured leader binding
- Leader-mode behavior:
  - Leader key toggles a "leader active" state with a 2-second timeout
  - Temporarily blurs focused renderable while leader is active; restores focus after timeout / next key
- Edge-case handling:
  - Special-case mapping for `Ctrl+_` represented as `evt.name === "\x1F"` (treated as `ctrl + "_"`)

## Helix Additional Features
- Hierarchical keymap trie (`KeyTrieNode`) supporting nested prefixes and structured keymap "groups"
- True multi-key sequences via pending state (`Keymaps.state: Vec<KeyEvent>`) with "Pending/Matched/Cancelled" results
- Sticky keymap nodes (`is_sticky`) that remain active until cleared (e.g., `Esc`)
- Mode-separated keymaps: distinct root keymaps per editor mode (`HashMap<Mode, KeyTrie>`)
- Command model integrated with keymaps:
  - `MappableCommand` types: `Static`, `Typable`, `Macro`
  - Macros store named replayable key sequences (`Macro { keys: Vec<KeyEvent> }`)
  - Command sequences (`KeyTrie::Sequence(Vec<MappableCommand>)`) with restrictions (macros disallowed in sequences)
- Built-in "what keys are available" help:
  - `KeyTrieNode.infobox()` groups keys by description and preserves ordering
  - Reverse keymap generation (`reverse_map`: command → key sequences)
- Default + user override merge strategy (`merge_keys` merges delta into default per mode)

## Gap Analysis Table

### ✅ FIXED (4/16)

| ID | Severity | Feature | Status | Files Modified |
|----|----------|---------|--------|----------------|
| G04 | HIGH | Keybind string parsing format with `<leader>`, comma-separated alternatives, and `none` disable | [FIXED] ✅ | `models.rs`, `parser.rs` |
| G05 | HIGH | Multiple bindings per action (OR semantics) | [FIXED] ✅ | `models.rs`, `registry.rs` |
| G06 | HIGH | Canonical keybind string rendering for UI (modifier order, normalization, leader substitution) | [FIXED] ✅ | `models.rs` |
| G07 | HIGH | Support for `super` (and OpenTUI-style `meta`) in matching/representation | [FIXED] ✅ | `models.rs` |

### ⚠️ REMAINING (12/16)

| ID | Severity | Feature | OpenCode/Helix | RiceCoder | Fix Required |
|----|----------|---------|----------------|-----------|--------------|
| G01 | CRITICAL | Runtime config-driven action→binding map (named keybinds loaded from user config) | OpenCode | Partial: has `KeyboardShortcutCustomizer` defaults/customizations but not wired into event handling/dispatch | Yes |
| G02 | CRITICAL | Leader key + leader-active state window (timeout + focus management) | OpenCode | Missing | Yes |
| G03 | CRITICAL | Correct modifier preservation for combined modifiers (Ctrl+Shift, Ctrl+Alt, etc.) end-to-end | OpenCode/Helix | Partial: internal `KeyModifiers { ctrl/alt/shift }` exists, but conversion back to crossterm in `event_to_message` collapses to a single modifier | Yes |
| G08 | HIGH | True sequential multi-key chords (prefix keys, pending state) | Helix | Partial: vim-mode map contains multi-key strings like `gg`, `dw`, `dd`, but no event-level trie/pending-state implementation shown | Yes (if Helix parity required) |
| G09 | HIGH | Mode-separated keymaps (distinct binding tables per mode/context) | Helix | Partial: has `AppMode` handlers and `VimModeManager` modes, but bindings are mostly hardcoded per mode rather than a unified mode keymap structure | Yes |
| G10 | MEDIUM | Sticky prefix modes (sticky nodes) | Helix | Missing | Optional/Yes (if Helix parity required) |
| G11 | MEDIUM | Merge strategy: defaults + user overrides merged deterministically | Helix | Partial: customizer stores defaults + customizations, but no merge into active dispatch tables demonstrated | Yes |
| G12 | MEDIUM | Macro bindings (bind macro name → replay key sequence) | Helix | Missing | Optional/Yes (if Helix parity required) |
| G13 | MEDIUM | Command sequences bound to a key (single binding triggers multiple commands) | Helix | Missing | Optional/Yes (if Helix parity required) |
| G14 | MEDIUM | Reverse map & generated keybind help from live bindings | Helix | Partial: `KeyboardShortcutHelp` exists but appears manually populated; not derived from active bindings | Yes |
| G15 | LOW | `Esc` cancels pending chord state and clears sticky context | Helix | Missing (no pending chord state implemented) | Optional/Yes (if chords implemented) |
| G16 | LOW | Special-case compatibility for `Ctrl+_` representation quirks | OpenCode | Missing | No (unless matching OpenCode/OpenTUI input edge cases is required) |

## Implementation Priority
- P0: Wire a config-driven keybinding layer into RiceCoder's event handling (action names → bindings → dispatch), preserving combined modifiers correctly.
- P1: Add OpenCode-equivalent leader behavior (leader-active state, timeout, and focus-management semantics).
- P2: Implement OpenCode-compatible keybind grammar (`none`, `<leader>`, comma alternatives) + canonical string rendering for UI.
- P3: If Helix parity is required: implement a real key-chord trie with pending state, plus optional sticky nodes, sequences/macros, and derived help/reverse-map.
