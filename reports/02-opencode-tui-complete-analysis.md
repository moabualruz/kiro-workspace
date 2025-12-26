# OpenCode TUI Architecture - Complete Analysis

**Generated**: 2025-12-26  
**Purpose**: Comprehensive mapping of OpenCode TUI for RiceCoder migration

---

## Executive Summary

OpenCode's TUI is built on **@opentui/solid** (a Solid.js-based terminal UI framework) with a **multi-threaded architecture** (main TUI thread + backend worker thread). The system uses **nested React-style context providers** for state management, **SSE event streaming** for real-time updates, and a **command palette** pattern for user actions.

**Key Technologies**:
- **UI Framework**: @opentui/solid 0.1.63 (Solid.js for terminals)
- **State**: SolidJS stores + createSignal/createMemo
- **Backend**: Bun + Hono HTTP server (worker thread)
- **Communication**: RPC (main ↔ worker) + HTTP/SSE (worker ↔ backend)
- **Build**: Bun compile (single binary per platform)

---

## 1. Bootstrap Flow

### Entry Point Chain

```
CLI Entry (src/index.ts)
  ↓
TuiThreadCommand (thread.ts)
  ↓
Worker Spawn (worker.ts in separate thread)
  ↓ RPC call
Server Start (Bun HTTP server)
  ↓ URL returned
tui() function (app.tsx)
  ↓
Context Provider Tree (14 nested providers)
  ↓
App Component
  ↓
Route Switch (Home | Session)
```

### Key Files

| File | LOC | Purpose |
|------|-----|---------|
| `src/index.ts` | 159 | CLI entry, yargs setup, command registration |
| `src/cli/cmd/tui/thread.ts` | ~150 | Spawns worker, calls tui(), lifecycle management |
| `src/cli/cmd/tui/worker.ts` | ~200 | Backend worker (RPC server + Bun HTTP server) |
| `src/cli/cmd/tui/app.tsx` | 687 | Root component, provider tree, error boundary |

### Bootstrap Steps

1. **`index.ts`**: Parse CLI args → route to `TuiThreadCommand`
2. **`thread.ts`**:
   - Change working directory to project path
   - Spawn worker thread (`new Worker(workerPath)`)
   - Create RPC client to worker
   - Call `worker.rpc.server()` to start Bun HTTP server
   - Extract server URL
   - Read piped stdin (if present)
   - Call `tui({url, args})` to render TUI
3. **`tui()` in app.tsx**:
   - Detect terminal background color (dark/light via OSC escape codes)
   - Wrap in ErrorBoundary
   - Render provider tree
   - Call `render()` from `@opentui/solid`
4. **Providers initialize** (in dependency order)
5. **App component** registers commands, routes to Home/Session

---

## 2. Context Provider Architecture

### Provider Tree (Nesting Order)

```tsx
<ErrorBoundary>
  <ArgsProvider>              {/* CLI arguments */}
    <ExitProvider>            {/* Exit handling */}
      <KVProvider>            {/* Persistent key-value store */}
        <ToastProvider>       {/* Toast notifications */}
          <RouteProvider>     {/* Navigation state */}
            <SDKProvider>     {/* HTTP client + event bus */}
              <SyncProvider>  {/* Data sync with backend */}
                <ThemeProvider> {/* Theme resolution */}
                  <LocalProvider> {/* Agent/model/MCP state */}
                    <KeybindProvider> {/* Keybindings */}
                      <PromptStashProvider> {/* Prompt drafts */}
                        <DialogProvider> {/* Modal system */}
                          <CommandProvider> {/* Command palette */}
                            <PromptHistoryProvider> {/* Prompt history */}
                              <PromptRefProvider> {/* Prompt ref access */}
                                <App />
                              </PromptRefProvider>
                            </PromptHistoryProvider>
                          </CommandProvider>
                        </DialogProvider>
                      </PromptStashProvider>
                    </KeybindProvider>
                  </LocalProvider>
                </ThemeProvider>
              </SyncProvider>
            </SDKProvider>
          </RouteProvider>
        </ToastProvider>
      </KVProvider>
    </ExitProvider>
  </ArgsProvider>
</ErrorBoundary>
```

### Core Context Providers

| Provider | File | Purpose | State Type | Dependencies |
|----------|------|---------|------------|--------------|
| **ArgsProvider** | `context/args.tsx` | CLI arguments | `{model, agent, prompt, sessionID, continue}` | None |
| **ExitProvider** | `context/exit.tsx` | Exit handling | `onExit callback` | None |
| **KVProvider** | `context/kv.tsx` | Persistent storage | JSON file-based | Global.Path.state |
| **ToastProvider** | `ui/toast.tsx` | Toast notifications | `{stack: Toast[]}` | None |
| **RouteProvider** | `context/route.tsx` | Navigation | `{type: "home" \| "session", sessionID?, initialPrompt?}` | None |
| **SDKProvider** | `context/sdk.tsx` | HTTP + events | `{client, event, url}` | Args (URL) |
| **SyncProvider** | `context/sync.tsx` | Data sync | Session/message/part/permission stores | SDK, Exit |
| **ThemeProvider** | `context/theme.tsx` | Theme resolution | `{theme, mode, syntax}` | Sync, KV |
| **LocalProvider** | `context/local.tsx` | UI local state | Agent, model, MCP selection | Sync, Theme, KV |
| **KeybindProvider** | `context/keybind.tsx` | Keybindings | Leader key + matchers | Sync (config) |
| **DialogProvider** | `ui/dialog.tsx` | Modal system | `{stack: Dialog[]}` | None |
| **CommandProvider** | `component/dialog-command.tsx` | Command palette | `{registrations, options}` | Keybind, Dialog |
| **PromptHistoryProvider** | `component/prompt/history.tsx` | Prompt history | `{history: PromptInfo[]}` | KV |
| **PromptStashProvider** | `component/prompt/stash.tsx` | Prompt drafts | `{stash: Map<string, string>}` | KV |
| **PromptRefProvider** | `context/prompt.tsx` | Prompt access | `{current: PromptRef}` | None |

