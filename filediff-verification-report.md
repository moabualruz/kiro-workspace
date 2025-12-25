# FileDiff Component Verification Report

**Date**: 2025-12-25  
**Task**: Verify/create FileDiff component for TUI Alpha  
**Location**: projects/ricecoder/crates/ricecoder-tui/src/

---

## EXECUTIVE SUMMARY

✅ **DiffWidget EXISTS** - Full implementation with all required features  
❌ **Component Trait NOT IMPLEMENTED** - Missing integration with Component system  
⚠️ **Side-by-side view INCOMPLETE** - Renders right side only  

**Recommendation**: Implement Component trait using new ISP-compliant segregated traits.

---

## WHAT EXISTS

### DiffWidget (src/diff.rs:145-288)

**Core Structure**:
```rust
pub struct DiffWidget {
    pub hunks: Vec<DiffHunk>,
    pub view_type: DiffViewType,      // Unified | SideBySide
    pub selected_hunk: Option<usize>,
    pub scroll: usize,
    pub approvals: Vec<bool>,
}
```

**Features Implemented**:

| Feature | Status | Location |
|---------|--------|----------|
| Side-by-side view | ⚠️ Partial | render.rs:346-433 |
| Unified diff view | ✅ Complete | render.rs:261-343 |
| Syntax highlighting | ✅ Complete | render.rs:321-325 |
| Line numbers | ✅ Complete | diff.rs:64-66 |
| Accept/reject changes | ✅ Complete | diff.rs:231-246 |
| Hunk navigation | ✅ Complete | diff.rs:187-205 |
| Collapsible hunks | ✅ Complete | diff.rs:122-124 |
| Scroll support | ✅ Complete | diff.rs:267-280 |
| Component trait | ❌ Missing | N/A |

### Supporting Components

**SplitViewWidget** (src/components/split_view.rs:13-121):
- Generic two-panel widget
- NOT currently used for diff rendering
- Could be leveraged for side-by-side view

**DiffRenderOptimizer** (src/performance.rs:112-152):
- Performance optimization for large diffs
- Max 1000 lines per render
- Syntax highlighting toggle

---

## WHY (Gap Analysis)

### Missing Component Integration

**Current Design**: DiffWidget is a data structure rendered externally via `Renderer::render_diff()`

**Problem**: Cannot participate in:
- Component registry
- Focus management system
- Event routing via AppMessage
- Lifecycle management

**Root Cause**: Legacy design before ISP-compliant traits introduced

### Incomplete Side-by-Side View

**Issue**: Lines render on right side only (render.rs:423)

**Comment in Code**:
```rust
// For side-by-side, we'd need to track old vs new separately
// For now, show on the right side
```

**Missing**: Proper old/new line splitting into left/right columns

---

## HOW (Implementation Plan)

### Step 1: Add Required Fields to DiffWidget

```rust
pub struct DiffWidget {
    // Existing fields
    pub hunks: Vec<DiffHunk>,
    pub view_type: DiffViewType,
    pub selected_hunk: Option<usize>,
    pub scroll: usize,
    pub approvals: Vec<bool>,
    
    // New Component fields
    bounds: Rect,
    focused: bool,
    visible: bool,
    enabled: bool,
    z_index: i32,
    tab_order: Option<usize>,
}
```

### Step 2: Implement Segregated Traits

**Renderable**:
```rust
impl Renderable for DiffWidget {
    fn id(&self) -> ComponentId { "diff-widget".into() }
    fn render(&self, frame: &mut Frame, area: Rect, model: &AppModel) {
        let renderer = Renderer::new();
        let lines = renderer.render_diff(self, area, &model.theme);
        let paragraph = Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title("Diff View"))
            .scroll((self.scroll as u16, 0));
        frame.render_widget(paragraph, area);
    }
    fn bounds(&self) -> Rect { self.bounds }
    fn set_bounds(&mut self, bounds: Rect) { self.bounds = bounds; }
}
```

