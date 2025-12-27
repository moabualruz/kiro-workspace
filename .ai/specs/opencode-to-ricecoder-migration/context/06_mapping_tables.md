# Mapping Tables

## Purpose

Explicit mappings between OpenCode (TypeScript) and RiceCoder (Rust) constructs.

**⚠️ CRITICAL:** If a mapping is not documented here, agents MUST ask before assuming.

## Mapping Coverage

| Category | RS Count | Target Count | Mapped | Coverage |
|----------|----------|--------------|--------|----------|
| **Types** | TBD | TBD | TBD | TBD% |
| **Errors** | TBD | TBD | TBD | TBD% |
| **APIs** | TBD | TBD | TBD | TBD% |
| **Tools** | ~20 | ~20 | Partial | ~60% |

**Last Updated:** 2025-12-26

---

## Type Mappings

### Primitive Mappings

| TypeScript | Rust | Notes |
|------------|------|-------|
| `string` | `String` | UTF-8 in both |
| `number` | `i64` / `f64` | Context-dependent |
| `boolean` | `bool` | Direct |
| `null` | `None` | Option type |
| `undefined` | `None` | Option type |
| `any` | `serde_json::Value` | Dynamic |
| `unknown` | `serde_json::Value` | Dynamic |

### Collection Mappings

| TypeScript | Rust | Notes |
|------------|------|-------|
| `Array<T>` | `Vec<T>` | Direct |
| `Record<K, V>` | `HashMap<K, V>` | K must be hashable |
| `Map<K, V>` | `HashMap<K, V>` | Direct |
| `Set<T>` | `HashSet<T>` | Direct |
| `[T, U]` (tuple) | `(T, U)` | Direct |

### Special Mappings

| TypeScript | Rust | Notes |
|------------|------|-------|
| `Promise<T>` | `impl Future<Output = T>` | Async |
| `AsyncIterable<T>` | `impl Stream<Item = T>` | Streaming |
| `Buffer` | `Vec<u8>` / `Bytes` | Binary data |
| `Date` | `chrono::DateTime<Utc>` | Timestamps |
| `RegExp` | `regex::Regex` | Patterns |
| `Error` | `thiserror::Error` | Error types |

---

## Tool Mappings

| OpenCode Tool | RiceCoder Location | Status | Notes |
|---------------|-------------------|--------|-------|
| `bash.ts` | `ricecoder-execution/bash.rs` | ⚠️ Partial | Add timeout, env |
| `edit.ts` | `ricecoder-tools/edit.rs` | ✅ Exists | Verify replaceAll |
| `write.ts` | `ricecoder-files/writer.rs` | ✅ Exists | Verify overwrite |
| `read.ts` | `ricecoder-tools/read.rs` | ✅ Exists | Verify offset/limit |
| `grep.ts` | `ricegrep/` | ✅ Superior | Use ricegrep |
| `glob.ts` | `ricegrep/` | ✅ Superior | Use ricegrep |
| `ls.ts` | `ricecoder-files/` | ⚠️ Partial | Add ignore patterns |
| `patch.ts` | `ricecoder-tools/patch.rs` | ✅ Exists | Verify unified diff |
| `multiedit.ts` | TBD | ❌ Missing | Implement |
| `batch.ts` | TBD | ❌ Missing | Implement |
| `webfetch.ts` | `ricecoder-tools/webfetch.rs` | ✅ Exists | Verify extraction |
| `websearch.ts` | TBD | ❌ Missing | Implement |
| `todo.ts` | `ricecoder-tools/todo.rs` | ✅ Exists | Verify format |
| `task.ts` | `ricecoder-agents/` | ⚠️ Partial | Add background |
| `skill.ts` | `ricecoder-workflows/` | ⚠️ Partial | Add registry |

---

## Error Mappings

