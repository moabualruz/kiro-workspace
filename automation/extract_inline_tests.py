#!/usr/bin/env python3
"""
Extract inline tests from Rust source files into standalone test files.
This script processes all #[cfg(test)] modules and creates corresponding test files.
"""

import os
import re
from pathlib import Path
from typing import List, Tuple, Optional

class TestExtractor:
    def __init__(self, src_dir: str, tests_dir: str):
        self.src_dir = Path(src_dir)
        self.tests_dir = Path(tests_dir)
        self.extracted_count = 0
        self.total_tests = 0
        
    def extract_all(self):
        """Extract all inline tests from source files."""
        print("Starting test extraction...")
        
        # Find all Rust source files
        for rs_file in self.src_dir.rglob("*.rs"):
            self.extract_from_file(rs_file)
        
        print(f"\n=== Extraction Complete ===")
        print(f"Files processed: {self.extracted_count}")
        print(f"Total test modules found: {self.total_tests}")
    
    def extract_from_file(self, file_path: Path):
        """Extract tests from a single source file."""
        try:
            with open(file_path, 'r', encoding='utf-8') as f:
                content = f.read()
            
            # Find all test modules
            test_modules = self.find_test_modules(content)
            
            if test_modules:
                # Create target test file
                relative_path = file_path.relative_to(self.src_dir)
                test_file_path = self.tests_dir / relative_path
                
                # Create parent directories
                test_file_path.parent.mkdir(parents=True, exist_ok=True)
                
                # Write extracted tests
                with open(test_file_path, 'w', encoding='utf-8') as f:
                    for test_module in test_modules:
                        f.write(test_module)
                        f.write("\n\n")
                
                self.extracted_count += 1
                self.total_tests += len(test_modules)
                print(f"Extracted {len(test_modules)} test modules from {relative_path}")
        
        except Exception as e:
            print(f"Error processing {file_path}: {e}")
    
    def find_test_modules(self, content: str) -> List[str]:
        """Find all #[cfg(test)] modules in content."""
        modules = []
        lines = content.split('\n')
        i = 0
        
        while i < len(lines):
            line = lines[i]
            
            # Look for #[cfg(test)]
            if '#[cfg(test)]' in line:
                # Extract the entire test module
                module_lines = [line]
                i += 1
                
                # Get the mod declaration
                if i < len(lines):
                    module_lines.append(lines[i])
                    i += 1
                
                # Extract until we find the closing brace
                brace_count = 0
                for j in range(len(module_lines) - 1, -1, -1):
                    brace_count += module_lines[j].count('{')
                    brace_count -= module_lines[j].count('}')
                
                # Continue until braces are balanced
                while i < len(lines) and brace_count > 0:
                    module_lines.append(lines[i])
                    brace_count += lines[i].count('{')
                    brace_count -= lines[i].count('}')
                    i += 1
                
                modules.append('\n'.join(module_lines))
            else:
                i += 1
        
        return modules

if __name__ == "__main__":
    extractor = TestExtractor("src", "tests")
    extractor.extract_all()
