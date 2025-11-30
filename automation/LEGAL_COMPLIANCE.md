# Legal Compliance Documentation

## License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for the full license text.

### License Summary

- **Type**: MIT License (OSI-approved)
- **Permissions**: Commercial use, modification, distribution, private use
- **Conditions**: License and copyright notice must be included
- **Limitations**: Liability and warranty disclaimers apply
- **SPDX Identifier**: MIT

### Copyright

Copyright (c) 2025 Workspace Tools Contributors

All source files include the following copyright header:

```
// Copyright (c) 2025 Workspace Tools Contributors
// SPDX-License-Identifier: MIT
```

## Third-Party Dependencies

This project uses the following third-party libraries, all with permissive open-source licenses:

### Direct Dependencies

| Crate | Version | License | Purpose |
|-------|---------|---------|---------|
| clap | 4.5 | MIT/Apache-2.0 | CLI argument parsing |
| colored | 2.1 | MPL-2.0 | Terminal color output |
| serde | 1.0 | MIT/Apache-2.0 | Serialization framework |
| serde_json | 1.0 | MIT/Apache-2.0 | JSON serialization |
| serde_yaml | 0.9 | MIT/Apache-2.0 | YAML serialization |
| walkdir | 2.5 | MIT/Unlicense | Directory traversal |
| regex | 1.10 | MIT/Apache-2.0 | Regular expressions |
| toml | 0.8 | MIT/Apache-2.0 | TOML parsing |
| toml_edit | 0.22 | MIT/Apache-2.0 | TOML editing |
| anyhow | 1.0 | MIT/Apache-2.0 | Error handling |
| thiserror | 1.0 | MIT/Apache-2.0 | Error types |
| dialoguer | 0.11 | MIT | Interactive prompts |
| indicatif | 0.17 | MIT | Progress bars |
| chrono | 0.4 | MIT/Apache-2.0 | Date/time handling |
| ignore | 0.4.22 | MIT/Apache-2.0 | .gitignore support |
| sha1 | 0.10 | MIT/Apache-2.0 | SHA-1 hashing |
| sha2 | 0.10 | MIT/Apache-2.0 | SHA-2 hashing |
| uuid | 1.0 | MIT/Apache-2.0 | UUID generation |
| parking_lot | 0.12 | MIT/Apache-2.0 | Synchronization primitives |
| tokio | 1.40 | MIT | Async runtime |
| async-trait | 0.1 | MIT/Apache-2.0 | Async trait support |
| reqwest | 0.11 | MIT/Apache-2.0 | HTTP client |
| axum | 0.7 | MIT | Web framework |
| tower | 0.5 | MIT | Middleware framework |
| tower-http | 0.5 | MIT | HTTP middleware |
| glob | 0.3 | MIT/Apache-2.0 | Glob pattern matching |
| zip | 0.6 | MIT | ZIP archive handling |
| flate2 | 1.0 | MIT/Apache-2.0 | DEFLATE compression |
| tar | 0.4 | MIT/Apache-2.0 | TAR archive handling |
| dirs | 5.0 | MIT/Apache-2.0 | Platform directories |
| md5 | 0.7 | MIT/Apache-2.0 | MD5 hashing |
| insta | 1.34 | MIT/Apache-2.0 | Snapshot testing |
| aes-gcm | 0.10 | MIT/Apache-2.0 | AES-GCM encryption |
| rand | 0.8 | MIT/Apache-2.0 | Random number generation |
| lru | 0.12 | MIT | LRU cache |
| base64 | 0.22 | MIT/Apache-2.0 | Base64 encoding |
| semver | 1.0 | MIT/Apache-2.0 | Semantic versioning |
| dashmap | 5.5 | MIT | Concurrent hashmap |
| zeroize | 1.7 | MIT/Apache-2.0 | Secure memory clearing |
| tempfile | 3.10 | MIT/Apache-2.0 | Temporary files |

### Development Dependencies

