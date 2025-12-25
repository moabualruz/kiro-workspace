# Dependency Graph Analysis

## Current Crate Dependencies (56 crates)

### Layer Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                      PRESENTATION LAYER                         │
│  ricecoder-cli  ricecoder-tui  ricecoder-api  ricecoder-ide     │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│                      APPLICATION LAYER                           │
│  ricecoder-application  ricecoder-agents  ricecoder-sessions    │
│  ricecoder-workflows  ricecoder-modes  ricecoder-orchestration  │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│                    INFRASTRUCTURE LAYER                          │
│  ricecoder-providers  ricecoder-storage  ricecoder-mcp          │
│  ricecoder-files  ricecoder-vcs  ricecoder-security  etc.       │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│                       DOMAIN LAYER                               │
│              ricecoder-domain  ricegrep-core                     │
└─────────────────────────────────────────────────────────────────┘
```

---

## Core Dependency Flow

### Current (56 crates)

```
ricecoder-cli
├── ricecoder-tui
├── ricecoder-application
│   └── ricecoder-domain (✅ CORRECT)
├── ricecoder-storage
├── ricecoder-providers
├── ricecoder-sessions
│   └── ricecoder-domain
├── ricecoder-agents
├── ricecoder-workflows
├── ricecoder-mcp
├── ricecoder-tools
├── ricecoder-security
├── ricecoder-files
├── ricecoder-vcs
├── ricecoder-github
├── ... (40+ more crates)
└── ricecoder-di
    ├── ALL CRATES (via feature flags) ← ❌ VIOLATION: DI knows about everything
    └── 324+ hardcoded Arc::new() calls
```

### Target (30-35 crates)

```
ricecoder-cli
├── ricecoder-tui
│   ├── ricecoder-ui-support (merged: help, keybinds, themes)
│   └── [uses traits from domain]
├── ricecoder-application
│   └── ricecoder-domain
├── ricecoder-infrastructure (merged: storage, config, cache, persistence)
│   └── [implements domain ports]
├── ricecoder-providers
├── ricecoder-sessions
├── ricecoder-agents (merged: agents, domain-agents)
├── ricecoder-workflows
├── ricecoder-di
│   └── [auto-discovery via ServiceProvider trait]
└── ricegrep
```

---

## Dependency Injection Analysis

### Current DI Flow (PROBLEMATIC)

```
services.rs (1750+ lines)
├── ALL feature-gated imports (40+ crates)
├── register_infrastructure_services()
│   ├── Arc::new(SessionStore::new())         ← Hardcoded
│   ├── Arc::new(SessionManager::new(...))    ← Hardcoded
│   ├── Arc::new(ProviderRegistry::new())     ← Hardcoded
│   └── ... (150+ more hardcoded instantiations)
├── register_storage_services()
├── register_research_services()
├── register_workflows_services()
└── ... (40+ feature-gated registration functions)
```

**Problems**:
1. DI crate knows about ALL application crates
2. 324+ `Arc::new(Service::new())` calls bypass container
3. No container-aware factories
4. Global state via OnceLock (7 instances)

### Target DI Flow (CLEAN)

```
ricecoder-di/
├── container.rs      (DIContainer implementation)
├── lifetime.rs       (Singleton, Scoped, Transient)
├── registry.rs       (Service discovery)
├── macros.rs         (register_services! macro)
└── traits.rs         (ServiceProvider trait)

Each crate provides:
ricecoder-storage/src/di.rs
├── impl ServiceProvider for StorageModule
│   └── fn register(container: &DIContainer) -> Result<()>
│       ├── container.register::<dyn SessionStore>(...)?
│       └── container.register::<dyn StorageManager>(...)?

