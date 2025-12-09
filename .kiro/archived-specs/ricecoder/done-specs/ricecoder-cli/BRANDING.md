# RiceCoder Branding Assets

**Location**: `projects/ricecoder/.branding/`

---

## Naming Convention

| Context | Name | Usage |
|---------|------|-------|
| **Binary/Command** | `rice` | `rice init`, `rice chat`, `rice gen` |
| **Package/Crate** | `ricecoder` | `cargo install ricecoder` |
| **Branded Prompt** | `r[` | Terminal prompts: `r[ > ` |
| **Full Name** | `RiceCoder` | Documentation, README, marketing |
| **Visual Identity** | `r[` or `rice[` | ASCII art, logos |

### Examples

```bash
# Command usage
$ rice init
$ rice chat
$ rice gen --spec my-feature

# Terminal prompt (branded)
r[ > What would you like to build?
r[ > Analyzing your project...

# Package installation
$ cargo install ricecoder
```

---

## Available Assets

### SVG Files (for docs, web, terminals with image support)

| File | Purpose |
|------|---------|
| `logo.svg` | Main logo |
| `mini.logo.svg` | Small logo variant |
| `banner.svg` | Full banner with logo + name |
| `mini.banner.svg` | Compact banner |
| `name.svg` | Text-only "ricecoder" |
| `all.svg` | All variants combined |

### ASCII Art (for terminal display)

| File | Purpose | Best For |
|------|---------|----------|
| `Ascii1.txt` | Stylized "r" logo | Startup splash, compact display |
| `Ascii2.txt` | Full "ricecoder" text | Wide banners, README |
| `Ascii3.txt` | "r" in rounded box | App icon representation |

### Font

| Folder | Purpose |
|--------|---------|
| `Terminus/` | Terminal font for consistent display |

---

## Usage Guidelines

### Terminal Startup Banner

Use `Ascii1.txt` (the "r" logo) for:
- `rice` command startup
- Chat mode header
- Compact displays

```
                        ▓▓▓▓▓▓▓▓▓▓▓▓▓▓
                        ▓▓▓▓▓▓▓▓▓▓▓▓▓▓
                        ▓▓▓▓▓▓        
▓▓▓▓▓▓  ▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓ ▓▓▓▓▓▓        
▓▓▓▓▓▓ ▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓ ▓▓▓▓▓▓        
▓▓▓▓▓▓▓▓▓▓▓             ▓▓▓▓▓▓        
▓▓▓▓▓▓▓▓▓               ▓▓▓▓▓▓        
▓▓▓▓▓▓▓                 ▓▓▓▓▓▓        
▓▓▓▓▓▓                  ▓▓▓▓▓▓        
...
```

### README / Documentation

Use `Ascii2.txt` (full text) or SVG files for:
- README.md header
- Documentation pages
- Marketing materials

### Markdown Files

Reference SVG files:
```markdown
![RiceCoder Logo](projects/ricecoder/.branding/logo.svg)
![RiceCoder Banner](projects/ricecoder/.branding/banner.svg)
```

### Terminals with Image Support (iTerm2, Kitty, etc.)

Can display SVG/PNG directly using:
- iTerm2 inline images
- Kitty graphics protocol
- Sixel graphics

---

## Future Improvements

### ASCII Art Enhancements (TODO)

- [ ] Create smaller ASCII variants (40-char width)
- [ ] Add color-coded ASCII versions
- [ ] Create animated ASCII for loading states
- [ ] Generate ASCII from SVG programmatically

### Terminal Detection

The CLI should detect terminal capabilities:
1. **Full graphics**: Display SVG/PNG (iTerm2, Kitty)
2. **Unicode support**: Display block characters (▓)
3. **Basic ASCII**: Fallback to simple text

---

## Integration Points

### ricecoder-cli

- Display ASCII logo on `rice` startup
- Show banner in `rice chat` header
- Use in `rice --version` output
- Use `r[ >` as the branded prompt in interactive modes

### ricecoder-tui

- Display logo in TUI header
- Use in splash screen
- Show in about dialog

### Documentation

- Use SVG in README.md
- Use in generated docs
- Include in release notes

