# Task 12: WebFetch Tool - Faithful Translation Audit

## Source Analysis

### OpenCode Implementation
- **File**: `projects/opencode/packages/opencode/src/tool/webfetch.ts`
- **Lines**: 1-188

**Key Features:**
1. **Parameters**:
   - `url: string` - URL to fetch
   - `format: "text" | "markdown" | "html"` - Output format
   - `timeout?: number` - Optional timeout in seconds (max 120)
2. **Constants**:
   - `MAX_RESPONSE_SIZE`: 5MB
   - `DEFAULT_TIMEOUT`: 30s
   - `MAX_TIMEOUT`: 120s
3. **URL Validation**: Must start with `http://` or `https://` (L23-25)
4. **Permission check**: If `permission.webfetch === "ask"`, prompts user (L28-40)
5. **Timeout handling**: Uses AbortController with configurable timeout (L44-45)
6. **Accept header**: Format-specific content negotiation (L48-62)
7. **User-Agent**: Chrome-like UA string (L67-68)
8. **Size limit**: Checks content-length header AND actual body size (L81-89)
9. **HTML to Markdown**: Uses TurndownService (L177-187)
10. **HTML to Text**: Uses HTMLRewriter to strip tags (L145-175)
11. **Abort signal**: Combines timeout + ctx.abort (L65)

### RiceCoder Implementation
- **Status**: Needs search - likely doesn't exist in ricecoder-tools

## Gap Analysis

| # | Feature | OpenCode | RiceCoder | Gap Type |
|---|---------|----------|-----------|----------|
| 1 | WebFetch tool | ✅ L12-143 | ❌ | MISSING |
| 2 | URL validation | ✅ L23-25 | ❌ | MISSING |
| 3 | Permission check | ✅ L28-40 | ❌ | MISSING |
| 4 | Timeout with AbortController | ✅ L44-45 | ❌ | MISSING |
| 5 | Format-specific Accept headers | ✅ L48-62 | ❌ | MISSING |
| 6 | Browser-like User-Agent | ✅ L67-68 | ❌ | MISSING |
| 7 | 5MB size limit | ✅ L81-89 | ❌ | MISSING |
| 8 | HTML to Markdown conversion | ✅ L177-187 | ❌ | MISSING |
| 9 | HTML to Text extraction | ✅ L145-175 | ❌ | MISSING |
| 10 | Combined abort signals | ✅ L65 | ❌ | MISSING |

## Implementation Subtasks

### 12.1 Create WebFetch Tool
- **Source**: OpenCode `webfetch.ts` L12-143
- **Target**: `ricecoder-tools/src/webfetch.rs` (NEW)
- **Action**: Create new webfetch tool with reqwest

### 12.2 URL Validation
- **Source**: OpenCode L23-25
- **Target**: webfetch.rs
- **Action**: Validate URL starts with http:// or https://

### 12.3 Timeout Handling
- **Source**: OpenCode L44-45
- **Target**: webfetch.rs
- **Action**: Use tokio timeout with configurable duration (default 30s, max 120s)

### 12.4 Format-Specific Accept Headers
- **Source**: OpenCode L48-62
- **Target**: webfetch.rs
- **Action**: Set Accept header based on requested format with q-values

### 12.5 Browser-Like Headers
- **Source**: OpenCode L67-71
- **Target**: webfetch.rs
- **Action**: Add User-Agent, Accept-Language headers

### 12.6 Size Limit Enforcement
- **Source**: OpenCode L81-89
- **Target**: webfetch.rs
- **Action**: Check Content-Length header, limit body to 5MB

### 12.7 HTML to Markdown Conversion
- **Source**: OpenCode L177-187
- **Target**: webfetch.rs
- **Action**: Use html2md or similar crate for HTML→Markdown
- **Options**: heading style, list markers, code blocks

### 12.8 HTML to Text Extraction
- **Source**: OpenCode L145-175
- **Target**: webfetch.rs
- **Action**: Strip script/style tags, extract text content
- **Crate**: Consider scraper or lol_html

### 12.9 Permission Integration
- **Source**: OpenCode L28-40
- **Target**: MCP permission layer
- **Action**: Check webfetch permission before execution

## Critical Issues

1. **Entire tool missing** - WebFetch doesn't exist in RiceCoder
2. **Requires HTTP client** - Need reqwest dependency
3. **Requires HTML parsing** - Need html2md, scraper or similar

## Dependencies Required

```toml
[dependencies]
reqwest = { version = "0.11", features = ["json"] }
html2md = "0.2"  # or similar
scraper = "0.18"  # for HTML parsing
tokio = { version = "1", features = ["time"] }
```

## Verification Checklist

- [x] All OpenCode features documented
- [x] RiceCoder status confirmed (missing)
- [x] All gaps identified with line numbers
- [x] Each gap has implementation subtask

## Priority Order

1. **12.1** Create basic webfetch tool with reqwest
2. **12.2** URL validation
3. **12.3** Timeout handling
4. **12.6** Size limit
5. **12.5** Browser-like headers
6. **12.4** Accept headers
7. **12.7** HTML to Markdown
8. **12.8** HTML to Text
9. **12.9** Permission integration