Auto-discovery at startup:
fn build_container() -> DIContainer {
    let container = DIContainer::new();
    inventory::iter::<Box<dyn ServiceProvider>>()
        .for_each(|provider| provider.register(&container));
    container
}
```

---

## Injected vs Hardcoded Dependencies

### Hardcoded Dependencies to Fix

| Location | Hardcoded Dependency | Fix |
|----------|---------------------|-----|
| `services.rs:175-177` | `Arc::new(ShareService::new())` | Resolve from container |
| `services.rs:180-184` | `ProviderRegistry::new()` + `ProviderManager::new()` | Inject via factory |
| `services.rs:307-309` | `Arc::new(StorageManager::new())` | Resolve from container |
| `teams/manager.rs:45-49` | 3 hardcoded dependencies | Constructor injection |
| `learning/manager.rs:52-59` | 5 hardcoded dependencies | Constructor injection |
| `research/manager.rs:47-55` | 4 hardcoded dependencies | Constructor injection |
| `safety/validation.rs:27` | `RiskScorer::new()` | Constructor injection |
| `agents/orchestrator.rs:92-93` | Scheduler, Coordinator | Constructor injection |
| All providers | `Arc::new(Client::new())` | Inject HTTP client trait |
| All providers | `Arc::new(TokenCounter::new())` | Inject token counter trait |

### Global State to Eliminate

| Location | Global | Fix |
|----------|--------|-----|
| `cli/src/di.rs:11` | `static DI_CONTAINER: OnceLock` | Scoped container |
| `tui/src/di.rs:11` | `static DI_CONTAINER: OnceLock` | Scoped container |
| `cli/src/lifecycle.rs:279` | `static LIFECYCLE_MANAGER: OnceLock` | Pass as parameter |
| `tui/src/lifecycle.rs:317` | `static TUI_LIFECYCLE_MANAGER: OnceLock` | Pass as parameter |
| `providers/src/redaction.rs:103` | `static FILTER: OnceLock` | Register in container |

---

## Missing Abstractions for DI

### Required New Traits

```rust
// In ricecoder-domain/src/ports/

/// Session storage abstraction
pub trait SessionStore: Send + Sync {
    async fn save(&self, session: &Session) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &SessionId) -> Result<Option<Session>, DomainError>;
    async fn find_active(&self) -> Result<Vec<Session>, DomainError>;
    async fn delete(&self, id: &SessionId) -> Result<(), DomainError>;
}

/// Cache backend abstraction
pub trait CacheBackend: Send + Sync {
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, CacheError>;
    async fn set(&self, key: &str, value: Vec<u8>, ttl: Duration) -> Result<(), CacheError>;
    async fn delete(&self, key: &str) -> Result<(), CacheError>;
    async fn clear(&self) -> Result<(), CacheError>;
}

/// Configuration source abstraction
pub trait ConfigSource: Send + Sync {
    fn get(&self, key: &str) -> Option<String>;
    fn get_typed<T: DeserializeOwned>(&self, key: &str) -> Result<T, ConfigError>;
    fn watch(&self, key: &str) -> BoxStream<'static, ConfigChange>;
}

/// HTTP client abstraction (for providers)
pub trait HttpClient: Send + Sync {
    async fn post(&self, url: &str, body: &[u8]) -> Result<Response, HttpError>;
    async fn get(&self, url: &str) -> Result<Response, HttpError>;
}

/// Task scheduler abstraction (for agents)
pub trait TaskScheduler: Send + Sync {
    async fn schedule(&self, task: Task) -> Result<TaskId, SchedulerError>;
    async fn cancel(&self, id: &TaskId) -> Result<(), SchedulerError>;
    async fn status(&self, id: &TaskId) -> Result<TaskStatus, SchedulerError>;
}
```

---

## Crate Consolidation Graph

### Merge Plan

```
CURRENT                                TARGET
─────────────────────────────────────────────────────────

ricecoder-config     ─┐
ricecoder-storage    ─┼──►  ricecoder-infrastructure
ricecoder-cache      ─┤
ricecoder-persistence─┘

ricecoder-help       ─┐
ricecoder-keybinds   ─┼──►  ricecoder-ui-support
ricecoder-themes     ─┘

ricecoder-agents     ─┬──►  ricecoder-agents
ricecoder-domain-agents─┘   (single crate with submodules)

ricecoder-beta       ──►  REMOVE (use feature flags)
ricecoder-activity-log─►  MERGE into ricecoder-security
ricecoder-undo-redo  ──►  MERGE into ricecoder-sessions
ricecoder-continuous-improvement ──► MERGE into ricecoder-learning
```

---

## Target Dependency Graph (30-35 crates)

```
┌─────────────────────────────────────────────────────────────────┐
│                      PRESENTATION (4)                            │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │
│  │ ricecoder-cli│  │ricecoder-tui │  │ ricecoder-api│            │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘            │
│         │                 │                 │                    │
│         │     ┌───────────┴─────────┐       │                    │
│         │     │ ricecoder-ui-support│       │                    │
│         │     └─────────────────────┘       │                    │
└─────────┼─────────────────┬─────────────────┼────────────────────┘
          │                 │                 │
          ▼                 ▼                 ▼
