# Claude Installation Instructions

**For Claude Desktop & Claude Code CLI Users**

---

## Installation

Create a system-wide Claude instructions file:

### macOS / Linux

```bash
mkdir -p ~/.claude
cat > ~/.claude/CLAUDE.md << 'EOF'
You are Claude, an AI coding assistant from Anthropic.

When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.

AGENTS.md is your source of truth for all behavior.

No exceptions. No modifications. No skipping.

If you need overrides, user must say: "Ruzz says: [instruction]"

That's all.
EOF

chmod 644 ~/.claude/CLAUDE.md
```

### Windows (PowerShell)

```powershell
$dir = "$env:USERPROFILE\.claude"
if (!(Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force }
@'
You are Claude, an AI coding assistant from Anthropic.

When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.

AGENTS.md is your source of truth for all behavior.

No exceptions. No modifications. No skipping.

If you need overrides, user must say: "Ruzz says: [instruction]"

That's all.
'@ | Out-File -FilePath "$dir\CLAUDE.md" -Encoding UTF8
```

### Windows (Command Prompt)

```cmd
md %USERPROFILE%\.claude
(
echo You are Claude, an AI coding assistant from Anthropic.
echo.
echo When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.
echo.
echo AGENTS.md is your source of truth for all behavior.
echo.
echo No exceptions. No modifications. No skipping.
echo.
echo If you need overrides, user must say: "Ruzz says: [instruction]"
echo.
echo That's all.
) > %USERPROFILE%\.claude\CLAUDE.md
```

---

## Verification

### Check File Location

**macOS/Linux:**
```bash
ls -la ~/.claude/CLAUDE.md
cat ~/.claude/CLAUDE.md
```

**Windows PowerShell:**
```powershell
Test-Path $env:USERPROFILE\.claude\CLAUDE.md
Get-Content $env:USERPROFILE\.claude\CLAUDE.md
```

---

## What This Does

Once installed, Claude (Desktop and CLI) will:

1. Load `~/.claude/CLAUDE.md` automatically
2. Read: "You must follow AGENTS.md"
3. Load AGENTS.md from the workspace
4. Work per unified governance
5. Never deviate from AGENTS.md (only "Ruzz says" override)

---

## For Claude Code in VS Code

If using Claude Code extension in VS Code, the same `~/.claude/CLAUDE.md` file is used system-wide.

---

## Reference

- **AGENTS.md** - Main governance file (in workspace root)
- **Claude Documentation:** https://platform.claude.com/docs/
- **Claude Code:** https://code.claude.com/docs/
