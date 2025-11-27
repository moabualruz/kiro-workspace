//! CLI argument parsing benchmark
//!
//! Measures the time to parse command-line arguments.
//! Tests various argument patterns including flags, options, and values.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::cli::parser::CliParser;
use clap::Parser;

/// Benchmark argument parsing with various patterns
fn cli_parsing_benchmark(c: &mut Criterion) {
    c.bench_function("parse_simple_command", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("parse_command_with_flags", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list", "--detailed"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("parse_command_with_options", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list", "--filter", "test"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("parse_complex_command", |b| {
        b.iter(|| {
            let args = vec![
                "wst",
                "--verbose",
                "--format",
                "json",
                "project",
                "create",
                "--name",
                "my-project",
                "--architecture",
                "microservices",
                "--technology",
                "rust",
                "--workspace-type",
                "commercial",
            ];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });
}

criterion_group!(benches, cli_parsing_benchmark);
criterion_main!(benches);
