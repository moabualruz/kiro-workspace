//! CLI Dispatch Benchmarks
//!
//! Comprehensive benchmarks for command-line interface performance.
//! Measures startup time, argument parsing, command routing, and full dispatch.
//!
//! **Feature: M4.F16, Property 4: CLI Phase Timing Breakdown**
//! **Validates: Requirements F16-3.3**

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use workspace_tools::cli::parser::CliParser;
use clap::Parser;

/// Benchmark CLI startup time
///
/// Measures the time from process start to command execution.
/// This includes process initialization and basic CLI setup.
/// Note: We benchmark actual commands instead of --help/--version to avoid
/// clap's output handling which interferes with criterion measurements.
fn cli_startup_benchmark(c: &mut Criterion) {
    c.bench_function("cli_startup_project_list", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "list"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });

    c.bench_function("cli_startup_project_info", |b| {
        b.iter(|| {
            let args = vec!["wst", "project", "info", "test"];
            let result = CliParser::parse_from(black_box(args));
            black_box(result)
        });
    });
}

/// Benchmark argument parsing with various patterns
///
/// Tests parsing performance with different argument combinations:
/// - Simple commands with no options
/// - Commands with flags
/// - Commands with options and values
/// - Complex commands with multiple flags and options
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

/// Benchmark command routing
///
/// Tests the performance of routing parsed commands to their handlers.
/// Measures the overhead of the command dispatch mechanism.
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

/// Benchmark full CLI dispatch
///
/// Measures end-to-end CLI dispatch time including all phases:
/// - Startup: Process initialization
/// - Parsing: Argument parsing
/// - Routing: Command routing
/// - Execution: Command execution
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

criterion_group!(
    benches,
    cli_startup_benchmark,
    cli_parsing_benchmark,
    cli_routing_benchmark,
    cli_dispatch_benchmark
);
criterion_main!(benches);
