# Traceability Matrix — RiceGrep CLI Improvements

| Requirement ID | Design Section(s) | Task(s) | Validation | Notes |
| --- | --- | --- | --- | --- |
| R.1 | D1 | 1, 1.1, 1.2, 1.3 | CLI help/output review | Command registry + flags |
| R.2 | D2 | 2, 2.1, 2.2, 2.3 | Help UX review | Help + examples |
| R.3 | D3 | 3, 3.1, 3.2, 3.3 | Config cascade validation | Output contracts |
| R.4 | D1 | 1, 1.1, 1.3 | Legacy CLI checks | Ripgrep compatibility |
| R.5 | D4, D9 | 4, 4.1, 4.2, 4.3 | Workflow validation | Watch/index/replace steps documented; MCP auto-watch delay validated |
| R.6 | D5, D6, D9 | 5, 5.1, 5.2, 5.3 | Plugin flow verification | Assisted lifecycle |
| R.7 | D6 | 5, 5.2, 5.3, 6, 6.1, 6.2 | Auth/safety checks | Safety gates |
| R.8 | D7 | 7, 7.1 | Observability checks | Endpoint stability |
| R.9 | D8 | 8, 8.1, 8.2, 8.3, 8.4, 8.5 | Documentation review | Docs + traceability |
| R.10 | D2 | 2, 2.2, 2.3 | Workflow UX review | Transparency + next steps |
| R.11 | D3, D4 | 3, 4 | Reliability review | Non-functional |
| R.12 | D5, D6 | 5, 6 | Security review | Data handling |
| R.13 | D11 | 9, 9.1 | Legacy flag mapping review | Ripgrep parity |
| R.14 | D12 | 9, 9.2 | AI flag validation | AI features |
| R.15 | D13 | 9, 9.3 | MCP/skill export validation | MCP stdio lifecycle + export-skills confirmed |
| R.16 | D14 | 9, 9.4 | Documentation accuracy review | Config alignment |
| R.17 | D15 | 10, 10.1 | GPU config validation | GPU deferral documented in README/wiki |
| R.18 | D16 | 10, 10.2 | Ripgrep alias validation | Ripgrep alias |
| R.19 | D17 | 10, 10.3 | Path search validation | File/folder search |
| R.20 | D18 | 9, 9.5 | MCP tool parity validation | OpenCode tools |
| R.21 | D19 | 9, 9.6 | Tool variant validation | Drop-in vs NL tools |
| R.22 | D13 | 9, 9.7 | `cargo test -p ricegrep` (MCP tool tests) | Stdout default + gateway proxy |
| R.23 | D20 | 12, 12.1, 12.2, 12.5 | Local-first E2E run (`ricegrep e2e`) | Local-first + server feature gating |
| R.24 | D21 | 12, 12.3, 12.4, 12.5 | Local E2E run (`ricegrep e2e` JSON report) | Local E2E harness |
| R.1-R.22 | D10 | 11, 11.1, 11.2 | `cargo test -p ricegrep`; CLI help review (`ricegrep --help`, `ricegrep mcp --help`) | Validation recorded after R.22 implementation |
