---
inclusion: always
---

# Technology Stack

## Configuration

- **Editor**: Visual Studio Code with Kiro extension
- **Platform**: Windows (win32)
- **Shell**: CMD

## Model Context Protocol (MCP)

The workspace uses MCP for extended AI capabilities:

- **MCP Configuration**: Located at `~/.kiro/settings/mcp.json` (user-level)
- **Active Servers**: 
  - `fetch`: Provides web fetching capabilities via `mcp-server-fetch`

## Common Commands

Since this is primarily a configuration workspace, most operations are done through the Kiro interface:

- **MCP Management**: Use Command Palette → Search "MCP" for server management
- **Reconnect MCP Servers**: Available from MCP Server view in Kiro feature panel
- **File Operations**: Standard Windows CMD commands (`dir`, `type`, `copy`, etc.)

## Development Notes

- MCP servers auto-reconnect on configuration changes
- The `uvx` command is used to run MCP servers (requires `uv` Python package manager)
