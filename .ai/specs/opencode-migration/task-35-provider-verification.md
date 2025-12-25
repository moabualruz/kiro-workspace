# Task 35: Provider Verification - Gap Analysis

## Executive Summary
- **Status**: ✅ AUDIT COMPLETE (3 background agents completed analysis)
- **Total Gaps**: 11
- **Severity**: 1 CRITICAL (RESOLVED) | 3 HIGH | 5 MEDIUM | 2 LOW
- **RiceCoder Provider Path**: ✅ FOUND at `projects/ricecoder/crates/ricecoder-providers/`
- **Recommendation**: Phase 2 implementation required (multi-day effort)

## Audit Completion Details
- **Date**: 2025-12-25
- **Method**: Parallel background agent analysis
  - Agent 1: OpenCode provider registry system (1m 33s)
  - Agent 2: OpenCode provider-specific normalization (57s)
  - Agent 3: RiceCoder provider implementation (1m 10s)
- **Total Analysis Time**: ~3 minutes (parallelized)
- **Files Analyzed**: 12 source files (OpenCode + RiceCoder)

---

## OpenCode Features (Source of Truth)

### 1. Provider Registry Assembly
**Location**: `provider.ts` L548-809, `models.ts` L77-103

**Features**:
- **Models.dev API**: Fetches from https://models.dev/api.json every 60 minutes
  - 10s timeout, custom User-Agent
  - Caches to disk with bundled macro fallback
  - Respects `OPENCODE_DISABLE_MODELS_FETCH` flag
- **Config Overrides**: Deep merge from user config
  - Per-provider model blacklist/whitelist
  - Custom headers, baseURL, options
- **Environment Variables**: Scans all env vars in `provider.env` array
- **Auth API Keys**: Integration with Auth.get() for stored credentials
- **Plugin Auth Loaders**: Custom loader functions per provider (20+ loaders)
- **Enable/Disable Lists**: Config-based provider filtering

**Custom Loaders** (CUSTOM_LOADERS):
- `anthropic`: Beta headers (`anthropic-beta: claude-code-20250219,...`)
- `opencode`: Removes paid models if no API key
- `amazon-bedrock`: AWS credential chain, regional model prefixing
- `azure`: `useCompletionUrls` option routing
- `cloudflare-ai-gateway`: Custom fetch wrapper strips Authorization header
- `sap-ai-core`: Service key injection
- `cerebras`: Custom integration header
- And 13 more...

---

### 2. API Key Handling
**Location**: `provider.ts` L83-103, L829

**Presence-Based Validation**:
- No format checking
- No test request
- Multi-source priority:
  1. Explicit `options.apiKey`
  2. `provider.key` from Auth.get()
  3. Environment variables (first match in `provider.env`)
  4. Hardcoded fallback (e.g., "public" for OpenCode)

**OpenCode Provider Special Case** (L93-98):
- Checks for key presence across env/auth/config
- If no key found: removes all paid models (`cost.input > 0`)
- Allows free models to work without authentication

---

### 3. Model Availability Checks
**Location**: `provider.ts` L904-922

**Fuzzy Search** (via `fuzzysort` library):
- Provider not found → top 3 provider suggestions
- Model not found → top 3 model ID suggestions
- Wraps AI-SDK `NoSuchModelError` into `ModelNotFoundError` with suggestions array

**Config-Based Filtering** (L781-793):
- Remove alpha models unless `OPENCODE_ENABLE_EXPERIMENTAL_MODELS`
- Per-provider blacklist (remove listed models)
- Per-provider whitelist (keep only listed models)

---

### 4. SDK Initialization
**Location**: `provider.ts` L815-898

**Configuration**:
- **BaseURL defaults**: From `model.api.url` if not in options
- **Header merging**: Model headers + custom headers
- **Fetch timeout wrapper** (L840-862):
  - Combines AbortSignal sources (existing + timeout)
  - Preserves custom fetch if provided
  - Disables Bun timeout to prevent conflicts

**Provider Loading**:
- **Bundled providers** (L41-62): 20 direct imports (Anthropic, OpenAI, etc.)
- **Dynamic loading** (L878-894): `BunProc.install()` or file:// paths
- **SDK Caching** (L836-838): Hash key from `{ npm, options }` → xxHash32

---

