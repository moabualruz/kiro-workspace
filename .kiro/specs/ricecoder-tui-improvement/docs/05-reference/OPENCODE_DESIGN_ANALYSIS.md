# OpenCode.ai TUI Design Analysis

**Date**: December 10, 2025
**Purpose**: Visual design reference extracted from OpenCode.ai video frames

---

## Overview

This document analyzes the OpenCode.ai TUI design based on 50 video frames. The analysis informs RiceCoder's TUI improvement specification while maintaining RiceCoder's unique branding.

---

## Key Design Patterns Observed

### 1. Layout Structure

**OpenCode.ai Layout**:
- **Top**: Logo/branding area (minimal, clean)
- **Middle**: Large chat/content area (primary focus)
- **Bottom**: Input area with prompt
- **Right Side**: Optional sidebar for navigation/context
- **Status Bar**: Bottom line with mode, connection, model info

**RiceCoder Adaptation**:
- Use RiceCoder banner (SVG) instead of OpenCode.ai logo
- Maintain similar proportions (70% chat, 20% input, 10% status)
- Add file tree sidebar for project navigation
- Keep status bar for mode/connection/model display

### 2. Color Scheme

**OpenCode.ai Colors**:
- Dark background (near black, ~#0a0a0a)
- Cyan/teal accents for highlights
- Green for success/positive actions
- Red for errors/warnings
- White/light gray for text
- Subtle borders and separators

**RiceCoder Adaptation**:
- Use RiceCoder brand colors (primary: cyan/teal)
- Dark theme by default (matches OpenCode.ai)
- Support light theme as alternative
- Maintain high contrast for accessibility

### 3. Typography

**OpenCode.ai Typography**:
- Monospace font for code and terminal
- Clean, readable font sizes
- Consistent line height for readability
- Subtle text shadows for depth

**RiceCoder Adaptation**:
- Use monospace font (Courier New, Consolas, or Monaco)
- Maintain readable font sizes (12-14pt)
- Consistent line height (1.5x)
- No text shadows (keep it simple)

### 4. Input Area

**OpenCode.ai Input**:
- Multi-line text input
- Prompt indicator (">")
- Character count display
- Syntax highlighting for code blocks
- Support for special prefixes (@, !, /)

**RiceCoder Adaptation**:
- Multi-line textarea with vim keybindings
- Prompt indicator (">")
- Character/line count
- Syntax highlighting
- Support for @, !, / prefixes

### 5. Message Display

**OpenCode.ai Messages**:
- Sender identification (User, Assistant, System)
- Timestamp for each message
- Code blocks with syntax highlighting
- Markdown rendering
- Image display with sixel support
- Scrollable history

**RiceCoder Adaptation**:
- Show sender, timestamp, content
- Code blocks with syntax highlighting
- Markdown rendering
- Image display
- Scrollable chat history

### 6. Command Palette

**OpenCode.ai Commands**:
- Slash commands (/, followed by command name)
- Command palette shows available commands
- Keyboard shortcuts (Ctrl+X prefix)
- Help text for each command

**RiceCoder Adaptation**:
- Implement slash commands (/help, /models, /exit, etc.)
- Show command palette on /
- Keyboard shortcuts with Ctrl+X prefix
- Help text for each command

### 7. Status Bar

**OpenCode.ai Status Bar**:
- Mode indicator (Chat, Command, etc.)
- Connection status (Connected, Disconnected)
- Model name (e.g., "gpt-4")
- Session name
- Right-aligned information

**RiceCoder Adaptation**:
- Mode indicator
- Connection status
- Model name
- Session name
- Right-aligned info

### 8. Animations and Transitions

**OpenCode.ai Animations**:
- Smooth scrolling
- Fade-in for new messages
- Cursor blinking in input
- Subtle transitions between modes
- Progress indicators for long operations

**RiceCoder Adaptation**:
- Smooth scrolling (configurable)
- Fade-in for new messages (optional)
- Cursor blinking
- Subtle transitions
- Progress indicators

---

## Visual Hierarchy

### Primary Elements (Highest Priority)
1. Chat/content area (70% of screen)
2. Input area (20% of screen)
3. Status bar (10% of screen)

### Secondary Elements
1. File tree sidebar (optional, collapsible)
2. Command palette (modal, appears on demand)
3. Help dialog (modal, appears on demand)

### Tertiary Elements
1. Scroll indicators
2. Character count
3. Connection status

---

## Interaction Patterns

### Text Input
- Multi-line support
- Vim keybindings (hjkl navigation, etc.)
- Tab completion for commands
- History navigation (up/down arrows)

### Navigation
- Tab/Shift+Tab for focus navigation
- Arrow keys for scrolling
- Page Up/Page Down for large scrolls
- Ctrl+Home/Ctrl+End for jump to start/end

### Commands
- Slash commands (/, followed by name)
- Keyboard shortcuts (Ctrl+X prefix)
- Command palette (shows available commands)
- Help text (Ctrl+X H)

### File References
- @ prefix for file references
- Fuzzy file search
- File content inclusion in prompt

### Bash Commands
- ! prefix for bash commands
- Output capture and display
- Error handling

---

## Design Principles

### 1. Clarity
- Clear visual hierarchy
- Obvious interactive elements
- Consistent styling
- Readable typography

### 2. Efficiency
- Keyboard-first design
- Quick access to common commands
- Minimal mouse usage
- Fast response times

### 3. Accessibility
- High contrast colors
- Keyboard navigation
- Screen reader support
- Customizable themes

### 4. Consistency
- Consistent styling across all areas
- Predictable behavior
- Standard keyboard shortcuts
- Familiar patterns

### 5. Simplicity
- Minimal visual clutter
- Clean layout
- Focused content
- Distraction-free interface

---

## Implementation Recommendations

### Phase 1: Core Layout
1. Implement banner area with RiceCoder branding
2. Implement chat area with scrolling
3. Implement input area with multi-line support
4. Implement status bar

### Phase 2: Styling
1. Apply dark theme by default
2. Implement color scheme
3. Add syntax highlighting
4. Implement animations (optional)

### Phase 3: Interactions
1. Implement keyboard navigation
2. Implement slash commands
3. Implement keyboard shortcuts
4. Implement file references and bash commands

### Phase 4: Polish
1. Add help dialogs
2. Implement command palette
3. Add progress indicators
4. Implement theme switching

---

## RiceCoder-Specific Adaptations

### Branding
- Use RiceCoder banner (SVG) instead of OpenCode.ai logo
- Use RiceCoder color scheme (cyan/teal primary)
- Maintain RiceCoder's unique identity

### Features
- Add file tree sidebar for project navigation
- Add spec-driven development features
- Add provider flexibility (Zen, OpenAI, Anthropic, etc.)
- Add session management

### Accessibility
- Maintain existing accessibility features
- Add screen reader support
- Add high contrast mode
- Add keyboard-only navigation

---

## Visual Design Checklist

Before implementing TUI improvements:

- [ ] Layout matches OpenCode.ai proportions (70/20/10)
- [ ] Color scheme uses RiceCoder branding
- [ ] Typography is readable and consistent
- [ ] Input area supports multi-line and special prefixes
- [ ] Messages display sender, timestamp, content
- [ ] Command palette shows available commands
- [ ] Status bar displays mode, connection, model, session
- [ ] Keyboard navigation is intuitive
- [ ] Animations are smooth and optional
- [ ] Accessibility features are implemented

---

## Screenshots Reference

The following frames from the OpenCode.ai video are available for reference:
- Frames 1-10: Initial startup and banner
- Frames 11-20: Chat interaction and message display
- Frames 21-30: Command palette and slash commands
- Frames 31-40: File references and bash commands
- Frames 41-50: Theme switching and settings

Location: `.kiro/specs/ricecoder-tui-improvement/opencode-tui-screenshots/`

---

## Next Steps

1. Review the OpenCode.ai screenshots
2. Identify design patterns to adopt
3. Adapt patterns for RiceCoder branding
4. Implement layout and styling
5. Add interactions and commands
6. Polish and refine

