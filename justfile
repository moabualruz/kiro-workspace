set shell := ["bash", "-euo", "pipefail", "-c"]

ci:
    just -f projects/automation/justfile ci
