#!/bin/bash

# LightningMD Security Scanner
# Comprehensive security scanning for the LightningMD project
# Usage: ./scripts/security-scan.sh [options]

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
SECURITY_DIR="$PROJECT_ROOT/.security"
REPORT_DIR="$SECURITY_DIR/reports"
CONFIG_FILE="$SECURITY_DIR/config.toml"
LOG_FILE="$SECURITY_DIR/security-scan.log"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Global variables
VERBOSE=false
QUIET=false
FAIL_ON_WARNINGS=false
SCAN_TYPES="all"
OUTPUT_FORMAT="text"
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")

# Helper functions
log() {
    echo "$(date '+%Y-%m-%d %H:%M:%S') - $1" | tee -a "$LOG_FILE"
}

log_error() {
    echo -e "${RED}ERROR: $1${NC}" | tee -a "$LOG_FILE"
}

log_warning() {
    echo -e "${YELLOW}WARNING: $1${NC}" | tee -a "$LOG_FILE"
}

log_info() {
    echo -e "${BLUE}INFO: $1${NC}" | tee -a "$LOG_FILE"
}

log_success() {
    echo -e "${GREEN}SUCCESS: $1${NC}" | tee -a "$LOG_FILE"
}

usage() {
    cat << EOF
LightningMD Security Scanner

Usage: $0 [OPTIONS]

OPTIONS:
    -h, --help              Show this help message
    -v, --verbose           Enable verbose output
    -q, --quiet             Suppress non-error output
    -f, --fail-on-warnings  Exit with error code on warnings
    -t, --scan-types TYPE   Comma-separated list of scan types
                           (cargo-audit,clippy,secrets,fuzzing,deps,xss,all)
    -o, --output FORMAT     Output format (text,json,html)
    -r, --report-dir DIR    Custom report directory

EXAMPLES:
    $0                      # Run all scans
    $0 -t cargo-audit,clippy # Run only cargo audit and clippy
    $0 -o json -r ./reports # Output JSON to custom directory
    $0 -f                   # Fail on any warnings
EOF
}

# Parse command line arguments
parse_args() {
    while [[ $# -gt 0 ]]; do
        case $1 in
            -h|--help)
                usage
                exit 0
                ;;
            -v|--verbose)
                VERBOSE=true
                shift
                ;;
            -q|--quiet)
                QUIET=true
                shift
                ;;
            -f|--fail-on-warnings)
                FAIL_ON_WARNINGS=true
                shift
                ;;
            -t|--scan-types)
                SCAN_TYPES="$2"
                shift 2
                ;;
            -o|--output)
                OUTPUT_FORMAT="$2"
                shift 2
                ;;
            -r|--report-dir)
                REPORT_DIR="$2"
                shift 2
                ;;
            *)
                log_error "Unknown option: $1"
                usage
                exit 1
                ;;
        esac
    done
}

# Initialize directories and files
init_security_env() {
    mkdir -p "$SECURITY_DIR" "$REPORT_DIR"
    touch "$LOG_FILE"
    
    # Create default config if it doesn't exist
    if [[ ! -f "$CONFIG_FILE" ]]; then
        cat > "$CONFIG_FILE" << EOF
[security]
# Security scanning configuration
max_file_size = "10MB"
timeout_seconds = 300
parallel_jobs = 4

[thresholds]
# Failure thresholds
critical_vulnerabilities = 0
high_vulnerabilities = 5
medium_vulnerabilities = 20
low_vulnerabilities = 50

[patterns]
# Secret patterns to detect
secret_patterns = [
    "password\\s*=\\s*['\"][^'\"]+['\"]",
    "api[_-]?key\\s*=\\s*['\"][^'\"]+['\"]",
    "secret\\s*=\\s*['\"][^'\"]+['\"]",
    "token\\s*=\\s*['\"][^'\"]+['\"]",
    "-----BEGIN\\s+(?:RSA\\s+)?PRIVATE\\s+KEY-----"
]

[urls]
# Known malicious URL patterns
malicious_patterns = [
    "javascript:",
    "vbscript:",
    "data:text/html",
    "file://"
]
EOF
    fi
}

