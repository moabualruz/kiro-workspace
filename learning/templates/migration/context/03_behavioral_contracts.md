# Behavioral Contracts

## Purpose

Explicit contracts for ALL functions, modules, and subsystems in the Reference System (RS). Each contract specifies:

1. **Signature** - Function name, inputs, outputs
2. **Behavior** - What the function does (not how)
3. **Side Effects** - Mutations, I/O, state changes
4. **Error Cases** - All failure modes and error handling
5. **Characterization Test** - Test(s) that verify this contract

**⚠️ CRITICAL:** If a behavior is not documented here, AI agents will assume it doesn't exist.

## Contract Methodology

<!-- FILL: How were these contracts extracted? -->

- [ ] Source code analysis (static)
- [ ] Runtime behavior observation (dynamic)
- [ ] Characterization tests (golden master, snapshot)
- [ ] Domain expert interview
- [ ] Existing documentation review

**Last Updated:** `{{last_updated_date}}`

---

## Contract Format

For each function/module/subsystem:

```
### {{function_name}}

**Location:** `{{file_path}}:{{line_number}}`  
**Signature:** `{{function_signature}}`

**Behavior:**
- [What does this function do? Use declarative language, not imperative.]

**Inputs:**
| Parameter | Type | Constraints | Default | Notes |
|-----------|------|-------------|---------|-------|
| `{{param_name}}` | `{{type}}` | <!-- FILL: e.g., non-null, > 0 --> | `{{default}}` | <!-- FILL --> |

**Outputs:**
| Return Type | Conditions | Notes |
|-------------|------------|-------|
| `{{return_type}}` | <!-- FILL: e.g., Always, On success --> | <!-- FILL --> |

**Side Effects:**
- [ ] Database write to `{{table_name}}`
- [ ] Filesystem write to `{{path}}`
- [ ] Network request to `{{endpoint}}`
- [ ] State mutation: `{{state_variable}}`
- [ ] Logging/metrics: `{{log_message}}`
- [ ] None (pure function)

**Error Cases:**
| Error Condition | Error Type | Handling | Recovery |
|----------------|------------|----------|----------|
| <!-- FILL --> | <!-- FILL: e.g., ValueError, NetworkError --> | <!-- FILL: e.g., Throw, Return null --> | <!-- FILL: e.g., Retry, Abort --> |

**Characterization Tests:**
- [ ] `{{test_file}}::{{test_name}}` - [What aspect of behavior does this test verify?]

**Behavioral Invariants:**
- [Condition that must always hold, e.g., "Result is always sorted", "Sum of outputs = sum of inputs"]

**Timing/Ordering Constraints:**
- [Does this function depend on execution order? Timing assumptions?]
```

---

## Subsystem: {{subsystem_name}}

<!-- FILL: Group related functions under subsystems -->

### Function 1: `{{function_name}}`

**Location:** `{{source_repository}}/{{file_path}}:{{line_number}}`  
**Signature:** `{{return_type}} {{function_name}}({{param1_type}} {{param1_name}}, {{param2_type}} {{param2_name}})`

**Behavior:**
- <!-- FILL: Declarative description -->
- Example: "Validates user credentials against database and returns session token"

**Inputs:**

| Parameter | Type | Constraints | Default | Notes |
|-----------|------|-------------|---------|-------|
| `{{param1_name}}` | `{{param1_type}}` | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |
| `{{param2_name}}` | `{{param2_type}}` | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Outputs:**

| Return Type | Conditions | Notes |
|-------------|------------|-------|
| `{{return_type}}` | <!-- FILL --> | <!-- FILL --> |
| `null` (or error) | <!-- FILL --> | <!-- FILL --> |

**Side Effects:**

- [ ] Database read from `{{table_name}}`
- [ ] Session token written to `{{cache_name}}`
- [ ] Login event logged to `{{log_destination}}`
- [ ] Metrics incremented: `{{metric_name}}`

**Error Cases:**

| Error Condition | Error Type | Handling | Recovery |
|----------------|------------|----------|----------|
| Invalid credentials | `AuthenticationError` | Throw exception | Return 401 to client |
| Database unavailable | `DatabaseError` | Throw exception | Retry 3 times, then fail |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Characterization Tests:**

- [ ] `tests/auth/test_login.{{test_ext}}::test_valid_login` - Verifies successful login flow
- [ ] `tests/auth/test_login.{{test_ext}}::test_invalid_password` - Verifies error handling
- [ ] `tests/auth/test_login.{{test_ext}}::test_database_failure` - Verifies retry logic

**Behavioral Invariants:**

- Session token length always 32 characters
- Session token expires in exactly 3600 seconds
- Login attempt always logged (success or failure)

**Timing/Ordering Constraints:**

- Must execute within 200ms (SLA requirement)
- Database query must complete before session token generated
- No concurrent login attempts for same user (lock required)

---

### Function 2: `{{function_name}}`

<!-- FILL: Repeat structure from Function 1 -->

---

## Subsystem: {{subsystem_name}}

