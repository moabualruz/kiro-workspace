# RiceGrep Skills Index

This directory contains detailed skill documentation for all RiceGrep tools. Each skill file provides comprehensive guidance on when and how to use specific RiceGrep capabilities.

## Available Skills

### Core File Operations
- **[rice_read.skill.md](rice_read.skill.md)** - Read file contents with optional line ranges
- **[rice_edit.skill.md](rice_edit.skill.md)** - Perform exact string replacements in files
- **[rice_list.skill.md](rice_list.skill.md)** - List directory contents with ignore awareness

### Search and Discovery
- **[rice_grep.skill.md](rice_grep.skill.md)** - Search file contents using regular expressions
- **[rice_glob.skill.md](rice_glob.skill.md)** - Find files by glob pattern with ignore awareness
- **[rice_nl_search.skill.md](rice_nl_search.skill.md)** - Natural-language search with opt-in answer generation

### Advanced Features
- **[rice_index.skill.md](rice_index.skill.md)** - Index management and optimization
- **[rice_watch.skill.md](rice_watch.skill.md)** - File system monitoring and change detection

## Usage Guidelines

### Tool Priority Order
1. **rice_read** - Always read files before editing or searching
2. **rice_grep** - For content-based searches within files
3. **rice_glob** - For file discovery by name patterns
4. **rice_nl_search** - For semantic or conceptual searches
5. **rice_edit** - For making changes to files
6. **rice_list** - For directory exploration

### Best Practices
- Use absolute paths whenever possible
- Read files before editing to understand current content
- Combine search tools for complex discovery tasks
- Leverage natural language search for conceptual queries
- Use index management for performance optimization

## Integration with Tool Usage Preferences

These skills are referenced in the [Tool Usage Preferences Steering](../steering/tool-usage-preferences-steering.md), which establishes RiceGrep tools as the primary choice for file operations, with specific guidance on when to use each tool over alternatives.

### Key Preferences
- **RiceGrep tools take precedence** over all other tools for operations they support
- **MCP protocol tools** are secondary when RiceGrep equivalents exist
- **Direct CLI tools** are last resort (find, grep, cat, etc.)
- **Web search tools** remain available for external information needs

## Learning Resources

Each skill file includes:
- When to use the skill
- Detailed usage instructions
- MCP and CLI examples
- Parameter documentation
- Common use cases
- Performance considerations

For questions about specific tools, refer to the individual skill files. For general tool selection guidance, see the [Tool Usage Preferences Steering](../steering/tool-usage-preferences-steering.md).