### Context Creation Pattern

```tsx
// Helper pattern used across all contexts
export const {use: useTheme, provider: ThemeProvider} = createSimpleContext({
  name: "Theme",
  init: (props) => {
    // Initialize state (SolidJS stores)
    const [store, setStore] = createStore({...})
    
    // Setup effects/listeners
    createEffect(() => {...})
    
    // Return public API
    return {
      theme: store.theme,
      setMode: (mode) => {...}
    }
  }
})
```

---

## 3. State Management

### State Architecture

OpenCode uses **SolidJS reactivity** (not React useState):

- **Signals**: `createSignal()` for simple reactive values
- **Stores**: `createStore()` for complex objects (sessions, messages)
- **Memos**: `createMemo()` for derived state
- **Effects**: `createEffect()` for side effects

### Master State Store (SyncProvider)

```typescript
// sync.tsx - THE central data store
const [store, setStore] = createStore({
  status: "loading" | "partial" | "complete",
  
  // Backend data
  provider: Provider[],               // AI providers
  agent: Agent[],                     // Available agents
  command: Command[],                 // Registered commands
  config: Config,                     // User config
  
  // Session data (keyed by sessionID)
  session: Session[],                 // All sessions (sorted by ID)
  session_status: {[sessionID]: SessionStatus},
  session_diff: {[sessionID]: FileDiff[]},
  
  // Message data (keyed by sessionID)
  message: {[sessionID]: Message[]},  // Messages per session
  part: {[messageID]: Part[]},        // Parts per message
  
  // Permissions (keyed by sessionID)
  permission: {[sessionID]: Permission[]},
  
  // Todos (keyed by sessionID)
  todo: {[sessionID]: Todo[]},
  
  // System status
  lsp: LspStatus[],                   // LSP servers
  mcp: {[name]: McpStatus},           // MCP servers
  formatter: FormatterStatus[],
  vcs: VcsInfo,                       // Git branch
  path: Path                          // Working paths
})
```

### State Flow

```
Backend Event (SSE)
  ↓
SDKProvider (event.subscribe)
  ↓
Global Emitter (batched 16ms)
  ↓
SyncProvider (event listeners)
  ↓
Store Mutations (setStore)
  ↓
UI Reactivity (createMemo/createEffect)
  ↓
Component Re-render
```

### Local UI State (LocalProvider)

```typescript
// local.tsx - TUI-specific state
{
  agent: {
    current: () => Agent,           // Selected agent
    list: () => Agent[],
    set: (name) => void,
    move: (direction) => void,
    color: (name) => RGBA
  },
  
  model: {
    current: () => Model,           // Selected model
    recent: () => Model[],          // Recent models (max 10)
    favorite: () => Model[],        // Favorited models
    set: (model) => void,
    cycle: (direction) => void,
    cycleFavorite: (direction) => void,
    toggleFavorite: (model) => void
  },
  
  mcp: {
    isEnabled: (name) => boolean,
    toggle: (name) => Promise<void>
  }
}
```

---

## 4. Event System

### Event Flow Architecture

```
Backend → SSE Stream → SDK Event Bus → Store Listeners → UI Updates
```

### Event Subscription (SDKProvider)

```typescript
// sdk.tsx
onMount(async () => {
  const events = await sdk.event.subscribe({}, {signal: abort.signal})
  let queue: Event[] = []
  
  for await (const event of events.stream) {
    queue.push(event)
    
    // Batch events: flush immediately if >16ms since last flush
    // Otherwise wait 16ms to batch with future events
    if (Date.now() - last > 16) {
      flush()  // batch(() => emitter.emit(...))
    } else {
      setTimeout(flush, 16)
    }
  }
})
```

**Why batch?** Prevents multiple renders when backend emits rapid events.

### Event Types

**TUI-specific** (`event.ts`):
- `TuiEvent.PromptAppend` - Append text to prompt
- `TuiEvent.CommandExecute` - Execute command by name
- `TuiEvent.ToastShow` - Show toast notification

**Backend events** (from SDK):
- `session.updated`, `session.deleted`, `session.status`, `session.diff`
- `message.updated`, `message.removed`
- `message.part.updated`, `message.part.removed`
- `permission.updated`, `permission.replied`
- `todo.updated`
- `lsp.updated`, `vcs.branch.updated`

