# RiceCoder Alpha — Specification Appendix

**Version**: 1.0.0  
**Status**: Draft  
**Last Updated**: 2025-12-24

> **Navigation**: [Introduction](spec-introduction.md) | [Core Sections](spec.md) | [Appendix](spec-appendix.md)

---

## Appendix A: SOLID Compliance Metrics

| Principle | Metric | Target | Measurement |
|-----------|--------|--------|-------------|
| SRP | Lines per module | <= 500 | `tokei` + custom lint |
| SRP | Functions per module | <= 10 | `cargo clippy` |
| OCP | Trait usage | 100% for extension points | Manual audit |
| LSP | Property test coverage | 100% for trait impls | Custom test harness |
| ISP | Methods per trait | <= 5 | Manual audit |
| DIP | DI coverage | 100% for services | Custom lint |

---

## Appendix B: Workspace Structure

```
ricecoder/
├── Cargo.toml (workspace root)
├── crates/
│   ├── ricecoder-domain/          # Domain layer (NO dependencies)
│   │   ├── src/
│   │   │   ├── aggregates/        # Project, Session, Spec
│   │   │   ├── entities/          # Message, Metadata
│   │   │   ├── value_objects/     # Ids, Names, Paths
│   │   │   ├── services/          # Domain service traits
│   │   │   ├── repositories/      # Repository traits
│   │   │   ├── events/            # Domain events
│   │   │   └── errors/            # Domain errors
│   │   └── Cargo.toml
│   │
│   ├── ricecoder-application/     # Application layer
│   │   ├── src/
│   │   │   ├── services/          # ProjectService, SessionService
│   │   │   ├── dto/               # Data transfer objects
│   │   │   ├── events/            # Application events
│   │   │   └── di/                # DI container
│   │   └── Cargo.toml
│   │
│   ├── ricecoder-persistence/     # Infrastructure - Persistence
│   │   ├── src/
│   │   │   └── repositories/      # SurrealDB, InMemory implementations
│   │   └── Cargo.toml
│   │
│   ├── ricecoder-providers/       # Infrastructure - AI Providers
│   │   ├── src/
│   │   │   ├── openai.rs
│   │   │   ├── claude.rs
│   │   │   └── gemini.rs
│   │   └── Cargo.toml
│   │
│   ├── ricecoder-files/           # Infrastructure - File operations
│   ├── ricecoder-cache/           # Infrastructure - Caching
│   │
│   ├── ricecoder-cli/             # Presentation - CLI
│   │   ├── src/
│   │   │   ├── commands/          # Command implementations
│   │   │   └── main.rs            # DI container setup
│   │   └── Cargo.toml
│   │
│   └── ricecoder-tui/             # Presentation - TUI
│       └── Cargo.toml
│
├── tests/                          # Integration tests
└── docs/                           # Documentation
```

---

## Document Status

| Section | Document | Status | Reviewed | Approved |
|---------|----------|--------|----------|----------|
| 1. Architectural Foundation | [spec-01-architectural-foundation.md](spec-01-architectural-foundation.md) | ✅ Complete | ⏳ Pending | ⏳ Pending |
| 2. Domain Layer | [spec-02-domain-layer.md](spec-02-domain-layer.md) | ✅ Complete | ⏳ Pending | ⏳ Pending |
| 3. Application Layer | [spec-03-application-layer.md](spec-03-application-layer.md) | ✅ Complete | ⏳ Pending | ⏳ Pending |
| 4. Infrastructure Layer | [spec-04-infrastructure-layer.md](spec-04-infrastructure-layer.md) | ✅ Complete | ⏳ Pending | ⏳ Pending |
| 5. Testing Strategy | [spec-05-testing-strategy.md](spec-05-testing-strategy.md) | ✅ Complete | ⏳ Pending | ⏳ Pending |
| 6. Success Criteria | [spec-06-success-criteria.md](spec-06-success-criteria.md) | ✅ Complete | ⏳ Pending | ⏳ Pending |
| 7. Migration Strategy | [spec-07-migration-rollout.md](spec-07-migration-rollout.md) | ✅ Complete | ⏳ Pending | ⏳ Pending |

---

**Next Steps**:
1. Review and approve this unified specification
2. Create detailed tasks.md based on this spec
3. Begin Phase 1 implementation
4. Establish CI/CD pipeline for quality gates
5. Set up test coverage tracking

---

**End of Specification**
