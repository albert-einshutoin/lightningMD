#!/bin/bash

# LightningMD Benchmark Script
# This script runs comprehensive performance tests and generates reports

set -e

echo "🚀 LightningMD Performance Benchmark Suite"
echo "==========================================="

# Check if hyperfine is installed
if ! command -v hyperfine &> /dev/null; then
    echo "❌ hyperfine is not installed. Please install it first:"
    echo "   cargo install hyperfine"
    exit 1
fi

# Build the project in release mode
echo "📦 Building project in release mode..."
cargo build --release --bin lmd

# Create benchmark results directory
mkdir -p benchmark_results
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")
RESULTS_DIR="benchmark_results/${TIMESTAMP}"
mkdir -p "$RESULTS_DIR"

echo "📁 Results will be saved to: $RESULTS_DIR"

# Test file setup
TEST_FILE="tests/fixtures/sample.md"
if [ ! -f "$TEST_FILE" ]; then
    echo "❌ Test file not found: $TEST_FILE"
    echo "Please ensure the test fixtures are available."
    exit 1
fi

# Get file size for reference
FILE_SIZE=$(wc -c < "$TEST_FILE")
echo "📄 Test file size: $FILE_SIZE bytes"

echo ""
echo "🔥 Running CLI benchmarks..."

# CLI HTML conversion benchmark
echo "⚡ Benchmarking HTML conversion..."
hyperfine \
    --warmup 5 \
    --min-runs 50 \
    --export-json "$RESULTS_DIR/html_conversion.json" \
    --export-markdown "$RESULTS_DIR/html_conversion.md" \
    "target/release/lmd html -i $TEST_FILE -o /dev/null"

# CLI JSON conversion benchmark  
echo "⚡ Benchmarking JSON conversion..."
hyperfine \
    --warmup 5 \
    --min-runs 50 \
    --export-json "$RESULTS_DIR/json_conversion.json" \
    --export-markdown "$RESULTS_DIR/json_conversion.md" \
    "target/release/lmd json -i $TEST_FILE -o /dev/null"

# Built-in benchmark command
echo "⚡ Running built-in benchmark (HTML)..."
target/release/lmd bench -i "$TEST_FILE" -n 1000 -f html > "$RESULTS_DIR/builtin_html_bench.txt"

echo "⚡ Running built-in benchmark (JSON)..."
target/release/lmd bench -i "$TEST_FILE" -n 1000 -f json > "$RESULTS_DIR/builtin_json_bench.txt"

echo ""
echo "🧪 Running Criterion benchmarks..."

# Run Criterion benchmarks
cargo bench --bench parser_bench 2>&1 | tee "$RESULTS_DIR/parser_bench.txt"
cargo bench --bench renderer_bench 2>&1 | tee "$RESULTS_DIR/renderer_bench.txt"

echo ""
echo "📊 Creating performance report..."

# Create a comprehensive report
cat > "$RESULTS_DIR/performance_report.md" << EOF
# LightningMD Performance Report

Generated on: $(date)
Test file: $TEST_FILE ($FILE_SIZE bytes)

## CLI Benchmarks

### HTML Conversion
EOF

cat "$RESULTS_DIR/html_conversion.md" >> "$RESULTS_DIR/performance_report.md"

cat >> "$RESULTS_DIR/performance_report.md" << EOF

### JSON Conversion
EOF

cat "$RESULTS_DIR/json_conversion.md" >> "$RESULTS_DIR/performance_report.md"

cat >> "$RESULTS_DIR/performance_report.md" << EOF

## Built-in Benchmark Results

### HTML Conversion (1000 iterations)
\`\`\`
EOF

cat "$RESULTS_DIR/builtin_html_bench.txt" >> "$RESULTS_DIR/performance_report.md"

cat >> "$RESULTS_DIR/performance_report.md" << EOF
\`\`\`

### JSON Conversion (1000 iterations)
\`\`\`
EOF

cat "$RESULTS_DIR/builtin_json_bench.txt" >> "$RESULTS_DIR/performance_report.md"

cat >> "$RESULTS_DIR/performance_report.md" << EOF
\`\`\`

## System Information

- **OS**: $(uname -s) $(uname -r)
- **Architecture**: $(uname -m)
- **Rust Version**: $(rustc --version)
- **Cargo Version**: $(cargo --version)
- **CPU Info**: $(grep "model name" /proc/cpuinfo | head -1 | cut -d: -f2 | xargs || echo "N/A")
- **Memory**: $(free -h | grep "Mem:" | awk '{print $2}' || echo "N/A")

## Criterion Benchmark Summary

For detailed Criterion benchmark results, see:
- parser_bench.txt
- renderer_bench.txt

Or view the HTML reports in target/criterion/
EOF

echo ""
echo "✅ Benchmark complete!"
echo "📊 Results saved to: $RESULTS_DIR"
echo "📄 Performance report: $RESULTS_DIR/performance_report.md"

# Calculate throughput for reference
echo ""
echo "📈 Quick Performance Summary:"
echo "----------------------------"

# Extract timing from hyperfine JSON (requires jq)
if command -v jq &> /dev/null; then
    HTML_TIME=$(jq -r '.results[0].mean' "$RESULTS_DIR/html_conversion.json")
    JSON_TIME=$(jq -r '.results[0].mean' "$RESULTS_DIR/json_conversion.json")
    
    # Calculate throughput in MB/s
    HTML_THROUGHPUT=$(echo "scale=2; $FILE_SIZE / $HTML_TIME / 1024 / 1024" | bc -l 2>/dev/null || echo "N/A")
    JSON_THROUGHPUT=$(echo "scale=2; $FILE_SIZE / $JSON_TIME / 1024 / 1024" | bc -l 2>/dev/null || echo "N/A")
    
    printf "HTML conversion: %.3fs (%.2f MB/s)\n" "$HTML_TIME" "$HTML_THROUGHPUT"
    printf "JSON conversion: %.3fs (%.2f MB/s)\n" "$JSON_TIME" "$JSON_THROUGHPUT"
else
    echo "Install 'jq' for detailed throughput calculations"
fi

echo ""
echo "🔗 To view Criterion HTML reports:"
echo "   Open target/criterion/index.html in your browser"
echo ""
echo "🎯 To compare with previous results:"
echo "   ls benchmark_results/"