### Event Listeners (SyncProvider)

```typescript
sdk.event.listen((e) => {
  switch (e.details.type) {
    case "session.updated":
      // Binary search + insert/update session in sorted array
      setStore("session", index, reconcile(event.properties.info))
      break
    
    case "message.updated":
      // Add/update message in session's message array
      setStore("message", sessionID, index, reconcile(event.properties.info))
      break
    
    // ... 15+ event types
  }
})
```

---

## 5. Theme System

### Theme Architecture

**31 Built-in Themes** (JSON-based):
- aura, ayu, catppuccin (3 variants), cobalt2, cursor, dracula, everforest, flexoki, github, gruvbox, kanagawa, material, matrix, mercury, monokai, nightowl, nord, one-dark, opencode, orng, lucent-orng, palenight, rosepine, solarized, synthwave84, tokyonight, vercel, vesper, zenburn

**Plus**:
- `system` theme (auto-generated from terminal colors)
- Custom themes (loaded from `.opencode/themes/*.json`)

### Theme Resolution

```typescript
// theme.tsx
type ThemeJson = {
  $schema?: string,
  defs?: Record<string, HexColor | RefName>,  // Color variables
  theme: {
    primary: ColorValue,
    secondary: ColorValue,
    // ... 50+ color properties
  }
}

type ColorValue = 
  | "#RRGGBB"                          // Hex color
  | "refName"                          // Reference to def or theme color
  | {dark: ColorValue, light: ColorValue}  // Mode-specific
  | RGBA                               // Direct RGBA

// Resolution process:
// 1. Load theme JSON (builtin or custom)
// 2. Resolve mode (dark/light)
// 3. Recursively resolve color references
// 4. Generate syntax highlighting rules
// 5. Return Theme object with RGBA colors
```

### Color Properties

**UI Colors** (25):
- primary, secondary, accent, error, warning, success, info
- text, textMuted, selectedListItemText
- background, backgroundPanel, backgroundElement, backgroundMenu
- border, borderActive, borderSubtle
- diffAdded, diffRemoved, diffContext, diffHunkHeader, diffHighlightAdded, diffHighlightRemoved
- diffAddedBg, diffRemovedBg, diffContextBg, diffLineNumber, diffAddedLineNumberBg, diffRemovedLineNumberBg

**Markdown Colors** (13):
- markdownText, markdownHeading, markdownLink, markdownLinkText, markdownCode, markdownBlockQuote, markdownEmph, markdownStrong, markdownHorizontalRule, markdownListItem, markdownListEnumeration, markdownImage, markdownImageText, markdownCodeBlock

**Syntax Colors** (9):
- syntaxComment, syntaxKeyword, syntaxFunction, syntaxVariable, syntaxString, syntaxNumber, syntaxType, syntaxOperator, syntaxPunctuation

### Syntax Highlighting

```typescript
// Generates SyntaxStyle from theme
const syntax = createMemo(() => SyntaxStyle.fromTheme(getSyntaxRules(theme)))

// 80+ scope rules mapping tree-sitter scopes to colors
[
  {scope: ["comment"], style: {foreground: theme.syntaxComment, italic: true}},
  {scope: ["keyword"], style: {foreground: theme.syntaxKeyword, italic: true}},
  {scope: ["function"], style: {foreground: theme.syntaxFunction}},
  // ... 80+ rules
]
```

---

## 6. Keybinding System

### Keybind Configuration

```typescript
// Default keybinds (config/config.ts)
{
  leader: "ctrl+x",
  command_list: "ctrl+p",
  exit: ["ctrl+c", "ctrl+d", "<leader>q"],
  agent_cycle: "tab",
  agent_cycle_reverse: "shift+tab",
  session_new: "<leader>n",
  session_list: "<leader>s",
  model_list: "<leader>m",
  model_cycle_recent: "<leader>.",
  model_cycle_favorite: "<leader>k",
  status_view: "<leader>i",
  terminal_suspend: "ctrl+z",
  // ... 20+ more
}
```

### Keybind Parsing

```typescript
// Keybind format: "ctrl+shift+x" or "<leader>n"
type ParsedKeybind = {
  key: string,
  ctrl?: boolean,
  shift?: boolean,
  alt?: boolean,
  meta?: boolean,
  leader?: boolean
}

// Leader key workflow:
// 1. User presses ctrl+x → enter leader mode (2s timeout)
// 2. Blur current focus
// 3. Wait for next key
// 4. Match against <leader>* keybinds
// 5. Exit leader mode, refocus
```

### Keybind Matching

```typescript
// keybind.tsx
useKeyboard((evt) => {
  const parsed = keybind.parse(evt)  // {key: "n", ctrl: false, leader: true}
  
  for (const command of commands) {
    if (command.keybind && keybind.match(command.keybind, parsed)) {
      evt.preventDefault()
      command.onSelect(dialog)
      return
    }
  }
})
```

---

## 7. Command Palette System

### Command Registration