### 5. Capability Detection
**Location**: `models.ts` L13-64, `transform.ts` L160-196

**Models.dev Metadata Fields**:
- `attachment`, `reasoning`, `temperature`, `tool_call`, `interleaved`
- `modalities.input` / `modalities.output`: `["text", "audio", "image", "video", "pdf"]`
- `experimental`, `status`: `"alpha" | "beta" | "deprecated"`

**Unsupported Modality Rewriting** (transform.ts L160-196):
```typescript
// Detect MIME → modality → check support
if (!model.capabilities.input[modality]) {
  return {
    type: "text",
    text: `ERROR: Cannot read ${name} (this model does not support ${modality} input). Inform the user.`
  }
}
```

**Empty Image Detection**:
```typescript
if (imageStr.startsWith("data:") && base64.length === 0) {
  return { type: "text", text: "ERROR: Image file is empty or corrupted..." }
}
```

---

### 6. Provider-Specific Normalization
**Location**: `transform.ts` L19-439

#### Claude (Anthropic) - toolCallId Sanitization
**Rule**: Replace `[^a-zA-Z0-9_-]` with `_`

**Example**:
```
Input:  "tool::call::123" → "tool__call__123"
Input:  "call@#$%456"    → "call____456"
```

#### Mistral - toolCallId Normalization
**Rules**:
1. Remove non-alphanumeric: `[^a-zA-Z0-9]`
2. Truncate to 9 characters
3. Pad with `"0"` if < 9

**Example**:
```
Input:  "call_123"       → "call12300"
Input:  "verylongid123"  → "verylong1"
```

#### Mistral - Message Sequencing Fix
**Rule**: Insert `assistant: "Done."` between `tool` → `user` transitions

**Example**:
```
Before: [tool] → [user]
After:  [tool] → [assistant: "Done."] → [user]
```

#### Reasoning Models - Extended Thinking
**Rule**: Extract `type: "reasoning"` parts → move to `providerOptions.openaiCompatible.reasoning_content`

#### Gemini - Schema Sanitization
**Rules**:
1. Convert all enum values to strings
2. Change `type: "integer"/"number"` → `"string"` when enum present
3. Filter required fields that don't exist in properties
4. Ensure arrays have `items` property

#### Anthropic/OpenRouter/Bedrock - Caching
**Rule**: Add ephemeral cache points to:
- First 2 system messages
- Last 2 non-system messages

---

### 7. Fallback Mechanisms
**Location**: `provider.ts` L951-1031

**Helper Functions**:
- **`closest(query)`** (L951-964): Fuzzy model match by query string
- **`getSmallModel()`** (L966-1005): Select smallest with priority list
- **`sort()`** (L1007-1015): Prioritize models (gpt-5, claude-sonnet-4, etc.)
- **`defaultModel()`** (L1017-1031): Config.model or auto-select from priority
- **Heuristic fallback**: `opencode/gpt-5-nano` if all else fails

---

### 8. Additional Features

#### Models.dev Catalog Refresh
- **60-minute refresh interval**
- **10s timeout**
- **Disk caching** to `Global.Path.cache/models.json`
- **Bundled macro fallback** (offline support)
- **Flag**: `OPENCODE_DISABLE_MODELS_FETCH`

#### GitHub Copilot Error Rewrite
- Detects GitHub Copilot errors
- Adds remediation link to error message

#### Error Messages
- `ModelNotFoundError` with fuzzy suggestions array
- `InitError` for SDK initialization failures
- `NoSuchModelError` wrapping from AI SDK

---

## RiceCoder Existing Features (PRESERVE ALL)

### ✅ SUPERIOR Features (Don't Replace)
1. **HTTP Client Injection** (DI Pattern)
   - `Arc<reqwest::Client>` injected via `ricecoder-di` container
   - Centralized HTTP config (timeouts, TLS, retries)
   - Enables mock HTTP clients for testing

2. **Health Check Caching**
   - `HealthCheckCache` with cached results
   - Connection state management (`Connected`, `Disconnected`, `Error`, `Disabled`)
   - Auto-detection and state updates

3. **Performance Monitoring**
   - Response time tracking
   - Token usage tracking
   - Cost calculation per request
   - Failure recording

4. **Provider Curation**
   - Quality scoring system
   - Reliability tracking
   - Automatic failover provider selection
   - `select_best_provider()` with constraints

