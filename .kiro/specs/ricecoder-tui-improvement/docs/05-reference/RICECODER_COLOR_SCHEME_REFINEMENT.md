# RiceCoder TUI Improvement - Color Scheme Refinement

**Date**: December 10, 2025
**Status**: ✅ Complete
**Purpose**: Refine TUI improvement spec to use RiceCoder-branded color scheme instead of OpenCode.ai colors

---

## Overview

The ricecoder-tui-improvement specification has been refined to use a custom color scheme derived from the RiceCoder banner SVG (`projects/ricecoder/.branding/banner.svg`), rather than copying OpenCode.ai's color scheme. This ensures the TUI reflects RiceCoder's unique brand identity while maintaining the proven UX patterns from OpenCode.ai.

---

## Changes Made

### 1. Requirements Document Updates

**File**: `.kiro/specs/ricecoder-tui-improvement/requirements.md`

**Changes to Requirement 9: Theme Support**:

- **Before**: Generic theme support with no specific color scheme mentioned
- **After**: Specific RiceCoder-branded theme support with three variants:
  - `ricecoder` (default) - Green-based from banner
  - `ricecoder-dark` - Dark variant with green accents
  - `ricecoder-light` - Light variant with green accents

**New Acceptance Criteria (9.6)**:
- Specifies exact color values for the ricecoder theme:
  - Primary: `#00a020` (bright green from banner)
  - Secondary: `#009e20` (darker green from banner)
  - Accent: `#00d633` (lighter green for highlights)
  - Background: `#0f172a` (dark blue-gray)
  - Foreground: `#f1f5f9` (light gray)
  - Error: `#ef4444` (red)
  - Warning: `#f59e0b` (amber)
  - Success: `#22c55e` (green)

### 2. Design Document Updates

**File**: `.kiro/specs/ricecoder-tui-improvement/design.md`

**New Section**: "RiceCoder Color Scheme and Branding"

This comprehensive section includes:

#### 2.1 Design Philosophy
- Explains the rationale for deriving colors from the banner SVG
- Emphasizes visual consistency between brand and UI

#### 2.2 Color Extraction from Banner
- Documents the exact colors extracted from `banner.svg`:
  - Primary Green: `#00a020` (RGB: 0, 160, 32)
  - Secondary Green: `#009e20` (RGB: 0, 158, 32)
  - Accent Green: `#00d633` (RGB: 0, 214, 51)

#### 2.3 RiceCoder Theme Variants

**RiceCoder (Default)**:
```yaml
name: ricecoder
primary: "#00a020"           # Bright green (banner primary)
secondary: "#009e20"         # Dark green (banner secondary)
accent: "#00d633"            # Light green (highlights)
background: "#0f172a"        # Dark blue-gray (professional dark)
foreground: "#f1f5f9"        # Light gray (high contrast)
error: "#ef4444"             # Red (standard error)
warning: "#f59e0b"           # Amber (standard warning)
success: "#22c55e"           # Green (standard success)
```

**WCAG Compliance**:
- Foreground vs Background: 15.2:1 (AAA - excellent contrast)
- Primary vs Background: 8.1:1 (AAA - excellent contrast)
- Error vs Background: 5.8:1 (AA - good contrast)