| OpenCode Error | RiceCoder Error | Notes |
|----------------|-----------------|-------|
| `Error` (generic) | `anyhow::Error` | Contextual |
| `TypeError` | Type system | Compile-time |
| `ValidationError` | `ToolError::InvalidInput` | Runtime |
| `TimeoutError` | `ToolError::Timeout` | Async timeout |
| `NetworkError` | `reqwest::Error` | HTTP errors |
| `FileNotFoundError` | `std::io::Error` | IO errors |

---

## API Mappings

### Session API

| OpenCode | RiceCoder | Notes |
|----------|-----------|-------|
| `Session.create()` | `SessionManager::create()` | Async |
| `Session.get(id)` | `SessionManager::get(id)` | Async |
| `Session.addMessage()` | `Session::add_message()` | Async |
| `Session.stream()` | `Session::stream()` | Returns Stream |

### Provider API

| OpenCode | RiceCoder | Notes |
|----------|-----------|-------|
| `Provider.complete()` | `Provider::complete()` | Streaming |
| `Provider.embed()` | `Provider::embed()` | Batch |

### Tool API

| OpenCode | RiceCoder | Notes |
|----------|-----------|-------|
| `Tool.execute()` | `Tool::execute()` | Async trait |
| `ToolRegistry.get()` | `ToolRegistry::get()` | Arc<dyn Tool> |

---

## Module Mappings

| OpenCode Module | RiceCoder Crate | Status |
|-----------------|-----------------|--------|
| `src/acp/` | `ricecoder-acp` | ❌ New |
| `src/auth/` | `ricecoder-config` | ⚠️ Merge |
| `src/cli/` | `ricecoder-cli` | ⚠️ Exists |
| `src/config/` | `ricecoder-config` | ✅ Exists |
| `src/env/` | `ricecoder-config` | ⚠️ Merge |
| `src/file/` | `ricecoder-files` | ✅ Exists |
| `src/plugin/` | `ricecoder-plugins` | ❌ New |
| `src/project/` | `ricecoder-project` | ⚠️ Partial |
| `src/provider/` | `ricecoder-providers` | ✅ Exists |
| `src/session/` | `ricecoder-sessions` | ✅ Exists |
| `src/shell/` | `ricecoder-execution` | ⚠️ Partial |
| `src/snapshot/` | `ricecoder-sessions` | ⚠️ Merge |
| `src/share/` | `ricecoder-sessions` | ⚠️ Merge |
| `src/skill/` | `ricecoder-workflows` | ⚠️ Partial |
| `src/storage/` | `ricecoder-storage` | ✅ Exists |
| `src/tool/` | `ricecoder-tools` | ✅ Exists |
| `src/util/` | `ricecoder-common` | ⚠️ Partial |
| `src/lsp/` | `ricecoder-lsp` | ✅ Superior |
| `src/mcp/` | `ricecoder-mcp` | ✅ Exists |

---

## Async Pattern Mappings

| TypeScript Pattern | Rust Pattern |
|--------------------|--------------|
| `async function` | `async fn` |
| `await promise` | `.await` |
| `Promise.all([])` | `futures::join!` or `try_join!` |
| `Promise.race([])` | `futures::select!` |
| `setTimeout()` | `tokio::time::sleep()` |
| `setInterval()` | `tokio::time::interval()` |
| `AbortController` | `CancellationToken` |

---

## Streaming Pattern Mappings

| TypeScript | Rust |
|------------|------|
| `AsyncIterator` | `impl Stream<Item = T>` |
| `for await (const x of stream)` | `while let Some(x) = stream.next().await` |
| SSE EventSource | `eventsource-client` |
| `yield*` | `stream::iter()` |

---

## Validation Checklist

- [ ] All primitive types mapped
- [ ] All collection types mapped
- [ ] All tools mapped with status
- [ ] All errors mapped
- [ ] All APIs mapped
- [ ] All modules mapped
- [ ] Async patterns documented
- [ ] Streaming patterns documented

## Notes

**Mapping Strategy:**
1. Direct mappings preferred
2. Wrapper types for complex cases
3. Document ALL deviations

**Next Steps:**
1. Complete tool mapping during Phase 1
2. Verify each mapping with characterization tests
3. Update as gaps discovered
