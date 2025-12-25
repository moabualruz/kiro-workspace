# Task 31: Locale Formatting - Gap Analysis

## Executive Summary
- Total Gaps: 10
- Critical: 2 | High: 4 | Medium: 2 | Low: 2

## OpenCode Features (Source of Truth)
**Source**: `projects/opencode/packages/opencode/src/util/locale.ts`

### Date formatting
- `Locale.time(input: number)`: `new Date(input).toLocaleTimeString(undefined, { timeStyle: "short" })`
- `Locale.datetime(input: number)`: `${time(input)} · ${date.toLocaleDateString()}`
- `Locale.todayTimeOrDateTime(input: number)`: compares Y/M/D against `new Date()` and returns `time()` if same day else `datetime()`
- **Locale detection**: implicit (passes `undefined` locale → runtime default locale)

### Number formatting
- `Locale.number(num: number)`: manual abbreviations:
  - `>= 1_000_000` → `(num/1_000_000).toFixed(1) + "M"`
  - `>= 1_000` → `(num/1_000).toFixed(1) + "K"`
  - else `num.toString()`
- No `Intl.NumberFormat` usage

### Pluralization
- `Locale.pluralize(count, singular, plural)`: binary rule `count === 1` else plural, with `"{}"` placeholder replacement
- No `Intl.PluralRules` usage

### Other utilities
- `Locale.titlecase`, `truncate`, `truncateMiddle`
- `Locale.duration(input: number)`: custom ms→human units (`ms`, `s`, `m s`, `h m`, `d h`)

## RiceCoder Current State
- Date formatting: `chrono` with fixed patterns (e.g., `"%Y-%m-%d %H:%M:%S"`) and `to_rfc3339()`
- Timestamps typically `chrono::Utc::now()` serialized as RFC3339
- No central "locale formatting" module
- No locale-driven formatting or "today vs not today" utilities
- No number abbreviation utilities (K/M)
- No pluralization utilities
- No locale detection/propagation concept

## Gap Analysis Table

| ID | Severity | OpenCode Behavior | RiceCoder Behavior | Fix Required | Status |
|---|---|---|---|---|---|
| LF-001 | CRITICAL | Central `Locale` utility namespace providing date/time/number/duration/plural helpers | No equivalent centralized formatting layer; formatting is ad-hoc via `chrono`/`format!` | YES | [FIXED] `ricecoder-tools/src/locale.rs` |
| LF-002 | CRITICAL | Date/time uses runtime default locale + system timezone via `toLocaleTimeString`/`toLocaleDateString` | Dates/times typically UTC and rendered via fixed patterns / RFC3339; not locale-driven | YES | [FIXED] Uses `chrono::Local` for timezone-aware formatting |
| LF-003 | HIGH | `todayTimeOrDateTime`: "time-only if today else time·date" | No observed equivalent helper/behavior | YES | [FIXED] `Locale::today_time_or_datetime()` |
| LF-004 | MEDIUM | `number()`: K/M abbreviations using decimal `toFixed(1)` | No observed equivalent; numbers typically stringified without OpenCode's K/M style | YES | [FIXED] `Locale::number()` with K/M formatting |
| LF-005 | MEDIUM | `duration()`: humanized durations (ms/s/m/h/d) | No observed equivalent; duration formatting appears ad-hoc where needed | YES | [FIXED] `Locale::duration()` matches OpenCode |
| LF-006 | HIGH | `pluralize()`: simple singular/plural template replacement | No observed pluralization utility | YES | [FIXED] `Locale::pluralize()` |
| LF-007 | LOW | `titlecase`, `truncate`, `truncateMiddle` utilities | No observed equivalent centralized helpers | YES (if needed for parity) | [FIXED] All three utilities implemented |
| LF-008 | LOW | Currency handling not implemented in `locale.ts` | Currency handling not observed | NO (parity achieved) | [PARITY] No action needed |
| LF-009 | HIGH | Locale detection is implicit (JS runtime default when passing `undefined`) | No locale concept to select formatting rules; output is deterministic by format strings | YES | [FIXED] Uses `chrono::Local` for system locale/timezone |
| LF-010 | HIGH | OpenCode does *not* use `Intl.NumberFormat` / `Intl.PluralRules` in `locale.ts` (manual rules only) | No Intl-parity requirement for current OpenCode behavior | NO (for strict parity) | [PARITY] Manual rules matched |

## Implementation Priority
1. **LF-001** (Critical) — Create centralized locale formatting module
2. **LF-002** (Critical) — Implement locale/timezone-driven date & time formatting
3. **LF-003** (High) — Implement "today vs not today" datetime presentation
4. **LF-006** (High) — Implement simple pluralization helper
5. **LF-009** (High) — Define locale detection/propagation model
6. **LF-004** (Medium) — Implement K/M number abbreviations
7. **LF-005** (Medium) — Implement duration humanization
8. **LF-007** (Low) — Add string utilities (titlecase, truncate, truncateMiddle)

## Notes
- OpenCode `duration()` has an apparent inconsistency in day/hour calculation (days derived from unexpected modulo base)
- Decision needed: replicate OpenCode's current output including inconsistency, or fix and document divergence