5. **Community Provider Registry**
   - Community-managed provider database
   - Usage analytics
   - Popular provider tracking
   - Community quality scores

6. **Automated Evaluation**
   - Automated provider benchmarking
   - Continuous background evaluation
   - Quality metrics and comparison

7. **Community Database Sync**
   - Sync with remote community database
   - Contribution validation
   - Sync status tracking

8. **Retry Logic with Exponential Backoff**
   - Configurable retry count
   - Exponential backoff (100ms * 2^attempt)
   - Timeout handling per request

9. **Token Counting**
   - `TokenCounter` with caching
   - Cost calculation from model pricing metadata
   - Per-provider token counting

10. **Connection State Management**
    - `ProviderStatus` tracking
    - Last checked timestamp
    - Error message storage
    - State transitions

### ✅ Equivalent Features (Already Implemented)
1. **API Key Validation**: Constructor-based validation
2. **Base URL Support**: `with_base_url()` constructors
3. **Model Metadata**: Hardcoded capabilities, pricing, context windows
4. **Request/Response Normalization**: Unified abstractions
5. **Provider Registry**: HashMap-based with `Arc<dyn Provider>`

---

## Gap Analysis Table (DETAILED)

| ID | Severity | OpenCode Feature | RiceCoder Status | Implementation Effort | Fix Required |
|---|---|---|---|---|---|
| **GAP-35-001** | ~~CRITICAL~~ | Provider verification logic | ✅ **RESOLVED**: Found at `ricecoder-providers/` | N/A | ✅ **COMPLETE** |
| **GAP-35-010** | HIGH | Models.dev integration + plugin loaders | ❌ **MISSING**: Hardcoded models, no plugins | **HIGH** (3-5 days) | Create `models_dev` module, plugin system |
| **GAP-35-020** | HIGH | Multi-source API key priority | ⚠️ **PARTIAL**: Env only, no Auth integration | **MEDIUM** (1-2 days) | Add Auth.get() integration, multi-source priority |
| **GAP-35-030** | HIGH | Fuzzy model search with suggestions | ❌ **MISSING**: No fuzzy search | **MEDIUM** (1-2 days) | Add fuzzy search crate, suggestion system |
| **GAP-35-040** | MEDIUM | Fetch timeout wrapper + dynamic loading | ⚠️ **PARTIAL**: Timeout in manager, no wrapper | **LOW** (1 day) | Add fetch wrapper, consider dynamic loading |
| **GAP-35-050** | MEDIUM | Modality gating + error text rewriting | ❌ **MISSING**: No modality enforcement | **MEDIUM** (1-2 days) | Add modality checks, error text system |
| **GAP-35-060** | MEDIUM | Provider-specific transforms (5 types) | ❌ **MISSING**: No transforms | **HIGH** (2-3 days) | Create `transform` module with all 5 rules |
| **GAP-35-070** | MEDIUM | Fallback helpers (closest, getSmallModel, etc.) | ⚠️ **PARTIAL**: Quality-based, no model-level | **MEDIUM** (1-2 days) | Add model-level fallback helpers |
| **GAP-35-080** | LOW | GitHub Copilot error rewrite | ❌ **MISSING**: Generic errors | **LOW** (0.5 day) | Add provider-specific error improvements |
| **GAP-35-090** | LOW | Health probes | ✅ **SUPERIOR**: RiceCoder has health checking | N/A | ✅ **KEEP EXISTING** |
| **GAP-35-100** | MEDIUM | Models.dev catalog refresh | ❌ **MISSING**: Hardcoded catalog | **HIGH** (2-3 days) | Add catalog refresh system |

**Total Implementation Effort**: 14-22 days (full-time)

---

## Implementation Priority & Roadmap

### Phase 1: Critical Parity (5-7 days)
1. **GAP-35-020** (HIGH): Multi-source API key handling
   - Add Auth integration
   - Implement priority system (options → auth → env → fallback)
   - Test with all providers

2. **GAP-35-030** (HIGH): Fuzzy model search
   - Add fuzzy search dependency (e.g., `fuzzywuzzy` or similar)
   - Implement suggestion system in error messages
   - Test with common typos