# Check if required tools are installed
check_dependencies() {
    local missing_tools=()
    
    # Check for Rust tools
    if ! command -v cargo &> /dev/null; then
        missing_tools+=("cargo")
    fi
    
    if ! command -v cargo-audit &> /dev/null; then
        log_info "Installing cargo-audit..."
        cargo install cargo-audit || missing_tools+=("cargo-audit")
    fi
    
    if ! command -v cargo-clippy &> /dev/null; then
        missing_tools+=("cargo-clippy")
    fi
    
    # Check for security tools
    if ! command -v rg &> /dev/null && ! command -v grep &> /dev/null; then
        missing_tools+=("ripgrep or grep")
    fi
    
    if ! command -v git &> /dev/null; then
        missing_tools+=("git")
    fi
    
    if [[ ${#missing_tools[@]} -gt 0 ]]; then
        log_error "Missing required tools: ${missing_tools[*]}"
        log_error "Please install missing tools and try again"
        exit 1
    fi
}

# Cargo audit scan
run_cargo_audit() {
    log_info "Running cargo audit..."
    local audit_report="$REPORT_DIR/cargo-audit-$TIMESTAMP.json"
    
    if cargo audit --json > "$audit_report" 2>&1; then
        log_success "Cargo audit completed successfully"
        
        # Parse and count vulnerabilities
        local vuln_count=0
        if command -v jq &> /dev/null; then
            vuln_count=$(jq -r '.vulnerabilities.count // 0' "$audit_report" 2>/dev/null || echo 0)
        else
            vuln_count=$(grep -c '"kind": "Vulnerability"' "$audit_report" 2>/dev/null || echo 0)
        fi
        
        if [[ $vuln_count -gt 0 ]]; then
            log_warning "Found $vuln_count vulnerabilities in dependencies"
            return 1
        else
            log_success "No vulnerabilities found in dependencies"
            return 0
        fi
    else
        log_error "Cargo audit failed"
        return 1
    fi
}

# Clippy security analysis
run_clippy_security() {
    log_info "Running clippy security analysis..."
    local clippy_report="$REPORT_DIR/clippy-security-$TIMESTAMP.txt"
    
    # Run clippy with security-focused lints
    local clippy_args=(
        "--"
        "-D" "clippy::print_stdout"
        "-D" "clippy::print_stderr"
        "-D" "clippy::unwrap_used"
        "-D" "clippy::expect_used"
        "-D" "clippy::panic"
        "-D" "clippy::unimplemented"
        "-D" "clippy::todo"
        "-D" "clippy::unreachable"
        "-D" "clippy::integer_arithmetic"
        "-D" "clippy::float_arithmetic"
        "-W" "clippy::suspicious"
        "-W" "clippy::perf"
        "-W" "clippy::nursery"
    )
    
    if cargo clippy --message-format=json "${clippy_args[@]}" > "$clippy_report" 2>&1; then
        log_success "Clippy security analysis completed"
        
        # Count warnings and errors
        local error_count=$(grep -c '"level":"error"' "$clippy_report" 2>/dev/null || echo 0)
        local warning_count=$(grep -c '"level":"warning"' "$clippy_report" 2>/dev/null || echo 0)
        
        if [[ $error_count -gt 0 ]]; then
            log_error "Found $error_count clippy errors"
            return 1
        elif [[ $warning_count -gt 0 ]]; then
            log_warning "Found $warning_count clippy warnings"
            [[ $FAIL_ON_WARNINGS == true ]] && return 1
        fi
        
        return 0
    else
        log_error "Clippy security analysis failed"
        return 1
    fi
}

# Secret scanning
run_secret_scan() {
    log_info "Running secret scanning..."
    local secret_report="$REPORT_DIR/secrets-$TIMESTAMP.txt"
    
    # Secret patterns to search for
    local patterns=(
        "password\\s*=\\s*['\"][^'\"]{8,}['\"]"
        "api[_-]?key\\s*=\\s*['\"][^'\"]{16,}['\"]"
        "secret\\s*=\\s*['\"][^'\"]{16,}['\"]"
        "token\\s*=\\s*['\"][^'\"]{16,}['\"]"
        "-----BEGIN\\s+(?:RSA\\s+)?PRIVATE\\s+KEY-----"
        "['\"][0-9a-f]{32,}['\"]"  # Hex strings
        "['\"][A-Za-z0-9+/]{32,}={0,2}['\"]"  # Base64 strings
    )
    
    local findings=0
    
    for pattern in "${patterns[@]}"; do
        if command -v rg &> /dev/null; then
            rg -i -n --type rust --type toml --type json --type yaml \
               "$pattern" "$PROJECT_ROOT" >> "$secret_report" 2>/dev/null && findings=$((findings + 1))
        else
            grep -r -i -n --include="*.rs" --include="*.toml" --include="*.json" --include="*.yaml" \
                 -E "$pattern" "$PROJECT_ROOT" >> "$secret_report" 2>/dev/null && findings=$((findings + 1))
        fi
    done
    
    if [[ $findings -gt 0 ]]; then
        log_warning "Found $findings potential secrets (check $secret_report)"
        return 1
    else
        log_success "No secrets found"
        return 0
    fi
}

# Dependency security check
run_dependency_check() {
    log_info "Running dependency security check..."
    local deps_report="$REPORT_DIR/dependencies-$TIMESTAMP.txt"
    
    # Check for known vulnerable dependencies
    if [[ -f "$PROJECT_ROOT/Cargo.lock" ]]; then
        # Extract dependency information
        cargo tree --format "{p} {l}" > "$deps_report" 2>&1
        
        # Check for outdated dependencies
        if command -v cargo-outdated &> /dev/null; then
            cargo outdated >> "$deps_report" 2>&1
        fi
        
        log_success "Dependency check completed"
        return 0
    else
        log_error "Cargo.lock not found"
        return 1
    fi
}

# XSS vulnerability testing
run_xss_test() {
    log_info "Running XSS vulnerability testing..."
    local xss_report="$REPORT_DIR/xss-test-$TIMESTAMP.txt"
    
    # Test XSS patterns
    local xss_payloads=(
        "<script>alert('xss')</script>"
        "javascript:alert('xss')"
        "' onload='alert(1)'"
        "\" onload=\"alert(1)\""
        "<img src=x onerror=alert(1)>"
        "<svg onload=alert(1)>"
    )
    
    # Create test file
    local test_file="$SECURITY_DIR/xss_test.md"
    
    echo "# XSS Test File" > "$test_file"
    for payload in "${xss_payloads[@]}"; do
        echo "Testing payload: $payload" >> "$test_file"
        echo "[$payload]($payload)" >> "$test_file"
        echo "" >> "$test_file"
    done
    
    # Run through LightningMD if binary exists
    if [[ -f "$PROJECT_ROOT/target/release/lmd" ]]; then
        if "$PROJECT_ROOT/target/release/lmd" "$test_file" > "$xss_report" 2>&1; then
            # Check if any dangerous content made it through
            local dangerous_found=0
            for payload in "${xss_payloads[@]}"; do
                if grep -q "$payload" "$xss_report"; then
                    dangerous_found=$((dangerous_found + 1))
                fi
            done
            
            if [[ $dangerous_found -gt 0 ]]; then
                log_error "XSS vulnerabilities detected: $dangerous_found payloads not sanitized"
                return 1
            else
                log_success "XSS test passed: all payloads properly sanitized"
                return 0
            fi
        else
            log_error "Failed to run XSS test"
            return 1
        fi
    else
        log_warning "LightningMD binary not found, building first..."
        cargo build --release
        run_xss_test
    fi
}

# Fuzzing test
run_fuzzing_test() {
    log_info "Running fuzzing test..."
    local fuzz_report="$REPORT_DIR/fuzzing-$TIMESTAMP.txt"
    
    # Generate fuzzing test cases
    local fuzz_cases=(
        "$(printf "%*s" 10000 | tr ' ' 'A')"  # Very long string
        "$(printf "%100s" | tr ' ' '<')"       # Many angle brackets
        "$(printf "%100s" | tr ' ' '&')"       # Many ampersands
        $'\x00\x01\x02\x03\x04\x05\x06\x07'  # Control characters
        "$(printf "%s" {1..1000})"             # Numbers
        "unicode: 你好世界 🌍 ñáéíóú"          # Unicode characters
    )
    
    local failures=0
    
    for i in "${!fuzz_cases[@]}"; do
        local test_file="$SECURITY_DIR/fuzz_test_$i.md"
        echo "${fuzz_cases[$i]}" > "$test_file"
        
        if [[ -f "$PROJECT_ROOT/target/release/lmd" ]]; then
            if ! timeout 30s "$PROJECT_ROOT/target/release/lmd" "$test_file" > /dev/null 2>&1; then
                log_warning "Fuzzing test case $i failed or timed out"
                failures=$((failures + 1))
            fi
        fi
        
        rm -f "$test_file"
    done
    
    if [[ $failures -gt 0 ]]; then
        log_warning "Fuzzing found $failures potential issues"
        return 1
    else
        log_success "Fuzzing test completed successfully"
        return 0
    fi
}

# Generate security report
generate_report() {
    local report_file="$REPORT_DIR/security-report-$TIMESTAMP.$OUTPUT_FORMAT"
    
    case $OUTPUT_FORMAT in
        json)
            generate_json_report "$report_file"
            ;;
        html)
            generate_html_report "$report_file"
            ;;
        *)
            generate_text_report "$report_file"
            ;;
    esac
    
    log_info "Security report generated: $report_file"
}

