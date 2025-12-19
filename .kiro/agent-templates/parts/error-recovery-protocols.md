## Error Recovery Protocols
**Classification:**
- Transient: Retry with backoff (max 3)
- Configuration: Reload/retry
- Dependency: Health check/retry with breaker
- Logic: Clarification/redesign
- Security: Stop/audit log

**Actions:** Preserve state, incremental save, rollback, notify user, log comprehensively.