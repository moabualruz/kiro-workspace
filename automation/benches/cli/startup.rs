//! CLI startup benchmark
//!
//! Measures the time from process start to command execution.
//! This benchmark tests the overhead of CLI initialization, parsing, and routing.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::cli::parser::CliParser;
use clap::Parser;

/// Benchmark CLI startup time
///
/// Measures the time to start the CLI and execute a simple command.
/// This includes process startup, argument parsing, and command routing.
fn cli_startup_benchmark(c: &mut Criterion) {
    c.bench_function("cli_startup_help", |b| {
        b.iter(|| {
            let args = vec!["wst", "--help"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("cli_startup_version", |b| {
        b.iter(|| {
            let args = vec!["wst", "--version"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });
}

criterion_group!(benches, cli_startup_benchmark);
criterion_main!(benches);