```typescript
// app.tsx - registers 30+ commands
command.register(() => [
  {
    title: "Switch session",
    value: "session.list",
    keybind: "session_list",
    category: "Session",
    suggested: sync.data.session.length > 0,
    onSelect: () => dialog.replace(() => <DialogSessionList />)
  },
  {
    title: "New session",
    value: "session.new",
    keybind: "session_new",
    category: "Session",
    onSelect: () => route.navigate({type: "home"})
  },
  {
    title: "Switch model",
    value: "model.list",
    keybind: "model_list",
    category: "Agent",
    suggested: true,
    onSelect: () => dialog.replace(() => <DialogModel />)
  },
  // ... 27+ more
])
```

### Command Categories

- **Session**: New, switch, list, rename, fork, timeline
- **Agent**: Switch, cycle, list, MCP toggle
- **Model**: Switch, cycle recent, cycle favorite
- **Provider**: Connect
- **System**: Status, theme, help, docs, WebUI, exit, debug, console, suspend

### Command Execution

```typescript
// 1. Direct keybind trigger
keybind.match("session_new", evt) → command.trigger("session.new")

// 2. Command palette selection
<DialogCommand options={commands} /> → user selects → onSelect(dialog)

// 3. Backend event trigger
sdk.event.on(TuiEvent.CommandExecute.type, (evt) => {
  command.trigger(evt.properties.command)
})
```

---

## 8. Route System

### Routes

```typescript
type Route = 
  | {type: "home", initialPrompt?: PromptInfo}
  | {type: "session", sessionID: string, initialPrompt?: PromptInfo}
```

### Navigation

```typescript
const route = useRoute()

// Navigate to home
route.navigate({type: "home"})

// Navigate to session
route.navigate({type: "session", sessionID: "abc123"})

// Navigate with initial prompt
route.navigate({
  type: "session",
  sessionID: "abc123",
  initialPrompt: {input: "Hello", images: []}
})
```

### Route Rendering

```tsx
<Switch>
  <Match when={route.data.type === "home"}>
    <Home />
  </Match>
  <Match when={route.data.type === "session"}>
    <Session />
  </Match>
</Switch>
```

---

## 9. Session View Architecture

### Session Component (routes/session/index.tsx)

**1865 lines** - The largest component in the TUI.

**Structure**:
```tsx
<Session>
  <Header />  {/* Agent, model, status */}
  
  <ScrollBox>  {/* Main content area */}
    <For each={messages()}>
      {(message) => (
        <Switch>
          <Match when={message.role === "user"}>
            <UserMessage />
          </Match>
          <Match when={message.role === "assistant"}>
            <AssistantMessage>
              <For each={parts(message.id)}>
                {(part) => (
                  <Switch>
                    <Match when={part.type === "text"}>
                      <TextPart />
                    </Match>
                    <Match when={part.type === "tool"}>
                      <ToolPart />  {/* Custom renderer per tool */}
                    </Match>
                    <Match when={part.type === "reasoning"}>
                      <ReasoningPart />
                    </Match>
                  </Switch>
                )}
              </For>
            </AssistantMessage>
          </Match>
        </Switch>
      )}
    </For>
  </ScrollBox>
  
  <Prompt ref={promptRef} />
  <Footer />  {/* Keybind hints */}
  
  <Show when={sidebarVisible()}>
    <Sidebar />  {/* Todos, diffs, permissions */}
  </Show>
</Session>
```

### Tool Renderers

Custom renderers for each tool type:

```typescript
const ToolRegistry = {
  read: ReadTool.render(part),
  write: WriteTool.render(part),
  edit: EditTool.render(part),
  patch: PatchTool.render(part),
  bash: BashTool.render(part),
  glob: GlobTool.render(part),
  grep: GrepTool.render(part),
  list: ListTool.render(part),
  webfetch: WebFetchTool.render(part),
  task: TaskTool.render(part),
  todo_write: TodoWriteTool.render(part),
  // ... more tools
}
```

### Session State

```typescript
// Local session state (signals)
const [sidebar, setSidebar] = createSignal("auto" | "show" | "hide")
const [conceal, setConceal] = createSignal(true)  // Conceal file paths
const [showThinking, setShowThinking] = createSignal(true)
const [showTimestamps, setShowTimestamps] = createSignal(false)
const [usernameVisible, setUsernameVisible] = createSignal(true)
const [showDetails, setShowDetails] = createSignal(true)
const [showScrollbar, setShowScrollbar] = createSignal(false)
const [userMessageMarkdown, setUserMessageMarkdown] = createSignal(true)
const [diffWrapMode, setDiffWrapMode] = createSignal("word" | "none")

// Derived state (memos)
const session = createMemo(() => sync.session.get(route.sessionID))
const messages = createMemo(() => sync.data.message[route.sessionID] ?? [])
const permissions = createMemo(() => sync.data.permission[route.sessionID] ?? [])
const pending = createMemo(() => messages().findLast(m => m.role === "assistant" && !m.time.completed))
```

---

## 10. Home View Architecture

### Home Component (routes/home.tsx)

**Structure**:
```tsx
<Home>
  <box flexDirection="column">
    <Logo />
    
    <Show when={!hasRecentSession()}>
      <DidYouKnow />  {/* Tips/hints */}
    </Show>
    
    <Show when={hasRecentSession()}>
      <RecentSessions limit={5} />
    </Show>
    
    <Prompt 
      ref={promptRef}
      autoFocus={true}
      initialPrompt={route.data.initialPrompt}
    />
    
    <Footer />
  </box>
</Home>
```

