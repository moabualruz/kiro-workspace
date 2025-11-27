# Tasks: M4.F14 - Memory Optimization

## Overview

Feature F14 systematically optimizes memory allocations and reduces heap usage throughout the automation codebase. Tasks are organized into four sequential phases addressing allocation review, borrowing strategy implementation, data structure optimization, and heap allocation reduction.

## Exit Criteria

- [ ] Allocations reviewed and documented
- [ ] Borrowing strategy applied and tested
- [ ] Data structures optimized with 5%+ improvement
- [ ] Heap allocations reduced in hot paths
- [ ] `cargo build --release` succeeds without warnings
- [ ] `cargo test --all` passes with 100% success
- [ ] Memory optimization report provided with metrics

## Task Dependencies

```
F14.1 (Allocation Review)
  ↓
F14.2 (Borrowing Strategy)
  ↓
F14.3 (Data Structure Optimization)
  ↓
F14.4 (Heap Allocation Reduction)
  ↓
F14.5 (Validation & Reporting)
```

## Tasks

- [x] 1. Phase 1: Allocation Review and Analysis

  Scan the codebase to identify all memory allocations and categorize them by type and frequency. This phase establishes a baseline understanding of allocation patterns before optimization.

  - [x] 1.1 Create allocation analysis script
    - Write Rust script to scan codebase for `.clone()` calls and allocation patterns
    - Use `syn` crate to parse Rust code and identify allocation sites
    - Output results to structured format (JSON or CSV)
    - _Requirements: F14-1_

  - [x] 1.2 Analyze cloning patterns in domain layer

    - Scan `src/domain/` for all `.clone()` calls
    - Categorize by type (String cloning, Vec cloning, struct cloning)
    - Identify which clones are in hot paths vs cold paths
    - Document findings with file locations and line numbers
    - _Requirements: F14-1_

  - [x] 1.3 Analyze cloning patterns in infrastructure layer

    - Scan `src/infrastructure/` for all `.clone()` calls
    - Categorize by type and frequency
    - Identify allocation patterns in repository implementations
    - Document findings with file locations and line numbers
    - _Requirements: F14-1_

  - [x] 1.4 Analyze cloning patterns in application layer
    - Scan `src/application/` for all `.clone()` calls
    - Categorize by type and frequency
    - Identify allocation patterns in use case handlers
    - Document findings with file locations and line numbers
    - _Requirements: F14-1_

  - [x] 1.5 Generate allocation analysis report

    - Compile findings from all layers into comprehensive report
    - Prioritize optimizations by estimated memory savings and execution frequency
    - Identify top 20 optimization opportunities
    - Create `ALLOCATION_ANALYSIS.md` documenting all findings
    - _Requirements: F14-1_

- [x] 2. Phase 2: Borrowing Strategy Implementation

  Replace unnecessary cloning with borrowing references. This phase focuses on using `&str` instead of `String`, `&[T]` instead of `Vec<T>`, and applying `Cow<T>` for conditional cloning.

  - [x] 2.1 Update function signatures in domain layer

    - Replace `String` parameters with `&str` in all domain functions where ownership not required
    - Replace `Vec<T>` parameters with `&[T]` where ownership not required
    - Update return types to use references where applicable
    - Verify `cargo build --release` succeeds
    - _Requirements: F14-2_

  - [x] 2.2 Update function signatures in infrastructure layer

    - Replace `String` parameters with `&str` in repository implementations
    - Replace `Vec<T>` parameters with `&[T]` in data access functions
    - Apply `Cow<str>` for conditional cloning scenarios
    - Verify `cargo build --release` succeeds
    - _Requirements: F14-2_

  - [x] 2.3 Update function signatures in application layer

    - Replace `String` parameters with `&str` in use case handlers
    - Replace `Vec<T>` parameters with `&[T]` in command handlers
    - Apply `Cow<T>` for data that may or may not need modification
    - Verify `cargo build --release` succeeds
    - _Requirements: F14-2_

  - [x] 2.4 Update function signatures in interface layer

    - Replace `String` parameters with `&str` in CLI command handlers
    - Replace `Vec<T>` parameters with `&[T]` in argument processing
    - Verify `cargo build --release` succeeds
    - _Requirements: F14-2_

  - [x] 2.5 Run full test suite after borrowing changes

    - Execute `cargo test --all` to verify all tests pass
    - Verify no behavioral changes from borrowing optimizations
    - Document any test failures and resolutions
    - _Requirements: F14-2_

  - [x] 2.6 Write property tests for borrowing correctness

    - **Property 1: Borrowing Preserves Semantics**
    - **Validates: Requirements F14-2**
    - Create property tests verifying that borrowing changes preserve program behavior
    - Test with various input types and sizes

    - Verify properties hold across all modified functions

