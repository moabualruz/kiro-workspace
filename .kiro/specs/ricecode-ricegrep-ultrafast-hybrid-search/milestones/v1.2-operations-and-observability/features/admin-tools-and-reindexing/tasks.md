# Feature Tasks — admin-tools-and-reindexing

## Overview

This document defines implementation tasks for the **admin-tools-and-reindexing** Feature. Each task traces back to Feature, Milestone, and Project requirements.

### 1. Feature Research and Alignment

- [x] 1. Feature Research and Alignment
  - Align Feature scope with Milestone and Project requirements.
  - _Requirements: F-3.3.1, M3-1.1, P-1.1_
  - _Design Sections: 1_

  - [x] 1.1 Research relevant design and domain patterns
    - Review project and milestone design sections.
    - Research domain-specific best practices for this Feature.
    - Document findings in `context/research-1.md`.
    - _Requirements: F-3.3.1_
    - _Design Sections: 1_

  - [x] 1.2 Define initial implementation plan
    - Break down additional tasks as needed.
    - _Requirements: F-3.3.1_
    - _Design Sections: 1_

### 2. Operational API Implementation

- [x] 2. Operational API Implementation
  - Surface admin commands via REST and wire them to the shared ingestion/config tooling.
  - _Requirements: F-3.3.1, F-3.3.4_
  - _Design Sections: 2, 3_

  - [x] 2.1 Implement AdminToolset helpers
    - Wire chunking, lexical ingestion, and telemetry into a reusable toolset.
    - Provide async reindexing, optimization, cache clearing, and configuration overrides.
    - _Requirements: F-3.3.1, F-3.3.2_
    - _Design Sections: 2_

  - [x] 2.2 Expose REST endpoints for admin work
    - Add `/admin/command` endpoint with reindex, optimize, clear cache, and update config actions.
    - Map errors to `GatewayError` and log summaries for telemetry.
    - _Requirements: F-3.3.3, F-3.3.4_
    - _Design Sections: 3_

  - [x] 2.3 Capture config overrides
    - Track the most recent admin-set configuration values in `AdminToolset` and expose summaries.
    - _Requirements: F-3.3.5_
    - _Design Sections: 2, 4_