### Home Actions

- **Submit prompt** → Create new session → Navigate to session view
- **Select recent session** → Navigate to session view
- **View tips** → Cycling educational messages

---

## 11. Dialog System

### Dialog Stack

```typescript
// ui/dialog.tsx
{
  stack: [
    {element: <DialogSessionList />, onClose: () => {...}},
    {element: <DialogModel />, onClose: () => {...}}
  ],
  size: "medium" | "large"
}

// API
dialog.replace(() => <DialogModel />)  // Replace top
dialog.push(() => <DialogHelp />)      // Add to stack
dialog.clear()                         // Clear all
```

### Available Dialogs

**Session Dialogs**:
- `DialogSessionList` - Switch sessions
- `DialogSessionRename` - Rename session
- `DialogTimeline` - Message timeline
- `DialogForkFromTimeline` - Fork from message
- `DialogMessage` - Message details
- `DialogSubagent` - Subagent task details

**Configuration Dialogs**:
- `DialogModel` - Switch model
- `DialogAgent` - Switch agent
- `DialogProvider` - Connect provider
- `DialogMcp` - Toggle MCP servers
- `DialogThemeList` - Switch theme
- `DialogCommand` - Command palette
- `DialogStatus` - System status

**Utility Dialogs**:
- `DialogHelp` - Keybind help
- `DialogAlert` - Alert message
- `DialogConfirm` - Confirmation prompt
- `DialogPrompt` - Text input
- `DialogSelect` - Selection list
- `DialogStash` - Prompt stash
- `DialogTag` - Tag management

### Dialog Pattern

```tsx
function DialogExample() {
  const dialog = useDialog()
  const sync = useSync()
  
  const items = createMemo(() => sync.data.session.map(s => ({
    label: s.title,
    value: s.id
  })))
  
  return (
    <Dialog size="medium" onClose={dialog.clear}>
      <DialogSelect
        title="Select Session"
        items={items()}
        onSelect={(item) => {
          route.navigate({type: "session", sessionID: item.value})
          dialog.clear()
        }}
      />
    </Dialog>
  )
}
```

---

## 12. Prompt Component

### Prompt Architecture

**File**: `component/prompt/index.tsx`

**Features**:
- Multi-line input with auto-resize
- Image pasting (clipboard)
- Autocomplete (@file, @folder, /command)
- History navigation (up/down arrows)
- Stash/restore drafts
- Syntax highlighting (markdown)

### Prompt Ref

```typescript
// Exposed via PromptRefProvider
type PromptRef = {
  current: {
    input: string,
    images: string[],
    focused: boolean
  },
  focus: () => void,
  blur: () => void,
  clear: () => void,
  append: (text: string) => void,
  setImages: (images: string[]) => void
}
```

### Autocomplete

```typescript
// Triggers on @, /, @@ (subagent)
type AutocompleteType = "file" | "folder" | "command" | "subagent"

// File autocomplete: @src/app.tsx
// Folder autocomplete: @src/
// Command autocomplete: /commit
// Subagent autocomplete: @@general
```

---

## 13. Sidebar Component

### Sidebar Sections

```tsx
<Sidebar>
  <Switch>
    <Match when={activeTab() === "todos"}>
      <TodoList todos={sync.data.todo[sessionID]} />
    </Match>
    
    <Match when={activeTab() === "diffs"}>
      <DiffList diffs={sync.data.session_diff[sessionID]} />
    </Match>
    
    <Match when={activeTab() === "permissions"}>
      <PermissionList permissions={sync.data.permission[sessionID]} />
    </Match>
  </Switch>
</Sidebar>
```

### Sidebar State

- **Visibility**: auto (>120 cols), show, hide
- **Width**: 42 columns (fixed)
- **Tabs**: Todos, Diffs, Permissions
- **Persistence**: KV store (`sidebar` key)

---

## 14. Configuration System

### Config Sources (Priority Order)

1. **Environment**: `OPENCODE_CONFIG` env var → file path
2. **Project**: `./opencode.jsonc` or `./opencode.json`
3. **Inline**: `OPENCODE_CONFIG_CONTENT` env var → JSON string
4. **Workspace**: `.opencode/opencode.json{c}`
5. **User**: `~/.opencode/opencode.json{c}`
6. **Global**: `Global.Path.config/opencode.json{c}`
7. **Defaults**: Hard-coded in `config/config.ts`

### Config Schema

```typescript
type Config = {
  // Model selection
  model?: string,  // "provider/model-id"
  
  // Keybinds
  keybinds?: {
    leader?: string,
    command_list?: string,
    // ... 20+ keybinds
  },
  
  // Theme
  theme?: string,  // Theme name
  
  // Agents
  agents?: Agent[],
  
  // Permissions
  permissions?: {
    edit?: "ask" | "allow" | "deny",
    bash?: "ask" | "allow" | "deny",
    // ... more permissions
  },
  
  // TUI settings
  tui?: {
    scroll_speed?: number,
    scroll_acceleration?: {enabled: boolean},
    diff_style?: "auto" | "stacked"
  },
  
  // MCP servers
  mcpServers?: {
    [name: string]: {
      command?: string,
      args?: string[],
      env?: Record<string, string>,
      url?: string
    }
  },
  
  // Provider configs
  providers?: {
    [providerID: string]: {
      apiKey?: string,
      baseURL?: string,
      models?: Record<string, ModelConfig>
    }
  }
}
```

