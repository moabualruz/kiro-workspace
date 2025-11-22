#!/usr/bin/env python3
"""
Fix orphaned code left behind by test extraction.
This includes:
- Orphaned doc comments
- Orphaned test functions
- Unmatched braces
"""

import os
import re
from pathlib import Path

def fix_file(file_path):
    """Fix orphaned code in a file."""
    try:
        with open(file_path, 'r', encoding='utf-8') as f:
            content = f.read()
        
        original_content = content
        
        # Remove orphaned doc comments that don't document anything
        # Pattern: doc comment followed by end of file or another doc comment
        content = re.sub(r'///\s+Create a test.*?\n(?=///|$)', '', content)
        content = re.sub(r'///\s+.*?for testing.*?\n(?=///|$)', '', content)
        
        # Remove orphaned test functions that aren't in a test module
        # These are test functions at the end of the file without #[cfg(test)]
        content = re.sub(r'\n\s*#\[test\].*?(?=\n\s*#\[|$)', '', content, flags=re.DOTALL)
        content = re.sub(r'\n\s*#\[tokio::test\].*?(?=\n\s*#\[|$)', '', content, flags=re.DOTALL)
        
        # Remove orphaned doc comments for test-only functions
        content = re.sub(r'\s*///\s+Clear all.*?\(for testing\).*?\n', '', content)
        
        # Clean up multiple blank lines
        content = re.sub(r'\n\n\n+', '\n\n', content)
        
        # Ensure file ends with single newline
        content = content.rstrip() + '\n'
        
        if content != original_content:
            with open(file_path, 'w', encoding='utf-8') as f:
                f.write(content)
            return True
        return False
    
    except Exception as e:
        print(f"Error processing {file_path}: {e}")
        return False

def main():
    src_dir = Path("src")
    fixed_count = 0
    
    for rs_file in src_dir.rglob("*.rs"):
        if fix_file(rs_file):
            fixed_count += 1
            print(f"Fixed: {rs_file.relative_to(src_dir)}")
    
    print(f"\nTotal files fixed: {fixed_count}")

if __name__ == "__main__":
    main()