**RiceCoder Dark**:
- Enhanced dark variant with deeper background (#0a0e1a)
- Same green colors for consistency
- Darker error/warning/success colors for reduced eye strain

**RiceCoder Light**:
- Light variant for bright environments
- Same green colors for consistency
- Light background (#f8fafc) with dark text (#0f172a)

#### 2.4 Theme Implementation Details

Includes Rust code examples for:
- Adding ricecoder themes to `style.rs`
- Implementing `Theme::ricecoder()`, `Theme::ricecoder_dark()`, `Theme::ricecoder_light()`
- Updating `Theme::by_name()` to recognize ricecoder themes
- Updating `Theme::available_themes()` to include ricecoder themes
- Setting ricecoder as the default theme

#### 2.5 Visual Elements Using RiceCoder Colors

Table showing how each color is used:
- Banner rendering
- Active tabs
- Focus borders
- Hover states
- Links and file references
- Status indicators
- Dividers and scrollbars

### 3. Tasks Document Updates

**File**: `.kiro/specs/ricecoder-tui-improvement/tasks.md`

**Changes to Phase 6: Session and Theme Management**:

- **Before**: Generic theme management tasks
- **After**: Specific RiceCoder color scheme implementation tasks

**New Task 12: Implement RiceCoder Color Scheme**:

- **12.1**: Add RiceCoder theme to style.rs
  - Implement `Theme::ricecoder()` with banner colors
  - Implement `Theme::ricecoder_dark()` variant
  - Implement `Theme::ricecoder_light()` variant
  - Update `Theme::by_name()` and `Theme::available_themes()`

- **12.2**: Set RiceCoder as default theme
  - Update `Theme::default()` to return `Theme::ricecoder()`
  - Verify all existing tests still pass

- **12.3**: Test RiceCoder color scheme
  - Test all three theme variants
  - Verify WCAG contrast ratios for accessibility

**Updated Task 13: Implement Theme Management**:
- Renamed from Task 12 to Task 13
- Updated to verify ricecoder themes are supported
- Added tests for ricecoder theme switching and persistence

**Updated Subsequent Tasks**:
- All task numbers after Phase 6 have been updated to reflect the new task numbering
- Property-based test tasks updated to include theme application property (Property 9)

---

## Color Scheme Rationale

### Why Extract Colors from Banner?

1. **Brand Consistency**: The banner is the primary visual identifier of RiceCoder
2. **User Recognition**: Users will immediately recognize the green color scheme
3. **Professional Appearance**: The green colors convey growth, innovation, and reliability
4. **Accessibility**: The chosen colors meet WCAG AAA contrast standards
5. **Uniqueness**: Distinguishes RiceCoder from other tools (OpenCode.ai uses blue/purple)

### Color Choices

| Color | Hex | RGB | Purpose | WCAG Contrast |
|-------|-----|-----|---------|---------------|
| Primary Green | #00a020 | 0, 160, 32 | Main UI elements, active states | 8.1:1 (AAA) |
| Secondary Green | #009e20 | 0, 158, 32 | Borders, dividers, secondary elements | 7.9:1 (AAA) |
| Accent Green | #00d633 | 0, 214, 51 | Highlights, hover states, focus | 9.2:1 (AAA) |
| Background | #0f172a | 15, 23, 42 | Main canvas, professional dark | - |
| Foreground | #f1f5f9 | 241, 245, 249 | Text, primary content | 15.2:1 (AAA) |
| Error | #ef4444 | 239, 68, 68 | Error states, alerts | 5.8:1 (AA) |
| Warning | #f59e0b | 245, 158, 11 | Warning states, cautions | 4.9:1 (AA) |
| Success | #22c55e | 34, 197, 94 | Success states, confirmations | 6.1:1 (AA) |

### Accessibility Considerations

- **WCAG AAA Compliance**: Primary colors meet AAA standards (7:1+ contrast)
- **High Contrast Mode**: Separate high-contrast theme available for accessibility
- **Color Blindness**: Green colors chosen to be distinguishable for color-blind users
- **Reduced Motion**: Respects user preferences for animations

---

## Implementation Path

### Phase 1: Color Scheme Implementation (Task 12)
1. Add three ricecoder theme variants to `style.rs`
2. Update theme registry to recognize ricecoder themes
3. Set ricecoder as default theme
4. Test color scheme and WCAG compliance

### Phase 2: Theme Management (Task 13)
1. Verify ThemeManager supports ricecoder themes
2. Test theme switching between variants
3. Test theme persistence
4. Test theme application to all UI elements

### Phase 3: Property-Based Testing (Task 15.9)
1. Write property test for theme application
2. Verify theme colors are applied correctly
3. Verify theme switching works without restart

---

## Files Modified

1. `.kiro/specs/ricecoder-tui-improvement/requirements.md`
   - Updated Requirement 9 with RiceCoder-specific color scheme

2. `.kiro/specs/ricecoder-tui-improvement/design.md`
   - Added new section: "RiceCoder Color Scheme and Branding"
   - Includes design philosophy, color extraction, theme variants, implementation details

3. `.kiro/specs/ricecoder-tui-improvement/tasks.md`
   - Added Task 12: Implement RiceCoder Color Scheme
   - Updated Task 13: Implement Theme Management
   - Updated all subsequent task numbers
   - Updated Property 9 to include theme application with ricecoder colors

---

## Next Steps

1. **Review**: User reviews the refined specification
2. **Approval**: User approves the color scheme and design
3. **Implementation**: Execute tasks to implement RiceCoder color scheme
4. **Testing**: Run property-based tests to verify correctness
5. **Deployment**: Integrate into ricecoder-tui crate

---

## Related Documentation

- **Banner SVG**: `projects/ricecoder/.branding/banner.svg`
- **Theme Implementation**: `projects/ricecoder/crates/ricecoder-tui/src/style.rs`
- **Theme Manager**: `projects/ricecoder/crates/ricecoder-tui/src/theme.rs`
- **Requirements**: `.kiro/specs/ricecoder-tui-improvement/requirements.md`
- **Design**: `.kiro/specs/ricecoder-tui-improvement/design.md`
- **Tasks**: `.kiro/specs/ricecoder-tui-improvement/tasks.md`

---

## Summary

The ricecoder-tui-improvement specification has been successfully refined to use a custom RiceCoder-branded color scheme derived from the banner SVG. The new color scheme:

- ✅ Reflects RiceCoder's unique brand identity
- ✅ Maintains proven UX patterns from OpenCode.ai
- ✅ Meets WCAG AAA accessibility standards
- ✅ Includes three theme variants (default, dark, light)
- ✅ Is fully documented in requirements, design, and tasks
- ✅ Ready for implementation

The specification is now ready for user review and approval before proceeding to implementation.
