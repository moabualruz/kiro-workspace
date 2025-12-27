# Projects Workspace

Multi-project workspace. **cd into project before running commands.**

## Commands by Language

| Lang | Build | Test | Single Test | Lint |
|------|-------|------|-------------|------|
| Rust | `cargo build` | `cargo test` | `cargo test test_name` | `cargo clippy` |
| TypeScript | `bun run build` | `bun test` | `bun test file.test.ts` | `biome check .` |
| Go | `go build ./...` | `go test ./...` | `go test -run TestName` | `golangci-lint run` |
| Python | `uv sync` | `pytest` | `pytest test_file.py::test_name` | `ruff check .` |

## Code Style

- **Rust**: `cargo fmt`; use `?` for errors, no `unwrap()` in lib code
- **TypeScript**: Biome; `semi: false`, `printWidth: 120`
- **Go**: `gofumpt`; follow `.golangci.yml`
- **Python**: Ruff; type hints required

## Project Notes

- **opencode**: `bun` + `turbo`. Full check: `bun turbo typecheck`
- **mgrep**: Tests use `bats`. Run `bun test` or `bats test/test.bats`
- **ricecoder**: Rust workspace. Single crate: `cargo test -p crate-name`
- **crustly**: Rust single-crate. Has SQLx migrations in `migrations/`
- **crush**: Go with `Taskfile.yaml`. Use `task` commands