generate_text_report() {
    local report_file="$1"
    
    cat > "$report_file" << EOF
# LightningMD Security Report
Generated: $(date)
Scan Types: $SCAN_TYPES

## Summary
- Total scans run: ${#SCAN_RESULTS[@]}
- Successful scans: $(echo "${SCAN_RESULTS[@]}" | tr ' ' '\n' | grep -c "PASS" || echo 0)
- Failed scans: $(echo "${SCAN_RESULTS[@]}" | tr ' ' '\n' | grep -c "FAIL" || echo 0)

## Detailed Results
EOF

    for result in "${SCAN_RESULTS[@]}"; do
        echo "- $result" >> "$report_file"
    done
    
    echo "" >> "$report_file"
    echo "## Recommendations" >> "$report_file"
    echo "- Regularly update dependencies" >> "$report_file"
    echo "- Monitor security advisories" >> "$report_file"
    echo "- Implement continuous security testing" >> "$report_file"
    echo "- Review and update security policies" >> "$report_file"
}

generate_json_report() {
    local report_file="$1"
    
    cat > "$report_file" << EOF
{
  "timestamp": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "scan_types": "$SCAN_TYPES",
  "results": [
EOF

    local first=true
    for result in "${SCAN_RESULTS[@]}"; do
        [[ $first == true ]] && first=false || echo "," >> "$report_file"
        echo "    \"$result\"" >> "$report_file"
    done
    
    cat >> "$report_file" << EOF
  ],
  "recommendations": [
    "Regularly update dependencies",
    "Monitor security advisories",
    "Implement continuous security testing",
    "Review and update security policies"
  ]
}
EOF
}

generate_html_report() {
    local report_file="$1"
    
    cat > "$report_file" << EOF
<!DOCTYPE html>
<html>
<head>
    <title>LightningMD Security Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .pass { color: green; }
        .fail { color: red; }
        .warning { color: orange; }
        table { border-collapse: collapse; width: 100%; }
        th, td { border: 1px solid #ddd; padding: 8px; text-align: left; }
        th { background-color: #f2f2f2; }
    </style>
</head>
<body>
    <h1>LightningMD Security Report</h1>
    <p>Generated: $(date)</p>
    <p>Scan Types: $SCAN_TYPES</p>
    
    <h2>Results</h2>
    <table>
        <tr><th>Test</th><th>Status</th></tr>
EOF

    for result in "${SCAN_RESULTS[@]}"; do
        local status_class="pass"
        if [[ $result == *"FAIL"* ]]; then
            status_class="fail"
        elif [[ $result == *"WARNING"* ]]; then
            status_class="warning"
        fi
        echo "        <tr><td>$result</td><td class=\"$status_class\">$result</td></tr>" >> "$report_file"
    done
    
    cat >> "$report_file" << EOF
    </table>
    
    <h2>Recommendations</h2>
    <ul>
        <li>Regularly update dependencies</li>
        <li>Monitor security advisories</li>
        <li>Implement continuous security testing</li>
        <li>Review and update security policies</li>
    </ul>
</body>
</html>
EOF
}

# Main execution
main() {
    local exit_code=0
    SCAN_RESULTS=()
    
    log_info "Starting LightningMD security scan..."
    
    # Parse arguments
    parse_args "$@"
    
    # Initialize environment
    init_security_env
    
    # Check dependencies
    check_dependencies
    
    # Determine which scans to run
    IFS=',' read -ra SCAN_LIST <<< "$SCAN_TYPES"
    
    for scan_type in "${SCAN_LIST[@]}"; do
        case $scan_type in
            cargo-audit|all)
                if run_cargo_audit; then
                    SCAN_RESULTS+=("Cargo Audit: PASS")
                else
                    SCAN_RESULTS+=("Cargo Audit: FAIL")
                    exit_code=1
                fi
                ;;
            clippy|all)
                if run_clippy_security; then
                    SCAN_RESULTS+=("Clippy Security: PASS")
                else
                    SCAN_RESULTS+=("Clippy Security: FAIL")
                    exit_code=1
                fi
                ;;
            secrets|all)
                if run_secret_scan; then
                    SCAN_RESULTS+=("Secret Scan: PASS")
                else
                    SCAN_RESULTS+=("Secret Scan: WARNING")
                    [[ $FAIL_ON_WARNINGS == true ]] && exit_code=1
                fi
                ;;
            deps|all)
                if run_dependency_check; then
                    SCAN_RESULTS+=("Dependency Check: PASS")
                else
                    SCAN_RESULTS+=("Dependency Check: FAIL")
                    exit_code=1
                fi
                ;;
            xss|all)
                if run_xss_test; then
                    SCAN_RESULTS+=("XSS Test: PASS")
                else
                    SCAN_RESULTS+=("XSS Test: FAIL")
                    exit_code=1
                fi
                ;;
            fuzzing|all)
                if run_fuzzing_test; then
                    SCAN_RESULTS+=("Fuzzing Test: PASS")
                else
                    SCAN_RESULTS+=("Fuzzing Test: WARNING")
                    [[ $FAIL_ON_WARNINGS == true ]] && exit_code=1
                fi
                ;;
            *)
                log_error "Unknown scan type: $scan_type"
                exit_code=1
                ;;
        esac
    done
    
    # Generate report
    generate_report
    
    # Final summary
    if [[ $exit_code -eq 0 ]]; then
        log_success "All security scans completed successfully"
    else
        log_error "Some security scans failed or found issues"
    fi
    
    exit $exit_code
}

# Run main function with all arguments
main "$@"