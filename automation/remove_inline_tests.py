#!/usr/bin/env python3
"""
Remove inline tests from Rust source files.
This script removes all #[cfg(test)] modules from source files.
"""

import os
import re
from pathlib import Path
from typing import Tuple

class TestRemover:
    def __init__(self, src_dir: str):
        self.src_dir = Path(src_dir)
        self.removed_count = 0
        self.total_removed = 0
        
    def remove_all(self):
        """Remove all inline tests from source files."""
        print("Starting inline test removal...")
        
        # Find all Rust source files
        for rs_file in self.src_dir.rglob("*.rs"):
            self.remove_from_file(rs_file)
        
        print(f"\n=== Removal Complete ===")
        print(f"Files processed: {self.removed_count}")
        print(f"Total test modules removed: {self.total_removed}")
    
    def remove_from_file(self, file_path: Path):
        """Remove tests from a single source file."""
        try:
            with open(file_path, 'r', encoding='utf-8') as f:
                content = f.read()
            
            # Remove test modules
            new_content, removed_count = self.remove_test_modules(content)
            
            if removed_count > 0:
                # Write back the modified content
                with open(file_path, 'w', encoding='utf-8') as f:
                    f.write(new_content)
                
                self.removed_count += 1
                self.total_removed += removed_count
                print(f"Removed {removed_count} test modules from {file_path.relative_to(self.src_dir)}")
        
        except Exception as e:
            print(f"Error processing {file_path}: {e}")
    
    def remove_test_modules(self, content: str) -> Tuple[str, int]:
        """Remove all #[cfg(test)] modules from content."""
        lines = content.split('\n')
        result_lines = []
        removed_count = 0
        i = 0
        
        while i < len(lines):
            line = lines[i]
            
            # Look for #[cfg(test)]
            if '#[cfg(test)]' in line:
                removed_count += 1
                
                # Skip the #[cfg(test)] line
                i += 1
                
                # Skip the mod declaration line
                if i < len(lines):
                    i += 1
                
                # Skip until we find the closing brace
                brace_count = 1
                while i < len(lines) and brace_count > 0:
                    brace_count += lines[i].count('{')
                    brace_count -= lines[i].count('}')
                    i += 1
                
                # Skip any trailing blank lines
                while i < len(lines) and lines[i].strip() == '':
                    i += 1
            else:
                result_lines.append(line)
                i += 1
        
        # Remove trailing blank lines at the end of file
        while result_lines and result_lines[-1].strip() == '':
            result_lines.pop()
        
        return '\n'.join(result_lines) + '\n', removed_count

if __name__ == "__main__":
    remover = TestRemover("src")
    remover.remove_all()
