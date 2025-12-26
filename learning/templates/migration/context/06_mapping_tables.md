# Mapping Tables

## Purpose

Explicit mappings between Reference System (RS) and Target System constructs. These mappings guide translation during port execution and prevent agent hallucination.

**⚠️ CRITICAL:** If a mapping is not documented here, agents MUST ask before assuming a translation.

## Mapping Coverage

| Category | RS Count | Target Count | Mapped | Unmapped | Coverage |
|----------|----------|--------------|--------|----------|----------|
| **Types** | `{{rs_type_count}}` | `{{target_type_count}}` | `{{mapped_type_count}}` | `{{unmapped_type_count}}` | `{{type_coverage}}%` |
| **Errors** | `{{rs_error_count}}` | `{{target_error_count}}` | `{{mapped_error_count}}` | `{{unmapped_error_count}}` | `{{error_coverage}}%` |
| **Events** | `{{rs_event_count}}` | `{{target_event_count}}` | `{{mapped_event_count}}` | `{{unmapped_event_count}}` | `{{event_coverage}}%` |
| **APIs** | `{{rs_api_count}}` | `{{target_api_count}}` | `{{mapped_api_count}}` | `{{unmapped_api_count}}` | `{{api_coverage}}%` |
| **State** | `{{rs_state_count}}` | `{{target_state_count}}` | `{{mapped_state_count}}` | `{{unmapped_state_count}}` | `{{state_coverage}}%` |

**Target Coverage:** ≥95% for all categories

**Last Updated:** `{{last_updated_date}}`

---

## Type Mappings

**Purpose:** Map RS types (primitives, classes, structs) to Target equivalents.

| RS Type | Target Type | Direct? | Translation Logic | Notes |
|---------|-------------|---------|-------------------|-------|
| `{{rs_type}}` | `{{target_type}}` | <!-- FILL: Yes/No --> | <!-- FILL: If not direct, describe transformation --> | <!-- FILL --> |
| <!-- Example --> `string` (Python) | `String` (Rust) | Yes | Direct mapping | UTF-8 by default in both |
| <!-- Example --> `int` (Python) | `i64` (Rust) | No | Bounded: Python int is arbitrary precision, Rust i64 is 64-bit | Validate range before conversion |
| <!-- Example --> `dict[str, Any]` (Python) | `HashMap<String, serde_json::Value>` (Rust) | No | Deserialize to dynamic JSON value | Type safety lost, validate at runtime |
| <!-- Example --> `Optional[User]` (Python) | `Option<User>` (Rust) | Yes | Direct mapping | Both represent nullable values |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Primitive Mappings

| RS Primitive | Target Primitive | Gotchas |
|--------------|------------------|---------|
| `{{rs_primitive}}` | `{{target_primitive}}` | <!-- FILL --> |
| <!-- Example --> `bool` | `bool` | Direct mapping |
| <!-- Example --> `float` (Python) | `f64` (Rust) | NaN/Infinity handling differs |
| <!-- Example --> `bytes` (Python) | `Vec<u8>` (Rust) | Direct mapping |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Collection Mappings

| RS Collection | Target Collection | Translation Logic | Notes |
|---------------|-------------------|-------------------|-------|
| `{{rs_collection}}` | `{{target_collection}}` | <!-- FILL --> | <!-- FILL --> |
| <!-- Example --> `list[T]` (Python) | `Vec<T>` (Rust) | Direct mapping | Order preserved |
| <!-- Example --> `set[T]` (Python) | `HashSet<T>` (Rust) | Direct mapping | No order guarantee |
| <!-- Example --> `dict[K, V]` (Python) | `HashMap<K, V>` (Rust) | Direct mapping | K must implement Hash + Eq |
| <!-- Example --> `tuple[T1, T2]` (Python) | `(T1, T2)` (Rust) | Direct mapping | Fixed-size tuples |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Custom Type Mappings

| RS Type | Target Type | Fields Mapping | Translation Logic | Test |
|---------|-------------|----------------|-------------------|------|
| `{{rs_custom_type}}` | `{{target_custom_type}}` | <!-- FILL --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> `UserDTO` (Python) | `UserDto` (Rust) | `id: int → id: i64`, `name: str → name: String` | 1:1 field mapping | test_user_dto_conversion |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Error Mappings

**Purpose:** Map RS error types/codes to Target error types.

| RS Error | Target Error | Recovery Strategy | Translation Logic | Test |
|----------|--------------|-------------------|-------------------|------|
| `{{rs_error}}` | `{{target_error}}` | <!-- FILL: Retry / Abort / Fallback --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> `ValueError` (Python) | `AppError::InvalidInput` (Rust) | Abort, return 400 | Map Python exception to Rust error enum | test_value_error_handling |
| <!-- Example --> `DatabaseError` (Python) | `AppError::DatabaseError` (Rust) | Retry 3 times | Wrap underlying DB error | test_db_error_retry |
| <!-- Example --> `TimeoutError` (Python) | `AppError::Timeout` (Rust) | Abort, return 504 | Direct mapping | test_timeout_handling |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Error Code Mappings (if applicable)

