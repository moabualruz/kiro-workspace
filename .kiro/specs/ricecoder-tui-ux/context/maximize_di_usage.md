# RiceCoder DI Architecture Enhancement - Implementation Tasks

## Overview
Transform RiceCoder's architecture to maximize dependency injection usage, ensure all crates are shippable independently, and create a thin TUI layer focused only on UI rendering and integration.

## Tasks

### Phase 1: Service Interface Definition (Week 1)

- [ ] 1.0 Research service interface patterns
  - Review existing service abstractions in ricecoder-domain
  - Analyze successful DI patterns in Rust ecosystem
  - Document interface design principles
  - _Requirements: Architecture modularity, testability_
  - _Design Sections: Service abstraction layers_

- [ ] 1.1 Define core service interfaces
  - Create SessionService trait in ricecoder-domain
  - Create ProviderService trait for AI providers
  - Create FileService trait for file operations
  - Create CommandService trait for command execution
  - _Requirements: Service abstraction, DI readiness_

- [ ] 1.2 Implement service interfaces
  - Create FileSessionService implementing SessionService
  - Create concrete implementations for all defined interfaces
  - Add service registration macros for common patterns
  - _Requirements: Interface implementation, backward compatibility_

- [ ] 1.3 Update DI container with new services
  - Add service registration methods to DIContainerBuilder
  - Create feature-gated service registration
  - Add service health checks for all new services
  - _Requirements: DI container enhancement, service discovery_

### Phase 2: TUI Decoupling (Week 2)

- [ ] 2.0 Analyze TUI dependencies
  - Audit current ricecoder-tui crate dependencies
  - Identify domain logic that should be moved to services
  - Document required service interfaces for TUI
  - _Requirements: TUI thinning, separation of concerns_

- [ ] 2.1 Extract business logic from TUI
  - Move session management logic to services
  - Move file operations to FileService
  - Move command execution to CommandService
  - Move provider interactions to ProviderService
  - _Requirements: UI/business logic separation_

- [ ] 2.2 Update TUI to use DI services
  - Replace direct crate dependencies with service resolution
  - Update component initialization to use DI container
  - Implement service injection in TUI components
  - _Requirements: DI integration, service resolution_

- [ ] 2.3 Create minimal TUI container
  - Implement create_minimal_tui_container() function
  - Register only UI-required services
  - Optimize container for fast TUI startup
  - _Requirements: Performance optimization, minimal dependencies_

### Phase 3: Tool Crate Standalone-ization (Week 3)

- [ ] 3.0 Audit tool crates for dependencies
  - Analyze ricecoder-benchmark dependencies
  - Analyze ricecoder-linter dependencies (if exists)
  - Analyze ricecoder-formatter dependencies (if exists)
  - Document required services for each tool
  - _Requirements: Standalone analysis, dependency mapping_

- [ ] 3.1 Create tool-specific DI containers
  - Implement create_tool_container(ToolType) function
  - Create benchmark-specific container
  - Create linter-specific container
  - Create formatter-specific container
  - _Requirements: Tool isolation, minimal containers_

- [ ] 3.2 Update tool binaries for standalone execution
  - Modify ricecoder-benchmark main.rs to use tool container
  - Ensure all tools can build with `cargo build --bin ricecoder-{tool}`
  - Add proper error handling for missing services
  - _Requirements: Standalone execution, error handling_

- [ ] 3.3 Test standalone tool execution
  - Build each tool independently
  - Test basic functionality of standalone tools
  - Verify no runtime dependencies on full application
  - _Requirements: Standalone verification, functionality testing_

### Phase 4: Integration Testing & Optimization (Week 4)

- [ ] 4.0 Integration testing of new architecture
  - Test full application with new DI architecture
  - Verify TUI works with minimal container
  - Test cross-service communication
  - _Requirements: Integration testing, compatibility_

- [ ] 4.1 Performance validation
  - Benchmark DI service resolution times
  - Measure TUI startup time with new architecture
  - Profile memory usage of service abstractions
  - _Requirements: Performance validation, optimization_

- [ ] 4.2 Documentation and examples
  - Update READMEs for standalone tool installation
  - Create examples of service interface usage
  - Document DI container configuration options
  - _Requirements: Documentation, developer experience_

- [ ] 4.3 Final validation and cleanup
  - Remove deprecated direct dependencies
  - Update CI/CD for standalone tool builds
  - Final integration testing across all components
  - _Requirements: Cleanup, validation, deployment readiness_

## Success Criteria

### Architecture Goals
- ✅ TUI crate has <5 direct crate dependencies
- ✅ All tool crates build and run independently
- ✅ 100% service resolution through DI container
- ✅ Clear service interface abstractions

### Performance Goals
- ✅ <1ms average DI service resolution
- ✅ <10% memory overhead from DI abstractions
- ✅ <5% build time increase from new architecture

### Quality Goals
- ✅ All crates pass independent testing
- ✅ No runtime failures from service resolution
- ✅ Backward compatibility maintained during migration

## Risk Mitigation

### Rollback Plan
- Feature flags control new architecture adoption
- Gradual migration prevents breaking changes
- Comprehensive testing before full rollout

### Monitoring
- Service resolution metrics added to monitoring
- Performance benchmarks track regression
- Error rates monitored for service failures

## Dependencies

### Internal Dependencies
- ricecoder-di crate must be stable and feature-complete
- Service interfaces must be well-defined before migration
- Tool crates must have clear boundaries

### External Dependencies
- DI container performance must meet requirements
- Service abstraction must not impact hot reload
- Standalone builds must work in CI/CD environment