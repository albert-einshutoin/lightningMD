#!/bin/bash

# LightningMD Benchmark Suite Setup Script
# Installs dependencies and prepares environment for benchmarking

set -e

echo "🚀 LightningMD Benchmark Suite Setup"
echo "===================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Helper functions
log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if running in Docker
if [ -f /.dockerenv ]; then
    log_info "Running in Docker environment"
    DOCKER_ENV=true
else
    log_info "Running in host environment"
    DOCKER_ENV=false
fi

# Check operating system
case "$(uname -s)" in
    Linux*)     MACHINE=Linux;;
    Darwin*)    MACHINE=Mac;;
    CYGWIN*)    MACHINE=Cygwin;;
    MINGW*)     MACHINE=MinGw;;
    *)          MACHINE="UNKNOWN:$(uname -s)"
esac

log_info "Operating System: $MACHINE"

# Check architecture
ARCH=$(uname -m)
log_info "Architecture: $ARCH"

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check Node.js
if command_exists node; then
    NODE_VERSION=$(node --version)
    log_info "Node.js: $NODE_VERSION"
    
    # Check if version is >= 18
    NODE_MAJOR=$(echo $NODE_VERSION | cut -d'.' -f1 | sed 's/v//')
    if [ "$NODE_MAJOR" -lt 18 ]; then
        log_error "Node.js version 18 or higher is required"
        exit 1
    fi
else
    log_error "Node.js is not installed"
    log_info "Please install Node.js 18+ from https://nodejs.org/"
    exit 1
fi

# Check npm
if command_exists npm; then
    NPM_VERSION=$(npm --version)
    log_info "npm: $NPM_VERSION"
else
    log_error "npm is not installed"
    exit 1
fi

# Check Rust
if command_exists rustc; then
    RUST_VERSION=$(rustc --version)
    log_info "Rust: $RUST_VERSION"
else
    log_error "Rust is not installed"
    log_info "Please install Rust from https://rustup.rs/"
    exit 1
fi

# Check Cargo
if command_exists cargo; then
    CARGO_VERSION=$(cargo --version)
    log_info "Cargo: $CARGO_VERSION"
else
    log_error "Cargo is not installed"
    exit 1
fi

# Install Node.js dependencies
log_info "Installing Node.js dependencies..."
npm install

# Install global tools if not in Docker
if [ "$DOCKER_ENV" = false ]; then
    # Install hyperfine for benchmarking
    if ! command_exists hyperfine; then
        log_info "Installing hyperfine..."
        if [ "$MACHINE" = "Mac" ]; then
            if command_exists brew; then
                brew install hyperfine
            else
                log_warn "Homebrew not found. Please install hyperfine manually:"
                log_warn "https://github.com/sharkdp/hyperfine"
            fi
        elif [ "$MACHINE" = "Linux" ]; then
            # Try to install via package manager or cargo
            if command_exists apt-get; then
                sudo apt-get update && sudo apt-get install -y hyperfine || cargo install hyperfine
            elif command_exists yum; then
                sudo yum install -y hyperfine || cargo install hyperfine
            else
                cargo install hyperfine
            fi
        else
            cargo install hyperfine
        fi
    else
        HYPERFINE_VERSION=$(hyperfine --version)
        log_info "hyperfine: $HYPERFINE_VERSION"
    fi

    # Install competitor parsers
    log_info "Installing Rust competitor parsers..."
    
    # pulldown-cmark
    if ! command_exists pulldown-cmark; then
        log_info "Installing pulldown-cmark..."
        cargo install pulldown-cmark --features=simd
    fi
    
    # comrak
    if ! command_exists comrak; then
        log_info "Installing comrak..."
        cargo install comrak --features=simd
    fi

    # Install additional tools based on OS
    if [ "$MACHINE" = "Linux" ]; then
        # Install pandoc if not present
        if ! command_exists pandoc; then
            log_info "Installing pandoc..."
            if command_exists apt-get; then
                sudo apt-get install -y pandoc
            elif command_exists yum; then
                sudo yum install -y pandoc
            fi
        fi
        
        # Install cmark-gfm if not present
        if ! command_exists cmark-gfm; then
            log_info "Installing cmark-gfm..."
            if command_exists apt-get; then
                sudo apt-get install -y cmark-gfm || log_warn "cmark-gfm not available via package manager"
            fi
        fi
    elif [ "$MACHINE" = "Mac" ]; then
        if command_exists brew; then
            # Install pandoc
            if ! command_exists pandoc; then
                log_info "Installing pandoc..."
                brew install pandoc
            fi
            
            # Install cmark-gfm
            if ! command_exists cmark-gfm; then
                log_info "Installing cmark-gfm..."
                brew install cmark-gfm
            fi
        fi
    fi
fi

# Build LightningMD
log_info "Building LightningMD..."
cd ..
cargo build --release --features=simd
cd benchmarks

# Generate test datasets
log_info "Generating benchmark datasets..."
node datasets/generator.js

# Create results directories
log_info "Creating directories..."
mkdir -p results
mkdir -p monitoring/data
mkdir -p environments/volumes