| RS Error Code | Target Error Code | HTTP Status | Description |
|---------------|-------------------|-------------|-------------|
| `{{rs_code}}` | `{{target_code}}` | `{{http_status}}` | <!-- FILL --> |
| <!-- Example --> `ERR_USER_NOT_FOUND` | `USER_NOT_FOUND` | 404 | User ID does not exist |
| <!-- Example --> `ERR_INVALID_INPUT` | `INVALID_INPUT` | 400 | Request validation failed |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Error Context Preservation

**Rule:** All error context (message, stack trace, cause) must be preserved during translation.

| RS Error Field | Target Error Field | Transformation |
|----------------|-------------------|----------------|
| `message` | `message` | Direct copy |
| `stack_trace` | `backtrace` | Convert format if needed |
| `cause` | `source` | Wrap nested error |

---

## Event Mappings

**Purpose:** Map RS events (domain/integration) to Target events.

| RS Event | Target Event | Schema Changes | Translation Logic | Test |
|----------|--------------|----------------|-------------------|------|
| `{{rs_event}}` | `{{target_event}}` | <!-- FILL: None / Added fields / Removed fields --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> `UserCreated` (Python dict) | `UserCreatedEvent` (Rust struct) | Added `event_id`, `timestamp` | Serialize dict to struct, add metadata | test_user_created_event |
| <!-- Example --> `PaymentProcessed` | `PaymentProcessedEvent` | None (1:1) | Direct mapping | test_payment_processed_event |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Event Schema Versioning

| Event Name | RS Version | Target Version | Compatibility | Migration Path |
|------------|------------|----------------|---------------|----------------|
| `{{event_name}}` | `{{rs_version}}` | `{{target_version}}` | <!-- FILL: Backward / Forward / Breaking --> | <!-- FILL --> |
| <!-- Example --> `UserCreated` | v1 | v2 | Backward (v2 adds optional fields) | Old consumers ignore new fields |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## API Mappings

**Purpose:** Map RS API endpoints/functions to Target equivalents.

| RS Endpoint/Function | Target Endpoint/Function | Changes | Translation Logic | Test |
|----------------------|-------------------------|---------|-------------------|------|
| `{{rs_api}}` | `{{target_api}}` | <!-- FILL: None / Path / Method / Params --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> `GET /users/:id` (Flask) | `GET /users/{id}` (Axum) | Path param syntax only | Direct mapping | test_get_user_endpoint |
| <!-- Example --> `POST /payments` (JSON body) | `POST /payments` (JSON body) | None | Direct mapping | test_create_payment_endpoint |
| <!-- Example --> `create_user(name, email)` | `create_user(name: String, email: String) -> Result<User, AppError>` | Added return type, error handling | Wrap in Result | test_create_user_function |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### API Parameter Mappings

| RS Parameter | Target Parameter | Type Change | Validation | Notes |
|--------------|------------------|-------------|------------|-------|
| `{{rs_param}}` | `{{target_param}}` | <!-- FILL: Yes/No --> | <!-- FILL: Validation rules --> | <!-- FILL --> |
| <!-- Example --> `user_id: int` | `user_id: i64` | Yes (unbounded → bounded) | Must be > 0 | Validate in request handler |
| <!-- Example --> `email: str` | `email: String` | No | Must match email regex | Use validator crate |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### API Response Mappings

| RS Response | Target Response | Schema Changes | Translation Logic | Test |
|-------------|-----------------|----------------|-------------------|------|
| `{{rs_response}}` | `{{target_response}}` | <!-- FILL --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> `{"id": 1, "name": "Alice"}` (JSON dict) | `UserResponse { id: 1, name: "Alice" }` (JSON struct) | None | Serialize struct to JSON | test_user_response_serialization |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## State Mappings

**Purpose:** Map RS state (database schema, in-memory state) to Target equivalents.

### Database Schema Mappings

| RS Table/Collection | Target Table/Collection | Schema Changes | Migration Script | Notes |
|---------------------|------------------------|----------------|------------------|-------|
| `{{rs_table}}` | `{{target_table}}` | <!-- FILL: None / Added columns / Removed columns --> | `{{migration_file}}` | <!-- FILL --> |
| <!-- Example --> `users` (PostgreSQL) | `users` (PostgreSQL) | None (same schema) | N/A | Direct reuse |
| <!-- Example --> `sessions` (Redis key-value) | `sessions` (PostgreSQL table) | Changed storage model | migrations/001_sessions.sql | Trade performance for consistency |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Database Field Mappings

| RS Table | RS Field | Target Table | Target Field | Type Change | Constraint Change | Notes |
|----------|----------|--------------|--------------|-------------|-------------------|-------|
| `{{rs_table}}` | `{{rs_field}}` | `{{target_table}}` | `{{target_field}}` | <!-- FILL: Yes/No --> | <!-- FILL --> | <!-- FILL --> |
| <!-- Example --> `users` | `id: serial` | `users` | `id: BIGSERIAL` | Yes (int → bigint) | None | Support larger ID space |
| <!-- Example --> `users` | `email: VARCHAR(255)` | `users` | `email: VARCHAR(255)` | No | Added UNIQUE constraint | Prevent duplicate emails |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### In-Memory State Mappings