- [x] 3. Phase 3: Data Structure Optimization

  Optimize struct memory layouts by reordering fields to minimize padding and improve cache locality. This phase targets 5%+ memory footprint reduction.

  - [x] 3.1 Analyze struct layouts in domain layer

    - Use `cargo expand` to view struct layouts
    - Calculate padding waste in each struct
    - Identify reordering opportunities
    - Document current and optimized layouts
    - _Requirements: F14-3_

  - [x] 3.2 Reorder struct fields in domain layer

    - Reorder fields in domain entities to minimize padding
    - Group fields by size (largest to smallest)
    - Align fields to natural boundaries
    - Verify memory layout improvements (5%+ reduction target)
    - _Requirements: F14-3_

  - [x] 3.3 Analyze struct layouts in infrastructure layer

    - Use `cargo expand` to view struct layouts
    - Calculate padding waste in repository and adapter structs
    - Identify reordering opportunities
    - Document current and optimized layouts
    - _Requirements: F14-3_

  - [x] 3.4 Reorder struct fields in infrastructure layer

    - Reorder fields in infrastructure structs to minimize padding
    - Group fields by size (largest to smallest)
    - Verify memory layout improvements
    - _Requirements: F14-3_

  - [x] 3.5 Verify structure optimization doesn't break functionality

    - Execute `cargo build --release` to verify compilation
    - Run `cargo test --all` to verify all tests pass
    - Verify field access semantics are preserved
    - Document any issues and resolutions
    - _Requirements: F14-3_

  - [x] 3.6 Write property tests for structure reordering correctness

    - **Property 2: Structure Reordering Preserves Field Access**
    - **Validates: Requirements F14-3**
    - Create property tests verifying field access works correctly after reordering
    - Test with various struct types and field combinations
    - Verify properties hold across all modified structures

- [x] 4. Phase 4: Heap Allocation Reduction

  Reduce heap allocations in hot paths by using stack allocation or pre-allocated buffers. This phase targets measurable performance improvements in frequently-executed code.

  - [x] 4.1 Identify hot paths through code analysis

    - Analyze call graphs to identify frequently-executed functions
    - Review functions consuming >5% of CPU time (from profiling data)
    - Document hot paths with estimated execution frequency
    - Create `HOT_PATHS.md` documenting identified hot paths
    - _Requirements: F14-4_

  - [x] 4.2 Reduce heap allocations in hot paths

    - Replace `Vec::new()` with fixed-size arrays where size is known
    - Use `SmallVec` for collections that are usually small
    - Implement buffer reuse patterns for frequently allocated types
    - Pre-allocate capacity for growing collections
    - _Requirements: F14-4_

  - [x] 4.3 Implement stack allocation for temporary buffers

    - Replace heap-allocated temporary buffers with stack arrays
    - Use `ArrayVec` or similar for bounded collections
    - Ensure stack allocation doesn't exceed reasonable limits (e.g., 4KB)
    - Document buffer sizes and rationale
    - _Requirements: F14-4_

  - [x] 4.4 Measure memory usage before and after optimization

    - Use `valgrind` or `heaptrack` to measure heap allocations
    - Record baseline metrics before optimization
    - Record optimized metrics after changes
    - Calculate percentage reduction in allocations and heap usage
    - Document measurement methodology and results
    - _Requirements: F14-4_

  - [x] 4.5 Verify heap reduction doesn't break functionality

    - Execute `cargo build --release` to verify compilation
    - Run `cargo test --all` to verify all tests pass
    - Verify no memory safety issues introduced
    - Document any issues and resolutions
    - _Requirements: F14-4_

  - [x] 4.6 Write property tests for heap reduction correctness

    - **Property 3: Heap Reduction Maintains Memory Safety**
    - **Validates: Requirements F14-4**
    - Create property tests verifying memory safety after heap reduction
    - Test with various input sizes and types
    - Verify properties hold across all modified functions

- [ ] 5. Phase 5: Validation and Reporting

  Validate all optimizations, ensure no regressions, and generate comprehensive reporting on improvements achieved.

  - [ ] 5.1 Run full compilation and test suite
    - Execute `cargo build --release` and verify no errors or warnings
    - Execute `cargo test --all` and verify 100% success rate
    - Execute `cargo clippy --all` and verify no warnings
    - Document any issues and resolutions
    - _Requirements: F14-2, F14-3, F14-4_

  - [ ] 5.2 Verify no functionality loss
    - Run integration tests to verify end-to-end functionality
    - Test all major code generation paths
    - Test all CLI commands
    - Verify output correctness and consistency
    - _Requirements: F14-2, F14-3, F14-4_

  - [ ] 5.3 Generate memory optimization report
    - Compile all optimization metrics and improvements
    - Document allocations reviewed and optimizations applied
    - Document optimizations skipped with rationale
    - Calculate total memory savings and percentage reduction
    - Create `MEMORY_OPTIMIZATION_REPORT.md` with comprehensive findings
    - _Requirements: F14-1, F14-2, F14-3, F14-4_

  - [ ] 5.4 Document optimization patterns and best practices
    - Create guide documenting borrowing patterns applied
    - Document struct layout optimization techniques used
    - Document heap reduction strategies implemented
    - Create `OPTIMIZATION_PATTERNS.md` for future reference
    - _Requirements: F14-2, F14-3, F14-4_

  - [ ] 5.5 Checkpoint - Ensure all tests pass
    - Ensure all tests pass, ask the user if questions arise.

## Validation Commands

After feature completion, run:

```bash
cargo build --release
cargo test --all
cargo clippy --all
```

## Success Metrics

- Memory footprint reduced by 5-15%
- Allocation count reduced by 20%+ in hot paths
- All tests passing with 100% success rate
- No compiler warnings or clippy violations
- Comprehensive documentation of optimizations applied
