#!/usr/bin/env python3
"""
Agent File Generator

Generates agent behavior files from templates and shared parts.

Usage:
    python generate.py

This script reads template files from templates/, replaces placeholders like {{part-name}}
with content from parts/part-name.md, and writes the result to ../detailed-steering/agent-behavior/
"""

import os
import re


def generate_agents():
    # Directories
    script_dir = os.path.dirname(os.path.abspath(__file__))
    parts_dir = os.path.join(script_dir, "parts")
    templates_dir = os.path.join(script_dir, "templates")
    output_dir = os.path.join(script_dir, "..", "detailed-steering", "agent-behavior")

    # Ensure output directory exists
    os.makedirs(output_dir, exist_ok=True)

    # Process each template
    for template_file in os.listdir(templates_dir):
        if template_file.endswith("-template.md"):
            template_path = os.path.join(templates_dir, template_file)

            with open(template_path, "r", encoding="utf-8") as f:
                content = f.read()

            # Find all placeholders
            placeholders = re.findall(r"\{\{([a-zA-Z0-9_-]+)\}\}", content)

            # Replace each placeholder with part content
            for placeholder in placeholders:
                part_file = f"{placeholder}.md"
                part_path = os.path.join(parts_dir, part_file)

                if os.path.exists(part_path):
                    with open(part_path, "r", encoding="utf-8") as pf:
                        part_content = pf.read()
                    content = content.replace(f"{{{{{placeholder}}}}}", part_content)
                else:
                    print(
                        f"Warning: Part file {part_file} not found for placeholder {placeholder}"
                    )

            # Write output
            output_file = template_file.replace("-template", "")
            output_path = os.path.join(output_dir, output_file)

            with open(output_path, "w", encoding="utf-8") as of:
                of.write(content)

            print(f"Generated {output_file}")


if __name__ == "__main__":
    generate_agents()