---

## 15. Backend Communication

### Architecture

```
TUI (Main Thread)
  ↓ RPC
Worker Thread
  ↓ HTTP/SSE
Backend Server (Bun + Hono)
  ↓
Instance (Project State)
```

### HTTP Client (SDK)

```typescript
// sdk.tsx
const sdk = createOpencodeClient({
  baseUrl: "http://127.0.0.1:4096",
  signal: abortSignal
})

// API methods
sdk.session.list()
sdk.session.get({sessionID})
sdk.session.messages({sessionID, limit: 100})
sdk.session.todo({sessionID})
sdk.session.diff({sessionID})
sdk.provider.list()
sdk.config.get()
sdk.mcp.status()
sdk.lsp.status()
// ... 40+ methods
```

### Event Streaming (SSE)

```typescript
// Subscribe to server events
const events = await sdk.event.subscribe({}, {signal})

// Stream is async iterable
for await (const event of events.stream) {
  // event.type: "session.updated" | "message.updated" | ...
  // event.properties: { ... }
  emitter.emit(event.type, event)
}
```

### RPC (Main ↔ Worker)

```typescript
// Worker exposes RPC methods
export const rpc = {
  async server(opts: {port, hostname}) {
    const server = Bun.serve({...})
    return {url: `http://${hostname}:${server.port}`}
  }
}

// Main thread calls via RPC client
const client = Rpc.client<typeof rpc>(worker)
const {url} = await client.call("server", {port: 0, hostname: "127.0.0.1"})
```

---

## 16. File Structure (Complete)

### TUI Directory Structure

```
src/cli/cmd/tui/
├── app.tsx                     # Bootstrap + root component
├── attach.ts                   # Attach to server command
├── event.ts                    # TUI event definitions
├── spawn.ts                    # Worker spawn command
├── thread.ts                   # Main thread command
├── worker.ts                   # Backend worker
│
├── component/                  # Reusable components
│   ├── prompt/
│   │   ├── index.tsx           # Main prompt component
│   │   ├── autocomplete.tsx    # @file, /command autocomplete
│   │   ├── history.tsx         # Up/down history navigation
│   │   └── stash.tsx           # Draft stashing
│   ├── border.tsx              # Border utilities
│   ├── dialog-agent.tsx        # Agent selection dialog
│   ├── dialog-command.tsx      # Command palette
│   ├── dialog-mcp.tsx          # MCP server toggle
│   ├── dialog-model.tsx        # Model selection dialog
│   ├── dialog-provider.tsx     # Provider connection
│   ├── dialog-session-list.tsx # Session switcher
│   ├── dialog-session-rename.tsx
│   ├── dialog-stash.tsx
│   ├── dialog-status.tsx       # System status
│   ├── dialog-tag.tsx
│   ├── dialog-theme-list.tsx
│   ├── did-you-know.tsx        # Tips display
│   ├── logo.tsx
│   ├── tips.ts                 # Tips data
│   └── todo-item.tsx
│
├── context/                    # React contexts
│   ├── theme/                  # 31 theme JSON files
│   ├── args.tsx
│   ├── directory.ts
│   ├── exit.tsx
│   ├── helper.tsx              # createSimpleContext
│   ├── keybind.tsx
│   ├── kv.tsx
│   ├── local.tsx
│   ├── prompt.tsx
│   ├── route.tsx
│   ├── sdk.tsx
│   ├── sync.tsx
│   └── theme.tsx
│
├── routes/                     # Route components
│   ├── session/
│   │   ├── dialog-fork-from-timeline.tsx
│   │   ├── dialog-message.tsx
│   │   ├── dialog-subagent.tsx
│   │   ├── dialog-timeline.tsx
│   │   ├── footer.tsx
│   │   ├── header.tsx
│   │   ├── index.tsx           # Main session view (1865 LOC)
│   │   └── sidebar.tsx
│   └── home.tsx
│
├── ui/                         # Base UI components
│   ├── dialog-alert.tsx
│   ├── dialog-confirm.tsx
│   ├── dialog-help.tsx
│   ├── dialog-prompt.tsx
│   ├── dialog-select.tsx
│   ├── dialog.tsx              # Dialog system
│   ├── spinner.ts
│   └── toast.tsx
│
└── util/                       # Utilities
    ├── clipboard.ts
    ├── editor.ts
    └── terminal.ts
