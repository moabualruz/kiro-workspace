# Security Audit Baseline Report

**Date**: 2025-12-25  
**Task**: 1.3 - Run security audit baseline  
**Spec**: ricecoder-alpha-architecture  
**Requirement**: R10 (Security and Quality Audit)

---

## Executive Summary

| Metric | Result | Status |
|--------|--------|--------|
| **Vulnerabilities Found** | 4 | ❌ FAIL |
| **Warnings Found** | 8 | ⚠️ WARN |
| **cargo-deny** | Not installed | ❌ BLOCKED |
| **R10 Compliance** | NOT MET | ❌ |

---

## 1. cargo audit Results

**Command**: `cargo audit --no-fetch`  
**Database**: RustSec Advisory Database (881 advisories)  
**Dependencies Scanned**: 959 crates

### 1.1 Vulnerabilities (4 found)

#### RUSTSEC-2025-0009: ring 0.17.9 - AES Panic
- **Severity**: Not specified
- **Title**: Some AES functions may panic when overflow checking is enabled
- **Solution**: Upgrade to >=0.17.12
- **Impact**: Affects TLS/crypto stack via rustls chain
- **Affected Crates**: 
  - reqwest (0.11.27, 0.12.26)
  - tokio-rustls
  - jsonwebtoken
  - All crates depending on TLS

#### RUSTSEC-2023-0071: rsa 0.9.9 - Marvin Attack
- **Severity**: 5.9 (MEDIUM)
- **Title**: Potential key recovery through timing sidechannels
- **Solution**: NO FIXED UPGRADE AVAILABLE
- **Impact**: RSA key recovery vulnerability
- **Affected Crates**:
  - sqlx-mysql 0.8.0
  - openidconnect 3.5.0
  - ricecoder-security, ricecoder-monitoring

#### RUSTSEC-2024-0363: sqlx 0.8.0 - Binary Protocol Issue
- **Severity**: Not specified
- **Title**: Binary Protocol Misinterpretation caused by Truncating or Overflowing Casts
- **Solution**: Upgrade to >=0.8.1
- **Impact**: Database protocol handling
- **Affected Crates**:
  - ricecoder-monitoring
  - ricecoder-continuous-improvement

#### RUSTSEC-2020-0071: time 0.1.45 - Potential Segfault
- **Severity**: 6.2 (MEDIUM)
- **Title**: Potential segfault in the time crate
- **Solution**: Upgrade to >=0.2.23
- **Impact**: Memory safety issue
- **Affected Crates**:
  - zip 0.5.13 → onnxruntime-sys → ricegrep

### 1.2 Warnings (8 found)

| Advisory | Crate | Version | Type | Recommended |
|----------|-------|---------|------|-------------|
| RUSTSEC-2024-0375 | atty | 0.2.14 | unmaintained | Use std::io::IsTerminal |
| RUSTSEC-2021-0141 | dotenv | 0.15.0 | unmaintained | Use dotenvy |
| RUSTSEC-2025-0057 | fxhash | 0.2.1 | unmaintained | Use rustc-hash |
| RUSTSEC-2025-0119 | number_prefix | 0.4.0 | unmaintained | Use humansize |
| RUSTSEC-2024-0436 | paste | 1.0.15 | unmaintained | No alternative (dtolnay) |
| RUSTSEC-2020-0163 | term_size | 0.3.2 | unmaintained | Use terminal_size |
| RUSTSEC-2024-0320 | yaml-rust | 0.4.5 | unmaintained | Use yaml-rust2 |
| RUSTSEC-2021-0145 | atty | 0.2.14 | unsound | Potential unaligned read |

---

## 2. cargo deny check Results

**Status**: BLOCKED - cargo-deny not installed

**Installation Required**:
```bash
cargo install cargo-deny
```

**Existing Configuration**: `deny.toml` exists with:
- License policy: MIT, Apache-2.0, BSD-2/3, ISC, CC0-1.0, 0BSD, Zlib allowed
- Copyleft licenses: DENIED (AGPL, GPL, LGPL, EPL, MPL, CDDL, CECILL)
- Unknown registries: DENIED
- Git sources: Allowed from specific trusted repos

---

## 3. Remediation Plan

### 3.1 Critical (Block Release)

| Priority | Vulnerability | Action | Complexity |
|----------|---------------|--------|------------|
| P0 | ring 0.17.9 | Upgrade to >=0.17.12 | LOW |
| P0 | sqlx 0.8.0 | **BLOCKED** - conflicts with rusqlite libsqlite3-sys | HIGH |
| P0 | time 0.1.45 | Upgrade onnxruntime-sys or patch | MEDIUM |

