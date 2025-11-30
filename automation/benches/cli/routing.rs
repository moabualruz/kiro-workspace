//! CLI command routing benchmark
//!
//! Measures the time to route commands to their handlers.
//! Tests routing for various command types and hierarchies.

use clap::Parser;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::cli::parser::CliParser;

/// Benchmark command routing
///
/// Tests the performance of parsing and routing various command types.
/// Routing is measured as part of the parsing process.
fn cli_routing_benchmark(c: &mut Criterion) {
    c.bench_function("route_project_list", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("route_project_info", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "info", "test-project"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("route_project_create", |b| {
        b.iter(|| {
            let args = vec![
                "wst",
                "project",
                "create",
                "--name",
                "new-project",
                "--architecture",
                "microservices",
                "--technology",
                "rust",
            ];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });
}

criterion_group!(benches, cli_routing_benchmark);
criterion_main!(benches);