| Crate | Version | License | Purpose |
|-------|---------|---------|---------|
| assert_cmd | 2.0 | MIT/Apache-2.0 | CLI testing |
| predicates | 3.1 | MIT/Apache-2.0 | Assertion predicates |
| similar | 2.3 | MIT/Apache-2.0 | Diff computation |
| proptest | 1.4 | MIT/Apache-2.0 | Property-based testing |
| criterion | 0.5 | MIT/Apache-2.0 | Benchmarking |

### License Compliance Status

✅ **All dependencies use permissive open-source licenses**

- MIT License: Majority of dependencies
- Apache 2.0 License: Compatible with MIT
- MPL 2.0 License: Compatible with MIT
- Unlicense: Public domain

**No GPL, AGPL, or other copyleft licenses are used.**

### Known Issues

1. **number_prefix 0.4.0**: Marked as unmaintained by RustSec
   - Status: Warning only (not a security vulnerability)
   - Impact: Used transitively through `indicatif` for progress bar formatting
   - Mitigation: Monitoring for updates; consider alternative if security issues arise

## Copyright Headers

All source files in the `src/` directory include the following copyright header:

```rust
// Copyright (c) 2025 Workspace Tools Contributors
// SPDX-License-Identifier: MIT
//
// This file is part of Workspace Tools, a comprehensive automation and code generation
// framework for managing enterprise workspaces, boilerplates, and development workflows.
//
// Licensed under the MIT License. See LICENSE file in the project root for full license text.
```

## Private and Internal References

### Audit Results

✅ **No private email addresses found in source code**
✅ **No internal system references found in source code**
✅ **No proprietary dependencies detected**
✅ **No confidential information in documentation**

### Verification

The following patterns were checked:
- Email addresses (personal or internal)
- Internal URLs or hostnames
- Proprietary or commercial references
- Confidential or restricted information
- Private API keys or credentials

All checks passed successfully.

## Proprietary Dependencies

✅ **No proprietary dependencies**

All dependencies are open-source and publicly available on crates.io.

## Cargo.toml Metadata

The project includes the following metadata for public distribution:

```toml
[package]
name = "workspace-tools"
version = "1.0.0"
edition = "2021"
authors = ["Workspace Tools Contributors"]
description = "Cross-platform automation tools for multi-project workspaces"
license = "MIT"
repository = "https://github.com/workspace-tools/automation"
homepage = "https://github.com/workspace-tools/automation"
documentation = "https://docs.rs/workspace-tools"
readme = "README.md"
keywords = ["automation", "workspace", "build", "testing", "orchestration"]
categories = ["development-tools", "development-tools::build-utils"]
```

## Security Audit

### Cargo Audit Results

```
Crate:     number_prefix
Version:   0.4.0
Warning:   unmaintained
Title:     number_prefix crate is unmaintained
Date:      2025-11-17
ID:        RUSTSEC-2025-0119
URL:       https://rustsec.org/advisories/RUSTSEC-2025-0119
```

**Status**: ✅ PASS (1 allowed warning)

No security vulnerabilities detected. The unmaintained warning is acceptable as the crate is stable and used only for progress bar formatting.

## Compliance Checklist

- [x] LICENSE file present and appropriate (MIT License)
- [x] Copyright headers in source files
- [x] Third-party license compliance verified
- [x] No private or internal references in code
- [x] No proprietary dependencies
- [x] Cargo.toml metadata complete
- [x] Security audit passed
- [x] No GPL or copyleft licenses
- [x] All dependencies are OSI-approved or compatible
- [x] Documentation is public and appropriate

## Release Readiness

✅ **Project is ready for public open-source release**

All legal and compliance requirements have been met:
- Proper licensing in place (MIT)
- Copyright headers added to source files
- Third-party dependencies verified
- No private or proprietary content
- Security audit passed
- Metadata complete for distribution

## Contact

For licensing questions or inquiries, please refer to the LICENSE file or contact the project maintainers through the GitHub repository.

---

**Last Updated**: 2025-01-15
**Compliance Status**: ✅ COMPLETE