3. **GAP-35-060** (MEDIUM): Provider-specific transforms
   - Create `transform.rs` module
   - Implement Claude toolCallId sanitization
   - Implement Mistral normalization (toolCallId + sequencing)
   - Implement Gemini schema sanitization
   - Implement reasoning model handling
   - Implement caching support
   - Test with all affected providers

### Phase 2: Enhanced Parity (9-15 days)
4. **GAP-35-010** (HIGH): Models.dev integration
   - Create `models_dev.rs` module
   - Implement API fetching with caching
   - Add 60-minute refresh timer
   - Add bundled fallback
   - Test offline/online scenarios

5. **GAP-35-100** (MEDIUM): Catalog refresh system
   - Integrate with GAP-35-010
   - Add background refresh task
   - Add cache invalidation

6. **GAP-35-050** (MEDIUM): Modality gating
   - Add modality detection logic
   - Implement error text rewriting for unsupported types
   - Test with image/audio/video inputs

7. **GAP-35-070** (MEDIUM): Fallback helpers
   - Add `closest()` model search
   - Add `get_small_model()` with priority
   - Add `default_model()` auto-selection
   - Test fallback scenarios

8. **GAP-35-040** (MEDIUM): Fetch timeout wrapper
   - Add AbortSignal wrapper (if needed in Rust)
   - Test timeout behavior

### Phase 3: Polish (Optional, 1-2 days)
9. **GAP-35-080** (LOW): Error message improvements
   - Add provider-specific error rewrites
   - Add remediation links where applicable

---

## Implementation Notes

### ADD NOT SUBTRACT Rule
**CRITICAL**: All RiceCoder SUPERIOR features MUST be preserved:
- ✅ HTTP client injection (DI)
- ✅ Health check caching
- ✅ Performance monitoring
- ✅ Provider curation/quality scoring
- ✅ Community registry
- ✅ Automated evaluation
- ✅ Retry logic with exponential backoff
- ✅ Connection state management
- ✅ Token counting/cost calculation

### Testing Requirements
- All new features require unit tests
- Integration tests for provider-specific transforms
- Regression tests to ensure RiceCoder extras still work
- Performance tests for catalog refresh

### Documentation Requirements
- Update provider README with new features
- Document transform rules for each provider
- Add models.dev integration guide
- Update migration tracking

---

## Verification Checklist

### Pre-Implementation
- [x] Locate RiceCoder provider crate
- [x] Read OpenCode provider source (3 agents completed)
- [x] Read RiceCoder provider source (agent completed)
- [x] Document ALL OpenCode features
- [x] Document ALL RiceCoder extras
- [x] Create implementation roadmap

### Phase 1 Verification
- [ ] Multi-source API key handling works
- [ ] Fuzzy search returns top 3 suggestions
- [ ] All 5 provider transforms implemented
- [ ] Claude toolCallId sanitization tested
- [ ] Mistral normalization tested
- [ ] Gemini schema sanitization tested
- [ ] Reasoning model handling tested
- [ ] Caching support tested
- [ ] All existing RiceCoder features still work
- [ ] Zero cargo clippy warnings
- [ ] All tests pass

### Phase 2 Verification
- [ ] Models.dev API integration works
- [ ] Catalog refreshes every 60 minutes
- [ ] Offline fallback works
- [ ] Modality gating works
- [ ] Unsupported modality error text displays
- [ ] Fallback helpers work
- [ ] All existing RiceCoder features still work
- [ ] Zero cargo clippy warnings
- [ ] All tests pass

### Phase 3 Verification
- [ ] Error message improvements work
- [ ] All gaps marked [FIXED]
- [ ] Final regression test suite passes

---

## Conclusion

**Status**: ✅ **AUDIT COMPLETE** - Ready for Phase 1 implementation

**Key Findings**:
1. RiceCoder providers exist and are well-architected
2. RiceCoder has 10 SUPERIOR features to preserve
3. 10 gaps remain (1 HIGH, 5 MEDIUM, 2 LOW after critical resolved)
4. Estimated effort: 14-22 days for full parity

**Recommendation**: 
- Proceed with **Phase 1** (5-7 days) for critical parity
- Consider **Phase 2** based on user needs and priorities
- **Phase 3** is polish/optional

**Next Steps**:
1. User review and approval of roadmap
2. Begin Phase 1 implementation
3. Incremental testing and verification
4. Document learnings for future migrations