<!-- FILL: Repeat structure from Subsystem 1 -->

---

## Edge Cases & Corner Cases

**⚠️ CRITICAL:** These are often overlooked during migration.

| Edge Case | Location | Behavior | Test Reference |
|-----------|----------|----------|----------------|
| Empty input array | `{{file_path}}:{{line_number}}` | <!-- FILL: What happens? --> | `{{test_name}}` |
| Null/None input | `{{file_path}}:{{line_number}}` | <!-- FILL --> | `{{test_name}}` |
| Very large input (>1MB) | `{{file_path}}:{{line_number}}` | <!-- FILL --> | `{{test_name}}` |
| Concurrent requests | `{{file_path}}:{{line_number}}` | <!-- FILL --> | `{{test_name}}` |
| Network timeout | `{{file_path}}:{{line_number}}` | <!-- FILL --> | `{{test_name}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## State Machines & Workflows

<!-- FILL: If subsystem has state machines or multi-step workflows -->

### Workflow: `{{workflow_name}}`

**States:**
1. `{{state_1}}` - [Description]
2. `{{state_2}}` - [Description]
3. `{{state_3}}` - [Description]

**Transitions:**

| From State | Event | To State | Side Effects | Test |
|------------|-------|----------|--------------|------|
| `{{state_1}}` | `{{event_name}}` | `{{state_2}}` | <!-- FILL --> | `{{test_name}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Invariants:**
- [State constraints that must always hold]

**Characterization Tests:**
- [ ] `{{test_name}}` - Verifies full workflow from start to end

---

## Concurrency & Race Conditions

**⚠️ Known race conditions in RS (preserved for behavioral equivalence):**

| Location | Race Condition | Impact | Mitigation in RS | Preserve in Target? |
|----------|----------------|--------|------------------|---------------------|
| `{{file_path}}:{{line_number}}` | <!-- FILL: Describe race --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL: Yes/No --> |
| <!-- Example --> payment_processor.js:215 | Double charge if user clicks twice | Rare, <0.01% | None (known bug) | Yes (preserve bug for behavioral equivalence) |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Performance Contracts

<!-- FILL: If performance is part of behavioral contract -->

| Function | Input Size | Max Latency | Max Memory | Test |
|----------|------------|-------------|------------|------|
| `{{function_name}}` | <!-- FILL --> | <!-- FILL: e.g., 50ms --> | <!-- FILL: e.g., 10MB --> | `{{test_name}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## External API Contracts

<!-- FILL: If RS calls external APIs, document expected behavior -->

| API | Endpoint | Request | Response | Error Handling | Test |
|-----|----------|---------|----------|----------------|------|
| `{{api_name}}` | `{{endpoint_url}}` | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> Stripe | POST /v1/charges | {amount, currency, source} | {id, status} | Retry on 5xx, fail on 4xx | test_stripe_charge.py::test_successful_charge |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Database Contracts

<!-- FILL: If RS interacts with databases -->

| Table | Operation | Inputs | Outputs | Constraints | Test |
|-------|-----------|--------|---------|-------------|------|
| `{{table_name}}` | <!-- FILL: SELECT/INSERT/UPDATE/DELETE --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> users | SELECT | user_id | user object | user_id must exist | test_user_lookup.py::test_valid_user |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Filesystem Contracts

<!-- FILL: If RS reads/writes files -->

| File/Directory | Operation | Format | Error Handling | Test |
|----------------|-----------|--------|----------------|------|
| `{{path}}` | <!-- FILL: Read/Write/Delete --> | <!-- FILL --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> /tmp/uploads/*.jpg | Read | JPEG binary | Fail if corrupt, skip if not JPEG | test_image_processor.py::test_invalid_image |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Validation Checklist

- [ ] All public functions documented
- [ ] All side effects listed (database, filesystem, network, state)
- [ ] All error cases documented with handling strategy
- [ ] All characterization tests referenced
- [ ] Edge cases and corner cases covered
- [ ] Concurrency/race conditions documented
- [ ] Performance contracts specified (if applicable)
- [ ] External API contracts documented (if applicable)
- [ ] Database contracts documented (if applicable)
- [ ] Filesystem contracts documented (if applicable)
- [ ] All behavioral invariants listed
- [ ] No "TODO" or "FILL" markers remain

## Coverage Metrics

| Metric | Value | Target | Status |
|--------|-------|--------|--------|
| Functions Documented | `{{documented_count}}` | `{{total_function_count}}` | <!-- FILL: ✅/⚠️/❌ --> |
| Characterization Tests | `{{test_count}}` | `{{documented_count}}` (1:1) | <!-- FILL --> |
| Test Pass Rate | `{{pass_rate}}%` | 100% | <!-- FILL --> |
| Coverage (Lines) | `{{coverage_percent}}%` | ≥80% | <!-- FILL --> |

## Notes

<!-- FILL: Any additional context, assumptions, or open questions -->

**Next Steps:**  
Once contracts documented and tests passing, proceed to `04_reference_status.md` to track RS verification status.
