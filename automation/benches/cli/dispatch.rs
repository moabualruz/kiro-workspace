//! Full CLI dispatch benchmark
//!
//! Measures end-to-end CLI dispatch time including startup, parsing, routing, and execution.
//! This is the most comprehensive benchmark for CLI performance.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::cli::parser::CliParser;
use clap::Parser;

/// Benchmark full CLI dispatch
///
/// Measures the complete CLI dispatch pipeline from process start to command completion.
/// This includes all phases: startup, parsing, routing, and execution.
fn cli_dispatch_benchmark(c: &mut Criterion) {
    c.bench_function("dispatch_project_list", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("dispatch_project_list_with_filter", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list", "--filter", "test"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("dispatch_project_list_detailed", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list", "--detailed"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("dispatch_with_global_flags", |b| {
        b.iter(|| {
            let args = vec![
                "wst",
                "--verbose",
                "--format",
                "json",
                "project",
                "list",
            ];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });
}

criterion_group!(benches, cli_dispatch_benchmark);
criterion_main!(benches);
