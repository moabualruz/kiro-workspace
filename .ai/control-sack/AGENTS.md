# Control Sack - AI Steering Configuration

> **Purpose:** Central steering and governance for AI agents in this workspace.
> **Parent:** See `.ai/AGENTS.md` for SSD workflow and spec management.

---

## Structure

```
.ai/control-sack/
├── AGENTS.md          # This file - control-sack overview
├── product.md         # Product steering rules
├── structure.md       # Project structure steering
├── tech.md            # Technology steering
└── grains/            # Detailed steering rules
    ├── AGENTS.md      # Grains-specific guidance
    ├── index.md       # Full steering catalog
    └── *.md           # Individual steering documents
```

---

## Authority Hierarchy

| Priority | Source | Scope |
|----------|--------|-------|
| 1 | `.ai/control-sack/grains/` | Detailed implementation steering |
| 2 | `.ai/control-sack/*.md` | High-level product/tech steering |
| 3 | `learning/` | Domain knowledge and best practices |
| 4 | User override | Explicit instructions |

---

## Key Files

### High-Level Steering (control-sack root)
- **product.md** - Product direction and priorities
- **structure.md** - Project organization rules
- **tech.md** - Technology stack and constraints

### Detailed Steering (grains/)
- **index.md** - Full catalog of all steering documents
- **development-*.md** - Development workflow steering
- **quality-*.md** - Code quality steering
- **operations-*.md** - Operational steering
- **architecture-*.md** - Architecture steering
- **governance-*.md** - Workspace governance

---

## Usage

1. **Before any work:** Check `grains/index.md` for applicable steering
2. **For product decisions:** Check `product.md`
3. **For structure questions:** Check `structure.md`
4. **For tech choices:** Check `tech.md`

---

## Reference

- **Root AGENTS.md** - Core agent identity and rules
- **.ai/AGENTS.md** - SSD workflow and spec management
- **grains/index.md** - Complete steering catalog
