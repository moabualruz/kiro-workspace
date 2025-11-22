//! Performance benchmarks for snapshot testing system
//!
//! This test file contains benchmarks to measure the performance of:
//! - Snapshot capture
//! - Normalization
//! - File system snapshot capture
//! - Comparison operations
//!
//! Run with: cargo test --test snapshot_performance_benchmarks -- --nocapture

use std::fs;
use std::path::Path;
use std::time::Instant;
use tempfile::TempDir;
use workspace_tools::testing::fs_snapshot::FileSystemSnapshot;
use workspace_tools::testing::normalization::Normalizer;
use workspace_tools::testing::snapshot_cache::SnapshotCache;
use workspace_tools::testing::fs_snapshot_optimized::{
    hash_file_streaming, is_text_file_optimized, read_file_optimized,
};

/// Benchmark result containing timing information
#[derive(Debug, Clone)]
struct BenchmarkResult {
    name: String,
    iterations: usize,
    total_time_ms: f64,
    avg_time_ms: f64,
    min_time_ms: f64,
    max_time_ms: f64,
}

impl BenchmarkResult {
    fn new(name: &str, iterations: usize, times: Vec<f64>) -> Self {
        let total_time_ms: f64 = times.iter().sum();
        let avg_time_ms = total_time_ms / iterations as f64;
        let min_time_ms = times.iter().cloned().fold(f64::INFINITY, f64::min);
        let max_time_ms = times.iter().cloned().fold(0.0, f64::max);

        Self {
            name: name.to_string(),
            iterations,
            total_time_ms,
            avg_time_ms,
            min_time_ms,
            max_time_ms,
        }
    }

    fn print(&self) {
        println!(
            "{}: {} iterations, avg: {:.3}ms, min: {:.3}ms, max: {:.3}ms, total: {:.3}ms",
            self.name,
            self.iterations,
            self.avg_time_ms,
            self.min_time_ms,
            self.max_time_ms,
            self.total_time_ms
        );
    }
}

#[test]
fn bench_normalization_timestamps() {
    let normalizer = Normalizer::new();
    let input = "Created at 2024-11-18T10:30:00Z, Updated at 2024-11-18T10:35:00Z";
    let iterations = 1000;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = normalizer.normalize(input);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Normalization (timestamps)", iterations, times);
    result.print();

    // Verify normalization works
    let normalized = normalizer.normalize(input);
    assert!(normalized.contains("[timestamp]"));
    assert!(!normalized.contains("2024-11-18T10:30:00Z"));
}

#[test]
fn bench_normalization_uuids() {
    let normalizer = Normalizer::new();
    let input =
        "ID: 550e8400-e29b-41d4-a716-446655440000, Parent: 550e8400-e29b-41d4-a716-446655440001";
    let iterations = 1000;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = normalizer.normalize(input);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Normalization (UUIDs)", iterations, times);
    result.print();

    // Verify normalization works
    let normalized = normalizer.normalize(input);
    assert!(normalized.contains("[uuid]"));
}

#[test]
fn bench_normalization_paths() {
    let normalizer = Normalizer::new();
    let input = "/home/user/project/file.txt and /Users/developer/workspace/src/main.rs";
    let iterations = 1000;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = normalizer.normalize(input);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Normalization (paths)", iterations, times);
    result.print();

    // Verify normalization works
    let normalized = normalizer.normalize(input);
    assert!(normalized.contains("[home]"));
}

#[test]
fn bench_normalization_combined() {
    let normalizer = Normalizer::new();
    let input = "Created at 2024-11-18T10:30:00Z by user 550e8400-e29b-41d4-a716-446655440000 in /home/user/project";
    let iterations = 1000;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = normalizer.normalize(input);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Normalization (combined)", iterations, times);
    result.print();

    // Verify all normalizations work
    let normalized = normalizer.normalize(input);
    assert!(normalized.contains("[timestamp]"));
    assert!(normalized.contains("[uuid]"));
    assert!(normalized.contains("[home]"));
}

