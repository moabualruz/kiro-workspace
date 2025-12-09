#!/bin/bash

# Create README.md and CHANGELOG.md for all crates

DATE=$(date +%Y-%m-%d)

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

get_crate_name() {
    local crate_path=$1
    grep -oP 'name\s*=\s*"\K[^"]+' "$crate_path/Cargo.toml" | head -1
}

get_crate_description() {
    local crate_path=$1
    grep -oP 'description\s*=\s*"\K[^"]+' "$crate_path/Cargo.toml" | head -1
}

create_readme() {
    local crate_path=$1
    local crate_name=$2
    local description=$3
    local readme_path="$crate_path/README.md"
    
    if [[ -f "$readme_path" ]]; then
        echo -e "${YELLOW}⊘ README.md already exists for $crate_name${NC}"
        return
    fi
    
    local snake_name=$(echo "$crate_name" | sed 's/-/_/g')
    
    cat > "$readme_path" << EOF
# $crate_name

$description

## Features

- Feature 1
- Feature 2
- Feature 3

## Installation

Add to your \`Cargo.toml\`:

\`\`\`toml
[dependencies]
$crate_name = "0.1"
\`\`\`

## Usage

\`\`\`rust
use ${snake_name}::*;

// Your code here
\`\`\`

## Documentation

For more information, see the [documentation](https://docs.rs/$crate_name).

## License

MIT
EOF
    
    echo -e "${GREEN}✓ Created README.md for $crate_name${NC}"
}

create_changelog() {
    local crate_path=$1
    local crate_name=$2
    local changelog_path="$crate_path/CHANGELOG.md"
    
    if [[ -f "$changelog_path" ]]; then
        echo -e "${YELLOW}⊘ CHANGELOG.md already exists for $crate_name${NC}"
        return
    fi
    
    cat > "$changelog_path" << EOF
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - $DATE

### Added

- Initial release

### Changed

- N/A

### Fixed

- N/A

### Removed

- N/A

### Deprecated

- N/A

### Security

- N/A
EOF
    
    echo -e "${GREEN}✓ Created CHANGELOG.md for $crate_name${NC}"
}

# Main
echo -e "${CYAN}Creating README.md and CHANGELOG.md for all crates...${NC}"
echo ""

CRATES_DIR="crates"
COUNT=0

for crate_path in "$CRATES_DIR"/*; do
    if [[ -d "$crate_path" ]]; then
        crate_name=$(get_crate_name "$crate_path")
        description=$(get_crate_description "$crate_path")
        
        create_readme "$crate_path" "$crate_name" "$description"
        create_changelog "$crate_path" "$crate_name"
        
        ((COUNT++))
    fi
done

echo ""
echo -e "${GREEN}Created files for $COUNT crates${NC}"
