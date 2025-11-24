#!/usr/bin/env python3
"""
Documentation Link Validation Script
Purpose: Validate all markdown links in documentation directories
"""

import os
import re
import sys
from pathlib import Path
from collections import defaultdict
from datetime import datetime

# Configuration
DOCUMENTATION_DIRS = [
    ".kiro/steering",
    "best-practices",
    "knowledge-base",
    "templates",
    "checklists",
    "style-guides",
    "operations"
]

MARKDOWN_PATTERN = "*.md"
OUTPUT_FILE = ".kiro/validation-report.md"

def find_markdown_files():
    """Find all markdown files in documentation directories."""
    files = []
    for dir_path in DOCUMENTATION_DIRS:
        if os.path.exists(dir_path):
            for root, dirs, filenames in os.walk(dir_path):
                for filename in filenames:
                    if filename.endswith(".md"):
                        full_path = os.path.join(root, filename)
                        rel_path = os.path.relpath(full_path)
                        files.append((rel_path, full_path))
    return files

def extract_markdown_links(file_path, content):
    """Extract all markdown links from content."""
    links = []
    pattern = r'\[([^\]]+)\]\(([^)]+)\)'
    
    for line_num, line in enumerate(content.split('\n'), 1):
        matches = re.finditer(pattern, line)
        for match in matches:
            link_text = match.group(1)
            link_target = match.group(2)
            links.append({
                'line': line_num,
                'text': link_text,
                'target': link_target
            })
    
    return links

def resolve_relative_path(base_file, link_target):
    """Resolve a relative link path."""
    # Skip external URLs
    if link_target.startswith('http://') or link_target.startswith('https://'):
        return None
    
    # Skip anchor-only links
    if link_target.startswith('#'):
        return None
    
    # Get base directory
    base_dir = os.path.dirname(base_file)
    
    # Resolve path
    resolved = os.path.normpath(os.path.join(base_dir, link_target))
    
    return resolved

def validate_links(files):
    """Validate all links in files."""
    broken_links = []
    total_links = 0
    reference_graph = defaultdict(list)
    incoming_refs = defaultdict(int)
    
    # First pass: extract and validate links
    for rel_path, full_path in files:
        try:
            with open(full_path, 'r', encoding='utf-8') as f:
                content = f.read()
        except Exception as e:
            print(f"Error reading {rel_path}: {e}")
            continue
        
        links = extract_markdown_links(full_path, content)
        
        for link in links:
            total_links += 1
            target = link['target']
            
            # Resolve path
            resolved = resolve_relative_path(full_path, target)
            
            if resolved is None:
                # External URL or anchor - skip
                continue
            
            # Check if file exists
            if not os.path.exists(resolved):
                broken_links.append({
                    'file': rel_path,
                    'line': link['line'],
                    'text': link['text'],
                    'target': target,
                    'resolved': resolved
                })
            else:
                # Build reference graph
                resolved_rel = os.path.relpath(resolved)
                reference_graph[rel_path].append(resolved_rel)
                incoming_refs[resolved_rel] += 1
    
    # Identify orphaned files
    orphaned = []
    for rel_path, _ in files:
        if rel_path not in incoming_refs and not any(x in rel_path for x in ['README', 'INDEX', 'TEMPLATE', 'GLOSSARY']):
            orphaned.append(rel_path)
    
    return {
        'total_files': len(files),
        'total_links': total_links,
        'broken_links': broken_links,
        'orphaned_files': orphaned,
        'reference_graph': reference_graph
    }

def generate_report(results):
    """Generate validation report."""
    report = f"""# Documentation Validation Report

**Date**: {datetime.now().strftime('%Y-%m-%d %H:%M:%S')}
**Validator**: Kiro Documentation Validation Script

## Executive Summary

- Total markdown files: {results['total_files']}
- Total links checked: {results['total_links']}
- Broken links found: {len(results['broken_links'])}
- Orphaned files found: {len(results['orphaned_files'])}
- Overall status: {'PASS' if len(results['broken_links']) == 0 else 'FAIL'}

## Broken Links

"""
    
    if len(results['broken_links']) == 0:
        report += "No broken links found. PASS\n\n"
    else:
        report += "| File | Line | Link Text | Link Target |\n"
        report += "|------|------|-----------|-------------|\n"
        for link in results['broken_links']:
            report += f"| {link['file']} | {link['line']} | {link['text']} | {link['target']} |\n"
        report += "\n"
    
    ## Orphaned Files
    report += "## Orphaned Files\n\n"
    if len(results['orphaned_files']) == 0:
        report += "No orphaned files found. PASS\n\n"
    else:
        report += "| File |\n"
        report += "|------|\n"
        for file in results['orphaned_files']:
            report += f"| {file} |\n"
        report += "\n"
    
    ## Recommendations
    report += "## Recommendations\n\n"
    if len(results['broken_links']) > 0:
        report += "### Fix Broken Links\n\n"
        report += "The following broken links need to be fixed:\n\n"
        for link in results['broken_links']:
            report += f"- **{link['file']}:{link['line']}**: Update link from `{link['target']}` to correct path\n"
        report += "\n"
    
    if len(results['orphaned_files']) > 0:
        report += "### Link or Archive Orphaned Files\n\n"
        report += "The following orphaned files have no incoming references:\n\n"
        for file in results['orphaned_files']:
            report += f"- **{file}**: Add link from index or archive if obsolete\n"
        report += "\n"
    
    return report

def main():
    """Main validation function."""
    print("Starting documentation link validation...")
    
    # Find files
    print("Finding markdown files...")
    files = find_markdown_files()
    print(f"Found {len(files)} markdown files")
    
    # Validate links
    print("Validating links...")
    results = validate_links(files)
    
    # Generate report
    print("Generating report...")
    report = generate_report(results)
    
    # Save report
    with open(OUTPUT_FILE, 'w', encoding='utf-8') as f:
        f.write(report)
    
    print(f"Report saved to: {OUTPUT_FILE}")
    
    # Summary
    print("\n=== VALIDATION SUMMARY ===")
    print(f"Total files checked: {results['total_files']}")
    print(f"Total links checked: {results['total_links']}")
    print(f"Broken links: {len(results['broken_links'])}")
    print(f"Orphaned files: {len(results['orphaned_files'])}")
    
    if len(results['broken_links']) == 0:
        print("\nValidation PASSED")
        return 0
    else:
        print("\nValidation FAILED")
        return 1

if __name__ == "__main__":
    sys.exit(main())