#[test]
fn bench_text_file_detection() {
    let test_files = vec![
        "main.rs",
        "config.json",
        "README.md",
        "image.png",
        "binary.bin",
        "script.sh",
        "data.yaml",
    ];

    let iterations = 10000;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        for file in &test_files {
            let _ = is_text_file_optimized(Path::new(file));
        }
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Text file detection", iterations * test_files.len(), times);
    result.print();
}

#[test]
fn bench_file_hashing_small() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("small_file.txt");
    fs::write(&file_path, "Small file content").expect("Failed to write file");

    let iterations = 100;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = hash_file_streaming(&file_path);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("File hashing (small file)", iterations, times);
    result.print();
}

#[test]
fn bench_file_hashing_medium() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("medium_file.txt");

    // Create a 1MB file
    let content = "x".repeat(1024 * 1024);
    fs::write(&file_path, &content).expect("Failed to write file");

    let iterations = 10;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = hash_file_streaming(&file_path);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("File hashing (1MB file)", iterations, times);
    result.print();
}

#[test]
fn bench_snapshot_cache_hit() {
    let cache = SnapshotCache::new();
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("snapshot.snap");
    fs::write(&file_path, "Snapshot content").expect("Failed to write file");

    // Warm up cache
    cache
        .get_or_load(&file_path)
        .expect("Failed to load snapshot");

    let iterations = 1000;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = cache.get_or_load(&file_path);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Snapshot cache (hit)", iterations, times);
    result.print();

    // Verify cache stats
    let (entries, hits) = cache.stats();
    println!("Cache stats: {} entries, {} total hits", entries, hits);
}

#[test]
fn bench_directory_snapshot_small() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let root = temp_dir.path();

    // Create a small directory structure
    fs::create_dir(root.join("src")).expect("Failed to create src dir");
    fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write main.rs");
    fs::write(root.join("README.md"), "# Project").expect("Failed to write README.md");
    fs::write(root.join("Cargo.toml"), "[package]\nname = \"test\"")
        .expect("Failed to write Cargo.toml");

    let iterations = 100;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = FileSystemSnapshot::capture(root);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Directory snapshot (small)", iterations, times);
    result.print();
}

#[test]
fn bench_directory_snapshot_medium() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let root = temp_dir.path();

    // Create a medium directory structure
    for i in 0..10 {
        let dir = root.join(format!("module_{}", i));
        fs::create_dir(&dir).expect("Failed to create module dir");

        for j in 0..5 {
            fs::write(
                dir.join(format!("file_{}.rs", j)),
                format!("// File {}\nfn func_{}() {{}}", j, j),
            )
            .expect("Failed to write file");
        }
    }

    let iterations = 10;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = FileSystemSnapshot::capture(root);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Directory snapshot (medium)", iterations, times);
    result.print();
}

#[test]
fn bench_snapshot_serialization() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let root = temp_dir.path();

    // Create a directory structure
    fs::create_dir(root.join("src")).expect("Failed to create src dir");
    fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write main.rs");
    fs::write(root.join("README.md"), "# Project").expect("Failed to write README.md");

    let snapshot = FileSystemSnapshot::capture(root).expect("Failed to capture snapshot");

    let iterations = 1000;
    let mut times = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _ = snapshot.to_snapshot_string();
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let result = BenchmarkResult::new("Snapshot serialization", iterations, times);
    result.print();
}

#[test]
fn print_performance_summary() {
    println!("\n=== Performance Benchmark Summary ===");
    println!("Target: < 10% overhead vs. current tests");
    println!("Performance targets:");
    println!("  - Snapshot capture: < 100ms per test");
    println!("  - Snapshot comparison: < 50ms per snapshot");
    println!("  - Normalization: < 10ms per string");
    println!("  - File system snapshot: < 200ms per directory");
    println!("  - Total overhead: < 10% vs. current tests");
    println!("\nRun individual benchmarks to measure performance.");
}