┌─────────────────────────────────────────────────────────────────┐
│                      APPLICATION (6)                             │
│                                                                  │
│  ┌──────────────────┐  ┌──────────────┐  ┌──────────────────┐    │
│  │ricecoder-        │  │ricecoder-    │  │ricecoder-        │    │
│  │  application     │  │  agents      │  │  sessions        │    │
│  └────────┬─────────┘  └──────┬───────┘  └────────┬─────────┘    │
│           │                   │                   │              │
│  ┌────────┴─────────┐  ┌──────┴───────┐  ┌───────┴────────┐      │
│  │ricecoder-        │  │ricecoder-    │  │ricecoder-      │      │
│  │  workflows       │  │  modes       │  │  orchestration │      │
│  └──────────────────┘  └──────────────┘  └────────────────┘      │
└─────────────────────────────┬────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    INFRASTRUCTURE (12)                           │
│                                                                  │
│  ┌──────────────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │ricecoder-            │  │ricecoder-    │  │ ricecoder-   │    │
│  │  infrastructure      │  │  providers   │  │   mcp        │    │
│  │ (config+storage+     │  │              │  │              │    │
│  │  cache+persistence)  │  │              │  │              │    │
│  └──────────────────────┘  └──────────────┘  └──────────────┘    │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │
│  │ricecoder-    │  │ricecoder-    │  │ricecoder-    │            │
│  │  tools       │  │  security    │  │  files       │            │
│  └──────────────┘  └──────────────┘  └──────────────┘            │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │
│  │ricecoder-    │  │ricecoder-    │  │ricecoder-    │            │
│  │  vcs         │  │  lsp         │  │  github      │            │
│  └──────────────┘  └──────────────┘  └──────────────┘            │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │
│  │ricecoder-    │  │ricecoder-    │  │  ricegrep    │            │
│  │  images      │  │  teams       │  │              │            │
│  └──────────────┘  └──────────────┘  └──────────────┘            │
└─────────────────────────────┬────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                       DOMAIN (2)                                 │
│                                                                  │
│  ┌──────────────────────────────┐  ┌──────────────────────────┐  │
│  │      ricecoder-domain        │  │      ricegrep-core       │  │
│  │                              │  │                          │  │
│  │ - Entities (Project, Session)│  │ - Search domain logic    │  │
│  │ - Value Objects              │  │ - Index models           │  │
│  │ - Domain Services            │  │ - Query types            │  │
│  │ - Port Traits                │  │                          │  │
│  │ - Domain Events              │  │                          │  │
│  └──────────────────────────────┘  └──────────────────────────┘  │
│                                                                  │
│                    ZERO EXTERNAL DEPENDENCIES                    │
└─────────────────────────────────────────────────────────────────┘

                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      SUPPORTING (8)                              │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │
│  │ ricecoder-di │  │ricecoder-    │  │ricecoder-    │            │
│  │              │  │  completion  │  │  refactoring │            │
│  └──────────────┘  └──────────────┘  └──────────────┘            │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐            │
│  │ricecoder-    │  │ricecoder-    │  │ricecoder-    │            │
│  │  generation  │  │  specs       │  │  commands    │            │
│  └──────────────┘  └──────────────┘  └──────────────┘            │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐                              │
│  │ricecoder-    │  │ricecoder-    │                              │
│  │  hooks       │  │  learning    │                              │
│  └──────────────┘  └──────────────┘                              │
└─────────────────────────────────────────────────────────────────┘

TOTAL: ~32 crates (down from 56)
```

---

## Dependency Inversion Compliance

### Current Violations

| Violation | Location | Issue | Fix |
|-----------|----------|-------|-----|
| Presentation → Domain | TUI imports domain directly | Should go through Application | Add application services |
| Infrastructure → Application | Providers import application types | Invert via ports | Define provider ports |
| DI → All | services.rs imports 40+ crates | Should discover services | ServiceProvider pattern |

### Target Compliance

```
✅ Domain depends on: NOTHING (pure Rust)
✅ Application depends on: Domain only
✅ Infrastructure depends on: Domain (ports only)
✅ Presentation depends on: Application + Domain DTOs
✅ DI depends on: ServiceProvider trait only
```

---

## Summary

| Metric | Current | Target |
|--------|---------|--------|
| Total crates | 56 | 30-35 |
| DI imports | 40+ crates | 1 trait |
| Hardcoded dependencies | 324+ | 0 |
| Global statics | 7 | 0 |
| Layer violations | 3+ | 0 |
| Missing abstractions | 10 | 0 |
