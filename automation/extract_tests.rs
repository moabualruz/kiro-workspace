/// Test extraction utility
/// This script extracts inline tests from source files and creates standalone test files
use std::fs;
use std::path::{Path, PathBuf};
use std::io::Write;

fn main() {
    let src_dir = Path::new("src");
    let tests_dir = Path::new("tests");
    
    // Ensure tests directory exists
    fs::create_dir_all(tests_dir).expect("Failed to create tests directory");
    
    let mut total_tests = 0;
    let mut extracted_files = 0;
    
    // Walk through all source files
    for entry in walkdir::WalkDir::new(src_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        if let Ok(content) = fs::read_to_string(path) {
            if let Some((test_code, test_count)) = extract_tests(&content, path) {
                // Create target test file
                let relative_path = path.strip_prefix(src_dir).unwrap();
                let test_file_path = tests_dir.join(relative_path);
                
                // Create parent directories
                if let Some(parent) = test_file_path.parent() {
                    fs::create_dir_all(parent).expect("Failed to create test directory");
                }
                
                // Write test file
                let mut test_file = fs::File::create(&test_file_path)
                    .expect("Failed to create test file");
                test_file.write_all(test_code.as_bytes())
                    .expect("Failed to write test file");
                
                total_tests += test_count;
                extracted_files += 1;
                
                println!("Extracted {} tests from {}", test_count, path.display());
            }
        }
    }
    
    println!("\n=== Extraction Summary ===");
    println!("Total test files extracted: {}", extracted_files);
    println!("Total test modules extracted: {}", total_tests);
}

fn extract_tests(content: &str, source_path: &Path) -> Option<(String, usize)> {
    let mut test_code = String::new();
    let mut test_count = 0;
    let mut in_test_module = false;
    let mut brace_depth = 0;
    let mut lines_iter = content.lines().peekable();
    
    while let Some(line) = lines_iter.next() {
        if line.contains("#[cfg(test)]") {
            in_test_module = true;
            test_count += 1;
            
            // Add the #[cfg(test)] line
            test_code.push_str(line);
            test_code.push('\n');
            
            // Get the next line (should be mod tests or similar)
            if let Some(mod_line) = lines_iter.next() {
                test_code.push_str(mod_line);
                test_code.push('\n');
                
                // Extract the entire test module
                if mod_line.contains("mod ") && mod_line.contains("{") {
                    brace_depth = 1;
                    
                    while let Some(test_line) = lines_iter.next() {
                        test_code.push_str(test_line);
                        test_code.push('\n');
                        
                        // Count braces to find the end of the module
                        brace_depth += test_line.matches('{').count();
                        brace_depth = brace_depth.saturating_sub(test_line.matches('}').count());
                        
                        if brace_depth == 0 {
                            break;
                        }
                    }
                }
            }
            
            test_code.push('\n');
        }
    }
    
    if test_count > 0 {
        Some((test_code, test_count))
    } else {
        None
    }
}