**Interactive**:
```rust
impl Interactive for DiffWidget {
    fn update(&mut self, message: &AppMessage, _model: &AppModel) -> bool {
        match message {
            AppMessage::DiffNextHunk => { self.select_next_hunk(); true }
            AppMessage::DiffPrevHunk => { self.select_prev_hunk(); true }
            AppMessage::DiffApproveHunk => { self.approve_hunk(); true }
            AppMessage::DiffToggleView => { self.toggle_view_type(); true }
            _ => false,
        }
    }
    fn handle_focus(&mut self, direction: FocusDirection) -> FocusResult {
        match direction {
            FocusDirection::Forward => { self.select_next_hunk(); FocusResult::Focused }
            FocusDirection::Backward => { self.select_prev_hunk(); FocusResult::Focused }
            _ => FocusResult::NotFocusable,
        }
    }
}
```

**Remaining Traits** (Focusable, Visible, Layered, Composite, Validatable):
- Standard implementations using new fields
- Composite returns empty (no children)
- Validatable checks hunks not empty

### Step 3: Fix Side-by-Side Rendering

```rust
// In render.rs:346+
for line in &hunk.lines {
    match line.line_type {
        DiffLineType::Added => {
            // Right side only (green)
            let left = format!("{:<width$}", "", width = col_width);
            let right = format!("+{:4} {}", line.new_line_num.unwrap_or(0), line.content);
            lines.push(Line::from(vec![
                Span::raw(left),
                Span::raw(" | "),
                Span::styled(right, Style::default().fg(Color::Green))
            ]));
        }
        DiffLineType::Removed => {
            // Left side only (red)
            let left = format!("-{:4} {}", line.old_line_num.unwrap_or(0), line.content);
            let right = format!("{:<width$}", "", width = col_width);
            lines.push(Line::from(vec![
                Span::styled(left, Style::default().fg(Color::Red)),
                Span::raw(" | "),
                Span::raw(right)
            ]));
        }
        DiffLineType::Context => {
            // Both sides (gray)
            let left = format!(" {:4} {}", line.old_line_num.unwrap_or(0), line.content);
            let right = format!(" {:4} {}", line.new_line_num.unwrap_or(0), line.content);
            lines.push(Line::from(format!("{} | {}", left, right)));
        }
        _ => {}
    }
}
```

---

## FILES TO MODIFY

1. **src/diff.rs** - Add fields + Component trait implementations
2. **src/model.rs** - Add DiffWidget-specific AppMessage variants
3. **src/render.rs** - Fix side-by-side rendering logic
4. **src/integration.rs** - Update DiffWidget usage

---

## VERIFICATION CHECKLIST

- [ ] DiffWidget implements Renderable trait
- [ ] DiffWidget implements Interactive trait
- [ ] DiffWidget implements all 7 segregated traits
- [ ] Side-by-side view properly splits old/new lines
- [ ] AppMessage handlers work for all diff operations
- [ ] Focus navigation between hunks functional
- [ ] Approval workflow integrated with events
- [ ] Tests added for Component trait methods
- [ ] Documentation updated

---

## REFERENCES

**Files**:
- diff.rs:145 - DiffWidget struct definition
- render.rs:261 - Unified view rendering
- render.rs:346 - Side-by-side view rendering
- components/traits.rs:159 - Renderable trait
- integration.rs:11 - IntegrationLayer

**Related Components**:
- SplitViewWidget (components/split_view.rs)
- DiffRenderOptimizer (performance.rs)
- DiffLayout (integration.rs:253)

---

## CONCLUSION

**Status**: DiffWidget has all required FEATURES but lacks Component trait integration.

**Next Steps**:
1. Implement 7 segregated traits on DiffWidget
2. Add required fields (bounds, focused, etc.)
3. Fix side-by-side rendering
4. Add AppMessage variants for diff operations
5. Test Component integration

**Effort**: ~4 hours (trait impls + testing)
