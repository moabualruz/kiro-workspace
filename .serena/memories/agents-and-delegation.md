# Agent System and Delegation

## Available Agents (from system prompt)

| Agent | Purpose | When to Use |
|-------|---------|-------------|
| **explore** | Contextual codebase search | Finding code patterns, module discovery |
| **librarian** | External docs, OSS examples | Unfamiliar libraries, official docs |
| **oracle** | Architecture, deep reasoning | Complex decisions, debugging failures |
| **frontend-ui-ux-engineer** | Visual UI/UX work | Styling, layout, animations |
| **document-writer** | Documentation | README, API docs, guides |
| **multimodal-looker** | Analyze media files | PDFs, images, diagrams |

## Tool Priority (from AGENTS.md)

1. **Serena MCP tools** - Sole source of truth for codebase
2. **Other MCP tools** - Standardized and consistent
3. **Application tools** - If MCP doesn't cover need
4. **CLI commands** - Last resort

## Serena Tools

### Code Navigation
- `find_symbol`: Find symbol by name path
- `find_referencing_symbols`: Find all references
- `get_symbols_overview`: File symbol outline
- `search_for_pattern`: Regex pattern search

### Code Modification
- `replace_symbol_body`: Replace symbol definition
- `insert_after_symbol`: Insert after a symbol
- `insert_before_symbol`: Insert before a symbol
- `rename_symbol`: Rename across codebase

### Project Understanding
- `list_dir`: Directory listing
- `find_file`: Find by file mask
- `check_onboarding_performed`: Check if onboarded
- `onboarding`: Run onboarding

### Reasoning
- `think_about_collected_information`: After searching
- `think_about_task_adherence`: Before code changes
- `think_about_whether_you_are_done`: At task end

### Memory
- `write_memory`: Save info for future
- `read_memory`: Retrieve saved info
- `list_memories`: List available memories
- `edit_memory`: Modify existing memory

## Delegation Guidelines

### Use Explore Agent
- Multiple search angles needed
- Unfamiliar module structure
- Cross-layer pattern discovery

### Use Librarian Agent
- External library documentation
- OSS implementation examples
- Best practices from community

### Use Oracle Agent
- After 2+ failed fix attempts
- Complex architectural decisions
- Security/performance concerns

### Use Frontend Agent
- Color, spacing, layout changes
- Typography, animations
- Responsive design work
