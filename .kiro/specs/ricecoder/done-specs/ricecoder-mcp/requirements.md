# MCP Integration - Requirements

**Status**: ACTIVE DEVELOPMENT

**Date**: December 1, 2025

**Purpose**: Define requirements for Model Context Protocol (MCP) integration

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

MCP Integration enables RiceCoder to extend its capabilities through the Model Context Protocol, allowing custom tools, service integrations, and external API access without modifying core code.

**Related OpenCode Features**: [OpenCode Tools Documentation](https://opencode.ai/docs/tools/)

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **MCP**: Model Context Protocol - a protocol for extending agents with custom tools and services
- **MCP Server**: External service providing tools via MCP protocol
- **Tool**: A function that an agent can invoke to perform actions
- **Tool Registration**: Process of registering a tool with the agent system
- **Tool Execution**: Process of executing a tool and returning results
- **Tool Marshaling**: Converting tool inputs/outputs to/from protocol format

## Implementation Infrastructure

This spec leverages existing RiceCoder infrastructure to maximize reusability:

- **ricecoder-storage**: Provides configuration loading, parsing (YAML/JSON/Markdown), validation, and hot-reload support via file watching
- **ricecoder-files**: Provides file management and I/O operations
- **ricecoder-permissions**: Provides permission checking and enforcement
- **ricecoder-agents**: Provides agent integration and tool invocation
- **ricecoder-storage** dependencies: serde_yaml, serde_json, pulldown-cmark, notify (file watching)

---

## Requirements

### Requirement 1: MCP Server Support

**User Story**: As a developer, I want to integrate external services via MCP servers, so that I can extend RiceCoder with custom tools without modifying core code.

#### Acceptance Criteria

1. WHEN an MCP server is configured THEN the system SHALL discover and register all available tools
2. WHEN a tool is invoked THEN the system SHALL marshal inputs to MCP format and execute the tool
3. WHEN a tool execution completes THEN the system SHALL unmarshal outputs and return results to the agent
4. WHEN an MCP server becomes unavailable THEN the system SHALL handle the error gracefully and report to the user
5. WHEN multiple MCP servers are configured THEN the system SHALL manage all servers and prevent naming conflicts

### Requirement 2: Custom Tool Definition

**User Story**: As a developer, I want to define custom tools in configuration, so that I can add simple tools without creating an MCP server.

#### Acceptance Criteria

1. WHEN a custom tool is defined in configuration THEN the system SHALL register it with the agent system
2. WHEN a custom tool is invoked THEN the system SHALL execute the defined function
3. WHEN a custom tool fails THEN the system SHALL handle the error and report to the user
4. WHEN custom tools are defined in JSON THEN the system SHALL parse and validate the configuration
5. WHEN custom tools are defined in Markdown THEN the system SHALL parse and validate the configuration

### Requirement 3: Tool Permissions

**User Story**: As a user, I want to control which tools agents can access, so that I can prevent unauthorized tool usage.

#### Acceptance Criteria

1. WHEN a tool permission is set to "allow" THEN the agent SHALL execute the tool without asking
2. WHEN a tool permission is set to "ask" THEN the system SHALL prompt the user before executing the tool
3. WHEN a tool permission is set to "deny" THEN the agent SHALL not be able to execute the tool
4. WHEN wildcard patterns are used THEN the system SHALL match multiple tools with a single permission rule
5. WHEN per-agent permissions override global permissions THEN the system SHALL use the per-agent setting

### Requirement 4: Tool Discovery and Documentation

**User Story**: As a user, I want to discover available tools and understand their capabilities, so that I can use them effectively.

#### Acceptance Criteria

1. WHEN tools are registered THEN the system SHALL maintain a registry of all available tools
2. WHEN a tool is queried THEN the system SHALL return the tool's description, parameters, and return type
3. WHEN the user requests help THEN the system SHALL display all available tools and their descriptions
4. WHEN a tool's documentation is requested THEN the system SHALL display detailed information about the tool
5. WHEN tools are listed THEN the system SHALL organize them by category or MCP server

### Requirement 5: Error Handling and Recovery

**User Story**: As a user, I want robust error handling for tool execution, so that failures don't crash the system.

#### Acceptance Criteria

1. WHEN a tool execution fails THEN the system SHALL catch the error and report it to the user
2. WHEN an MCP server crashes THEN the system SHALL attempt to reconnect or report the failure
3. WHEN a tool times out THEN the system SHALL interrupt execution and report the timeout
4. WHEN invalid tool parameters are provided THEN the system SHALL validate and report the error
5. WHEN a tool returns invalid output THEN the system SHALL validate and report the error

---

## Non-Functional Requirements

### Performance

- Tool execution SHALL complete in < 5 seconds
- Tool discovery SHALL complete in < 1 second
- MCP server connection SHALL establish in < 2 seconds

### Reliability

- Tool execution failures SHALL not crash the system
- MCP server disconnections SHALL be handled gracefully
- Tool registry SHALL persist across sessions

### Security

- Tool permissions SHALL be enforced for all tool executions
- Tool inputs SHALL be validated before execution
- Tool outputs SHALL be sanitized before returning to agent

### Usability

- Tool discovery SHALL be intuitive and discoverable
- Tool documentation SHALL be clear and comprehensive
- Error messages SHALL be helpful and actionable

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **OpenCode Tools**: https://opencode.ai/docs/tools/
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Permissions System**: `.kiro/specs/ricecoder-permissions/requirements.md`

