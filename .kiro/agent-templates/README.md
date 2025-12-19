# Agent Templates and Parts

This folder contains templates and shared parts for generating agent behavior files.

## Structure

- `templates/` - Base template files for each agent (e.g., `main-agent-template.md`)
- `parts/` - Shared content parts (e.g., `file-management.md`)
- `generate.py` - Script to generate final agent files

## Usage

1. Edit templates in `templates/` with placeholders like `{{part-name}}`
2. Edit shared content in `parts/`
3. Run `python generate.py` to generate files in `../detailed-steering/agent-behavior/`

## Adding Shared Content

1. Create a new part file in `parts/` (e.g., `new-section.md`)
2. Add placeholder `{{new-section}}` in relevant templates
3. Run generate script

This avoids manual rewrites of repeated content across agent files.