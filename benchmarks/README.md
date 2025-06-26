# LightningMD Comprehensive Benchmarking System

This directory contains a comprehensive benchmarking framework for comparing LightningMD against major Markdown parsers across multiple dimensions.

## Structure

- `competitors/` - Implementations and wrappers for competitor parsers
- `datasets/` - Real-world benchmark datasets organized by type and size
- `framework/` - Core benchmarking framework and utilities
- `environments/` - Docker and environment configurations
- `results/` - Benchmark results and historical data
- `reports/` - Generated performance reports and analysis
- `monitoring/` - Continuous performance monitoring tools

## Quick Start

```bash
# Install dependencies
./setup.sh

# Run full benchmark suite
./run_benchmarks.sh

# Run specific competitor comparison
./run_competitor_benchmark.sh marked

# Generate performance report
./generate_report.sh latest
```

## Supported Competitors

- **JavaScript**: marked, markdown-it, remark, micromark
- **Rust**: pulldown-cmark, comrak
- **C**: cmark-gfm, CommonMark reference
- **Haskell**: pandoc
- **Go**: goldmark
- **Python**: python-markdown

## Benchmark Categories

1. **Document Size Scaling** - Small (1KB) to Huge (100MB+)
2. **Feature Complexity** - Tables, math, code blocks, extensions
3. **Memory Usage** - Peak memory and allocation patterns
4. **Throughput** - Documents per second
5. **Latency** - Single document processing time
6. **Parallel Processing** - Multi-threaded performance
7. **Real-World Content** - GitHub READMEs, blogs, documentation

## Performance Metrics

- **Speed**: Processing time and throughput
- **Memory**: Peak usage, allocation patterns, GC pressure
- **Accuracy**: CommonMark compliance and correctness
- **Scalability**: Performance across document sizes
- **Stability**: Memory leaks and resource cleanup