> **sqlx 0.8.1 Conflict**: Cannot upgrade sqlx to 0.8.1 because it requires libsqlite3-sys 0.30.1,
> which conflicts with rusqlite 0.31's requirement for libsqlite3-sys 0.28.0.
> **Resolution Options**:
> 1. Upgrade rusqlite to 0.32+ (uses libsqlite3-sys 0.30+)
> 2. Use runtime-tokio-native-tls feature to avoid sqlite dependency
> 3. Accept risk with documented justification

### 3.2 High (Document & Plan)

| Priority | Vulnerability | Action | Complexity |
|----------|---------------|--------|------------|
| P1 | rsa 0.9.9 | NO FIX AVAILABLE - Document risk acceptance | N/A |

**Risk Acceptance Required**: The `rsa` crate vulnerability has no fix. Options:
1. Accept risk with documented justification (RSA used for OpenID Connect, not direct key operations)
2. Replace openidconnect with alternative library
3. Wait for upstream fix

### 3.3 Medium (Schedule)

| Priority | Warning | Action | Complexity |
|----------|---------|--------|------------|
| P2 | atty | Replace with std::io::IsTerminal (Rust 1.70+) | LOW |
| P2 | dotenv | Replace with dotenvy | LOW |
| P2 | term_size | Replace with terminal_size | LOW |
| P2 | yaml-rust | Replace with yaml-rust2 (via syntect update) | MEDIUM |
| P3 | fxhash | Replace with rustc-hash | LOW |
| P3 | number_prefix | Replace with humansize | LOW |
| P3 | paste | Upstream issue - no action needed | N/A |

### 3.4 Tooling (Install)

| Action | Command |
|--------|---------|
| Install cargo-deny | `cargo install cargo-deny` |
| Run license check | `cargo deny check` |
| Add to CI | Add cargo-deny to CI pipeline |

---

## 4. Dependency Chain Analysis

### 4.1 ring Upgrade Impact
```
ring 0.17.9 → 0.17.12+
├── rustls 0.21.12 / 0.23.35 (may need update)
├── sct 0.7.1
├── jsonwebtoken 9.3.1
└── quinn-proto 0.11.13
```

### 4.2 sqlx Upgrade Impact
```
sqlx 0.8.0 → 0.8.1+
├── ricecoder-monitoring
└── ricecoder-continuous-improvement
```

### 4.3 time Upgrade Blocked By
```
time 0.1.45 (legacy)
└── zip 0.5.13
    └── onnxruntime-sys 0.0.14 (stale dependency)
        └── onnxruntime 0.0.14
            └── ricegrep
```

**Note**: onnxruntime ecosystem is outdated. Consider:
1. Fork and patch onnxruntime-sys
2. Use alternative ONNX runtime
3. Accept risk with documented justification

---

## 5. Verification Checklist

### 5.1 Before Release
- [ ] ring upgraded to >=0.17.12
- [ ] sqlx upgraded to >=0.8.1
- [ ] time vulnerability documented/mitigated
- [ ] rsa vulnerability risk documented
- [ ] cargo-deny installed and passing
- [ ] CI pipeline includes security checks

### 5.2 Post-Release
- [ ] Unmaintained crates scheduled for replacement
- [ ] Monitoring for rsa fix availability
- [ ] onnxruntime ecosystem evaluation

---

## 6. Traceability

| Requirement | Status | Notes |
|-------------|--------|-------|
| R10: cargo audit zero vulnerabilities | ❌ FAIL | 4 vulnerabilities found |
| R10: cargo deny check pass | ❌ BLOCKED | Tool not installed |
| R10: Document remediation plan | ✅ DONE | This document |

---

## 7. Files and Commands

### Commands Executed
```bash
cargo audit --no-fetch
```

### Files Created
- `reports/security-audit-baseline-2025-12-25.md` (this file)

### Configuration Files Reviewed
- `deny.toml` (license and source policies)

---

## Appendix: Full cargo audit Output

```
Loaded 881 security advisories (from C:\Users\mkh\.cargo\advisory-db)
Scanning Cargo.lock for vulnerabilities (959 crate dependencies)

4 vulnerabilities found:
- RUSTSEC-2025-0009 (ring)
- RUSTSEC-2023-0071 (rsa)
- RUSTSEC-2024-0363 (sqlx)
- RUSTSEC-2020-0071 (time)

8 warnings found:
- RUSTSEC-2024-0375 (atty - unmaintained)
- RUSTSEC-2021-0141 (dotenv - unmaintained)
- RUSTSEC-2025-0057 (fxhash - unmaintained)
- RUSTSEC-2025-0119 (number_prefix - unmaintained)
- RUSTSEC-2024-0436 (paste - unmaintained)
- RUSTSEC-2020-0163 (term_size - unmaintained)
- RUSTSEC-2024-0320 (yaml-rust - unmaintained)
- RUSTSEC-2021-0145 (atty - unsound)
```