| RS State | Target State | Lifetime | Synchronization | Notes |
|----------|--------------|----------|-----------------|-------|
| `{{rs_state}}` | `{{target_state}}` | <!-- FILL: Request / Application / Global --> | <!-- FILL: Lock / Channel / Atomic --> | <!-- FILL --> |
| <!-- Example --> `current_user` (thread-local) | `current_user` (request context) | Request | N/A (single-threaded per request) | Axum extractors handle this |
| <!-- Example --> `cache` (global dict) | `cache: Arc<Mutex<HashMap>>` | Application | Mutex | Shared across threads |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Function/Method Mappings

**Purpose:** Map RS functions/methods to Target equivalents.

| RS Function | Target Function | Signature Change | Translation Logic | Test |
|-------------|-----------------|------------------|-------------------|------|
| `{{rs_function}}` | `{{target_function}}` | <!-- FILL: Yes/No --> | <!-- FILL --> | `{{test_name}}` |
| <!-- Example --> `def calculate_total(items)` (Python) | `fn calculate_total(items: &[Item]) -> f64` (Rust) | Yes (added types, reference) | Direct logic port, use iterators | test_calculate_total |
| <!-- Example --> `user.save()` (Python ORM method) | `user_repo.save(user)` (Rust repository pattern) | Yes (instance method → free function) | Repository pattern, explicit transaction | test_user_save |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Unmapped Items (TO BE RESOLVED)

**⚠️ CRITICAL:** These items have NO mapping yet. MUST resolve before porting.

### Unmapped Types

| RS Type | Reason | Resolution Plan | Owner | Due Date |
|---------|--------|-----------------|-------|----------|
| `{{rs_type}}` | <!-- FILL: No equivalent / Unclear --> | <!-- FILL --> | `{{owner}}` | `{{due_date}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Unmapped Errors

| RS Error | Reason | Resolution Plan | Owner | Due Date |
|----------|--------|-----------------|-------|----------|
| `{{rs_error}}` | <!-- FILL --> | <!-- FILL --> | `{{owner}}` | `{{due_date}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Unmapped Events

| RS Event | Reason | Resolution Plan | Owner | Due Date |
|----------|--------|-----------------|-------|----------|
| `{{rs_event}}` | <!-- FILL --> | <!-- FILL --> | `{{owner}}` | `{{due_date}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Unmapped APIs

| RS API | Reason | Resolution Plan | Owner | Due Date |
|--------|--------|-----------------|-------|----------|
| `{{rs_api}}` | <!-- FILL --> | <!-- FILL --> | `{{owner}}` | `{{due_date}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Unmapped State

| RS State | Reason | Resolution Plan | Owner | Due Date |
|----------|--------|-----------------|-------|----------|
| `{{rs_state}}` | <!-- FILL --> | <!-- FILL --> | `{{owner}}` | `{{due_date}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Mapping Validation

### Validation Checklist

- [ ] All RS types mapped (≥95% coverage)
- [ ] All RS errors mapped (≥95% coverage)
- [ ] All RS events mapped (≥95% coverage)
- [ ] All RS APIs mapped (≥95% coverage)
- [ ] All RS state mapped (≥95% coverage)
- [ ] Unmapped items documented with resolution plan
- [ ] All mappings have characterization tests
- [ ] No "TODO" or "FILL" markers in mapped items

### Mapping Tests

| Mapping Category | Test Count | Passing | Failing | Coverage |
|------------------|------------|---------|---------|----------|
| **Type Mappings** | `{{type_test_count}}` | `{{type_passing}}` | `{{type_failing}}` | `{{type_coverage}}%` |
| **Error Mappings** | `{{error_test_count}}` | `{{error_passing}}` | `{{error_failing}}` | `{{error_coverage}}%` |
| **Event Mappings** | `{{event_test_count}}` | `{{event_passing}}` | `{{event_failing}}` | `{{event_coverage}}%` |
| **API Mappings** | `{{api_test_count}}` | `{{api_passing}}` | `{{api_failing}}` | `{{api_coverage}}%` |
| **State Mappings** | `{{state_test_count}}` | `{{state_passing}}` | `{{state_failing}}` | `{{state_coverage}}%` |

**Test Location:** `{{mapping_test_directory}}`

---

## Evolution & Maintenance

### Mapping Change Process

1. Identify new RS construct or change in mapping
2. Propose mapping in this document
3. Review with team
4. Update mapping tests
5. Update enforcement (if applicable)

### Mapping Version History

| Version | Date | Changes | Author |
|---------|------|---------|--------|
| `{{version}}` | `{{date}}` | <!-- FILL --> | `{{author}}` |
| <!-- Example --> v1.1.0 | 2024-01-20 | Added error code mappings, updated type mappings | @tech_lead |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Notes

<!-- FILL: Any additional context, mapping rationale, or open questions -->

**Next Steps:**  
Use these mappings during Phase 3 (Port Execution) to ensure accurate translation from RS to Target.