# Set up monitoring configuration
log_info "Setting up monitoring configuration..."
cat > monitoring/config.json << EOF
{
  "schedule": "0 2 * * *",
  "thresholds": {
    "processingTime": {
      "warning": 50,
      "critical": 100
    },
    "memoryUsage": {
      "warning": 512,
      "critical": 1024
    },
    "throughput": {
      "warning": 50,
      "critical": 25
    },
    "errorRate": {
      "warning": 0.1,
      "critical": 1.0
    }
  },
  "alerts": {
    "email": {
      "enabled": false
    },
    "webhook": {
      "enabled": false
    }
  },
  "retentionDays": 90
}
EOF

# Create benchmark runner script
log_info "Creating benchmark runner script..."
cat > run_benchmarks.sh << 'EOF'
#!/bin/bash

# Quick benchmark runner script
# Usage: ./run_benchmarks.sh [options]

set -e

echo "🚀 Running LightningMD Benchmarks"
echo "================================"

# Default options
ITERATIONS=1000
OUTPUT_DIR="results/$(date +%Y%m%d_%H%M%S)"
COMPETITORS=true
REPORTS=true

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        -i|--iterations)
            ITERATIONS="$2"
            shift 2
            ;;
        -o|--output)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        --no-competitors)
            COMPETITORS=false
            shift
            ;;
        --no-reports)
            REPORTS=false
            shift
            ;;
        -h|--help)
            echo "Usage: $0 [options]"
            echo "Options:"
            echo "  -i, --iterations NUM    Number of benchmark iterations (default: 1000)"
            echo "  -o, --output DIR        Output directory (default: results/timestamp)"
            echo "  --no-competitors        Skip competitor benchmarks"
            echo "  --no-reports           Skip report generation"
            echo "  -h, --help             Show this help message"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Run benchmarks
node framework/runner.js \
    --iterations "$ITERATIONS" \
    --output "$OUTPUT_DIR" \
    --competitors "$COMPETITORS" \
    --reports "$REPORTS"

echo ""
echo "✅ Benchmarks completed!"
echo "📊 Results saved to: $OUTPUT_DIR"
EOF

chmod +x run_benchmarks.sh

# Create Docker scripts
log_info "Creating Docker helper scripts..."

# Docker build script
cat > docker_build.sh << 'EOF'
#!/bin/bash

echo "🐳 Building LightningMD Benchmark Docker Environment"
echo "=================================================="

cd environments
docker-compose build
echo "✅ Docker environment built successfully"
EOF

chmod +x docker_build.sh

# Docker run script
cat > docker_run.sh << 'EOF'
#!/bin/bash

echo "🐳 Running LightningMD Benchmarks in Docker"
echo "==========================================="

cd environments
docker-compose up benchmark
echo "✅ Docker benchmarks completed"
EOF

chmod +x docker_run.sh

# Create monitoring startup script
cat > start_monitoring.sh << 'EOF'
#!/bin/bash

echo "📊 Starting LightningMD Performance Monitoring"
echo "=============================================="

node monitoring/monitor_daemon.js &
MONITOR_PID=$!

echo "✅ Performance monitoring started (PID: $MONITOR_PID)"
echo "📝 Monitor logs: tail -f monitoring/data/monitor.log"
echo "🛑 Stop monitoring: kill $MONITOR_PID"

# Save PID for easy stopping
echo $MONITOR_PID > monitoring/data/monitor.pid
EOF

chmod +x start_monitoring.sh

# Verification tests
log_info "Running verification tests..."

# Test LightningMD binary
if [ -f "../target/release/lmd" ]; then
    log_info "✅ LightningMD binary built successfully"
    
    # Test basic functionality
    echo "# Test" | ../target/release/lmd html -i - -o - > /dev/null 2>&1
    if [ $? -eq 0 ]; then
        log_info "✅ LightningMD basic functionality verified"
    else
        log_error "❌ LightningMD basic functionality test failed"
    fi
else
    log_error "❌ LightningMD binary not found"
fi

# Test Node.js benchmark runner
if node -e "require('./framework/runner.js')" 2>/dev/null; then
    log_info "✅ Node.js benchmark runner loads successfully"
else
    log_error "❌ Node.js benchmark runner failed to load"
fi

# Test dataset generation
if [ -f "datasets/index.json" ]; then
    log_info "✅ Benchmark datasets generated successfully"
else
    log_error "❌ Benchmark datasets not found"
fi

# Summary
echo ""
echo "🎉 Setup Complete!"
echo "=================="
echo ""
echo "Available commands:"
echo "  ./run_benchmarks.sh           - Run full benchmark suite"
echo "  ./docker_build.sh             - Build Docker environment"
echo "  ./docker_run.sh               - Run benchmarks in Docker"
echo "  ./start_monitoring.sh         - Start performance monitoring"
echo ""
echo "Quick start:"
echo "  1. Run a quick benchmark: ./run_benchmarks.sh -i 100"
echo "  2. View results in: results/"
echo "  3. Start monitoring: ./start_monitoring.sh"
echo ""
echo "For more options: ./run_benchmarks.sh --help"
echo ""

# Check for any warnings
if [ "$DOCKER_ENV" = false ]; then
    if ! command_exists hyperfine; then
        log_warn "hyperfine not installed - some benchmarks may not work"
    fi
    
    if ! command_exists pandoc; then
        log_warn "pandoc not installed - pandoc comparison will be skipped"
    fi
    
    if ! command_exists cmark-gfm; then
        log_warn "cmark-gfm not installed - cmark comparison will be skipped"
    fi
fi

log_info "Setup completed successfully! 🚀"