```

---

## 17. Dependencies (Critical)

### TUI Framework

```json
{
  "@opentui/core": "0.1.63",      // Terminal rendering engine
  "@opentui/solid": "0.1.63",     // Solid.js bindings
  "solid-js": "catalog:"          // Reactive primitives
}
```

### SDK

```json
{
  "@opencode-ai/sdk": "workspace:*",  // TypeScript client
  "@opencode-ai/util": "workspace:*"  // Shared utilities
}
```

### AI Providers

```json
{
  "@ai-sdk/anthropic": "2.0.50",
  "@ai-sdk/openai": "2.0.71",
  "@ai-sdk/google": "2.0.44",
  "@ai-sdk/azure": "2.0.73",
  // ... 10+ more providers
}
```

### Code Tools

```json
{
  "web-tree-sitter": "0.25.10",   // Syntax highlighting
  "diff": "catalog:",             // Diff generation
  "@parcel/watcher": "2.5.1",     // File watching
  "ignore": "7.0.5",              // .gitignore parsing
  "minimatch": "10.0.3"           // Glob matching
}
```

### Terminal Utilities

```json
{
  "clipboardy": "4.0.0",          // Clipboard operations
  "bun-pty": "0.4.2",             // Pseudo-terminal
  "strip-ansi": "7.1.2",          // ANSI stripping
  "open": "10.1.2"                // Open URLs/files
}
```

---

## 18. Build System

### Compilation

```typescript
// script/build.ts
Bun.build({
  entrypoints: ["./src/index.ts"],
  compile: {
    define: {
      OPENCODE_VERSION: JSON.stringify(version),
      OPENCODE_CHANNEL: JSON.stringify(channel),
      OTUI_TREE_SITTER_WORKER_PATH: JSON.stringify(parserWorkerPath),
      OPENCODE_WORKER_PATH: JSON.stringify(tuiWorkerPath)
    },
    target: "bun-linux-x64-baseline",  // Or darwin-arm64, windows-x64, etc.
  }
})
```

### Multi-Platform Targets

- **Linux**: x64 (baseline, AVX2), arm64 (glibc, musl)
- **macOS**: x64, arm64
- **Windows**: x64

### Embedded Workers

1. **Tree-sitter Parser**: `@opentui/core/parser.worker.js`
2. **TUI Worker**: `./src/cli/cmd/tui/worker.ts`

---

## 19. What RiceCoder Needs

### Core Files to Port (MUST)

| Category | Files | Priority |
|----------|-------|----------|
| **Bootstrap** | `app.tsx`, `thread.ts`, `worker.ts` | P0 |
| **Contexts** | `sdk.tsx`, `sync.tsx`, `local.tsx`, `theme.tsx`, `route.tsx`, `keybind.tsx`, `kv.tsx` | P0 |
| **Routes** | `home.tsx`, `session/index.tsx` | P0 |
| **Prompt** | `component/prompt/index.tsx`, `autocomplete.tsx`, `history.tsx` | P0 |
| **Dialogs** | `ui/dialog.tsx`, `dialog-select.tsx`, `component/dialog-command.tsx` | P1 |
| **Session UI** | `session/header.tsx`, `session/footer.tsx`, `session/sidebar.tsx` | P1 |
| **Theme** | `theme.tsx`, all `theme/*.json` files | P1 |
| **Utilities** | `context/helper.tsx`, `util/clipboard.ts`, `util/editor.ts` | P2 |

### Configuration Files (MUST)

1. **`package.json`**: Dependencies, build scripts
2. **`tsconfig.json`**: TypeScript + JSX config
3. **`bunfig.toml`**: Bun preloads
4. **`parsers-config.ts`**: Tree-sitter language support

### Backend Wiring Points

RiceCoder must implement these backend endpoints:

**Session Management**:
- `GET /session/list` → Session[]
- `GET /session/:id` → Session
- `GET /session/:id/messages` → Message[]
- `GET /session/:id/todo` → Todo[]
- `GET /session/:id/diff` → FileDiff[]
- `POST /session/create` → Session
- `DELETE /session/:id` → void

**Event Streaming**:
- `GET /event/subscribe` → SSE stream

**Configuration**:
- `GET /config/get` → Config
- `GET /config/providers` → Provider[]

**System Status**:
- `GET /lsp/status` → LspStatus[]
- `GET /mcp/status` → Record<string, McpStatus>
- `POST /mcp/connect` → void
- `POST /mcp/disconnect` → void

### Missing in RiceCoder

**Critical Missing Features**:

1. **Multi-threaded Architecture**
   - RiceCoder is single-threaded
   - OpenCode uses Worker for backend + RPC for IPC
   - **Impact**: May have rendering lag during heavy backend operations

2. **SSE Event Streaming**
   - OpenCode uses SSE for real-time updates
   - RiceCoder may use polling or websockets
   - **Impact**: Need to adapt event subscription logic

3. **Context Provider System**
   - OpenCode has 14 nested providers
   - RiceCoder needs similar hierarchy
   - **Impact**: Core architecture dependency

4. **Theme System**
   - 31 built-in themes + custom theme loading
   - Theme JSON format + resolution logic
   - **Impact**: Visual customization

5. **Keybind System**
   - Leader key support
   - Dynamic keybind registration
   - **Impact**: User experience

6. **Command Palette**
   - 30+ registered commands
   - Keybind integration
   - **Impact**: Discoverability

7. **Dialog System**
   - Modal stack management
   - 15+ dialog types
   - **Impact**: User interactions

8. **Sidebar System**
   - Todos, diffs, permissions
   - Auto-hide on narrow terminals
   - **Impact**: Workflow efficiency

9. **Autocomplete**
   - @file, @folder, /command, @@subagent
   - **Impact**: Input efficiency

10. **Syntax Highlighting**
    - Tree-sitter integration
    - 20+ language support
    - **Impact**: Code readability

---

## 20. Migration Strategy

### Phase 1: Core Bootstrap (Week 1)

**Goal**: Get basic TUI rendering

1. Port `app.tsx` → RiceCoder entry point
2. Adapt `render()` call for RiceCoder framework
3. Create minimal provider tree (Args, Route, Theme)
4. Implement Home view (logo + prompt)
5. Test: Can type and submit prompt

### Phase 2: Backend Integration (Week 2)

**Goal**: Connect to RiceCoder backend

1. Create SDK client wrapper
2. Implement basic session API
3. Port `SyncProvider` → data sync
4. Add Session route
5. Test: Can create session, see messages

### Phase 3: State Management (Week 3)

**Goal**: Full state sync

1. Port remaining contexts (Local, Keybind, KV)
2. Implement event streaming (SSE or websockets)
3. Add command palette
4. Test: Can switch sessions, models, agents

### Phase 4: UI Components (Week 4)

**Goal**: Feature parity

1. Port session view components (header, footer, sidebar)
2. Add dialog system
3. Implement autocomplete
4. Port theme system (subset of themes)
5. Test: Full user workflow

### Phase 5: Polish (Week 5)

**Goal**: Production-ready

1. Add remaining dialogs
2. Implement keybind customization
3. Add syntax highlighting
4. Performance optimization
5. Test: End-to-end scenarios

---

## Appendix: Key Code Snippets

### A. Context Creation Pattern

```tsx
// context/helper.tsx
export function createSimpleContext<T>(config: {
  name: string,
  init: (props: any) => T
}) {
  const Context = createContext<T>()
  
  function Provider(props: ParentProps<any>) {
    const value = config.init(props)
    return (
      <Context.Provider value={value}>
        {props.children}
      </Context.Provider>
    )
  }
  
  function use() {
    const ctx = useContext(Context)
    if (!ctx) throw new Error(`use${config.name} must be used within ${config.name}Provider`)
    return ctx
  }
  
  return {provider: Provider, use}
}
```

### B. Event Batching

```tsx
// context/sdk.tsx
let queue: Event[] = []
let timer: Timer | undefined
let last = 0

const flush = () => {
  if (queue.length === 0) return
  const events = queue
  queue = []
  timer = undefined
  last = Date.now()
  
  // Batch all emissions → single render
  batch(() => {
    for (const event of events) {
      emitter.emit(event.type, event)
    }
  })
}

for await (const event of events.stream) {
  queue.push(event)
  const elapsed = Date.now() - last
  
  if (timer) continue
  
  // Flush immediately if >16ms since last
  // Otherwise wait 16ms to batch
  if (elapsed < 16) {
    timer = setTimeout(flush, 16)
  } else {
    flush()
  }
}
```

### C. Store Update Pattern

```tsx
// context/sync.tsx
setStore(
  produce((draft) => {
    const match = Binary.search(draft.session, sessionID, (s) => s.id)
    if (match.found) {
      draft.session[match.index] = event.properties.info
    } else {
      draft.session.splice(match.index, 0, event.properties.info)
    }
  })
)
```

### D. Theme Resolution

```tsx
// context/theme.tsx
function resolveColor(c: ColorValue, mode: "dark" | "light"): RGBA {
  if (c instanceof RGBA) return c
  if (typeof c === "string") {
    if (c.startsWith("#")) return RGBA.fromHex(c)
    if (defs[c]) return resolveColor(defs[c], mode)  // Recursive
    if (theme.theme[c]) return resolveColor(theme.theme[c], mode)
    throw new Error(`Color reference "${c}" not found`)
  }
  // Mode-specific variant
  return resolveColor(c[mode], mode)
}
```

### E. Keybind Matching

```tsx
// context/keybind.tsx
function match(keybind: Keybind, evt: ParsedKey): boolean {
  return (
    keybind.key === evt.name &&
    !!keybind.ctrl === !!evt.ctrl &&
    !!keybind.shift === !!evt.shift &&
    !!keybind.alt === !!evt.alt &&
    !!keybind.leader === store.leader
  )
}
```

---

## Summary

OpenCode's TUI is a **production-grade terminal application** with:

- **Solid architecture**: Worker-based backend, React-style contexts, event-driven state
- **Rich features**: 31 themes, command palette, autocomplete, syntax highlighting
- **Excellent UX**: Leader key, keybind hints, responsive layout, smooth scrolling
- **Extensibility**: Plugin system, custom themes, configurable keybinds

**RiceCoder must port**:
1. Core context system (14 providers)
2. Route navigation (home/session)
3. Session view (messages, tools, sidebar)
4. Backend SDK client + event streaming
5. Theme system (at least 5-10 themes)
6. Command palette + keybinds
7. Dialog system (modal stack)

**Estimated Effort**: 4-5 weeks for feature parity, assuming RiceCoder backend already exists.

**Biggest Challenge**: Adapting OpenCode's multi-threaded + SSE architecture to RiceCoder's runtime constraints.
