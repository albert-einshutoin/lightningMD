#!/bin/bash

# LightningMD Dependency Audit Script
# Comprehensive dependency vulnerability audit and monitoring
# Usage: ./scripts/audit-dependencies.sh [options]

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
AUDIT_DIR="$PROJECT_ROOT/.security/audit"
REPORT_DIR="$AUDIT_DIR/reports"
CONFIG_FILE="$AUDIT_DIR/config.toml"
BASELINE_FILE="$AUDIT_DIR/baseline.json"
LOG_FILE="$AUDIT_DIR/dependency-audit.log"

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
CHECK_OUTDATED=true
UPDATE_BASELINE=false
SEVERITY_THRESHOLD="medium"
OUTPUT_FORMAT="text"
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")
ALERT_WEBHOOK=""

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
LightningMD Dependency Audit Script

Usage: $0 [OPTIONS]

OPTIONS:
    -h, --help                  Show this help message
    -v, --verbose               Enable verbose output
    -q, --quiet                 Suppress non-error output
    -f, --fail-on-warnings      Exit with error code on warnings
    -t, --threshold LEVEL       Severity threshold (low,medium,high,critical)
    -o, --output FORMAT         Output format (text,json,sarif,csv)
    -u, --update-baseline       Update the vulnerability baseline
    -n, --no-outdated          Skip outdated dependency check
    -w, --webhook URL           Webhook URL for alerts
    -r, --report-dir DIR        Custom report directory

EXAMPLES:
    $0                          # Run full dependency audit
    $0 -t high                  # Only report high/critical vulnerabilities
    $0 -u                       # Update baseline after fixing issues
    $0 -o json -r ./reports     # Output JSON to custom directory
    $0 -w https://hooks.slack.com/... # Send alerts to webhook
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
            -t|--threshold)
                SEVERITY_THRESHOLD="$2"
                shift 2
                ;;
            -o|--output)
                OUTPUT_FORMAT="$2"
                shift 2
                ;;
            -u|--update-baseline)
                UPDATE_BASELINE=true
                shift
                ;;
            -n|--no-outdated)
                CHECK_OUTDATED=false
                shift
                ;;
            -w|--webhook)
                ALERT_WEBHOOK="$2"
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

# Initialize audit environment
init_audit_env() {
    mkdir -p "$AUDIT_DIR" "$REPORT_DIR"
    touch "$LOG_FILE"
    
    # Create default config if it doesn't exist
    if [[ ! -f "$CONFIG_FILE" ]]; then
        cat > "$CONFIG_FILE" << EOF
[audit]
# Dependency audit configuration
severity_threshold = "medium"
fail_on_new_vulnerabilities = true
ignore_dev_dependencies = false
timeout_seconds = 300

[thresholds]
# Maximum allowed vulnerabilities by severity
critical = 0
high = 2
medium = 10
low = 50
informational = 100

[ignore]
# Vulnerability IDs to ignore (use with caution)
vulnerability_ids = []

# Package/version combinations to ignore
packages = []

[notifications]
# Notification settings
webhook_url = ""
email_recipients = []
slack_channel = ""

[reporting]
# Report generation settings
formats = ["text", "json"]
retention_days = 90
include_advisories = true
include_dependency_tree = true
EOF
    fi
    
    # Create baseline if it doesn't exist
    if [[ ! -f "$BASELINE_FILE" ]]; then
        echo '{"vulnerabilities": [], "timestamp": "'$(date -u +%Y-%m-%dT%H:%M:%SZ)'"}' > "$BASELINE_FILE"
    fi
}

# Check if required tools are installed
check_dependencies() {
    local missing_tools=()
    
    if ! command -v cargo &> /dev/null; then
        missing_tools+=("cargo")
    fi
    
    if ! command -v cargo-audit &> /dev/null; then
        log_info "Installing cargo-audit..."
        if ! cargo install cargo-audit; then
            missing_tools+=("cargo-audit")
        fi
    fi
    
    # Optional tools
    if ! command -v jq &> /dev/null; then
        log_warning "jq not found - JSON processing will be limited"
    fi
    
    if ! command -v curl &> /dev/null; then
        log_warning "curl not found - webhook notifications disabled"
    fi
    
    if [[ ${#missing_tools[@]} -gt 0 ]]; then
        log_error "Missing required tools: ${missing_tools[*]}"
        exit 1
    fi
}

# Run cargo audit
run_cargo_audit() {
    log_info "Running cargo audit..."
    local audit_report="$REPORT_DIR/cargo-audit-$TIMESTAMP.json"
    local audit_text="$REPORT_DIR/cargo-audit-$TIMESTAMP.txt"
    
    # Run audit with JSON output
    if cargo audit --json > "$audit_report" 2>/dev/null; then
        # Also generate human-readable report
        cargo audit > "$audit_text" 2>/dev/null || true
        
        log_success "Cargo audit completed successfully"
        echo "$audit_report"
        return 0
    else
        # Audit found vulnerabilities or failed
        local exit_code=$?
        if [[ $exit_code -eq 1 ]]; then
            # Vulnerabilities found
            cargo audit --json > "$audit_report" 2>/dev/null || true
            cargo audit > "$audit_text" 2>/dev/null || true
            log_warning "Cargo audit found vulnerabilities"
            echo "$audit_report"
            return 1
        else
            log_error "Cargo audit failed with exit code $exit_code"
            return 2
        fi
    fi
}

# Check for outdated dependencies
check_outdated_dependencies() {
    log_info "Checking for outdated dependencies..."
    local outdated_report="$REPORT_DIR/outdated-$TIMESTAMP.json"
    
    # Install cargo-outdated if not available
    if ! command -v cargo-outdated &> /dev/null; then
        log_info "Installing cargo-outdated..."
        cargo install cargo-outdated || {
            log_warning "Failed to install cargo-outdated, skipping outdated check"
            return 0
        }
    fi
    
    # Run outdated check
    if cargo outdated --format json > "$outdated_report" 2>/dev/null; then
        local outdated_count=0
        if command -v jq &> /dev/null; then
            outdated_count=$(jq -r '.dependencies | length' "$outdated_report" 2>/dev/null || echo 0)
        else
            outdated_count=$(grep -c '"name":' "$outdated_report" 2>/dev/null || echo 0)
        fi
        
        if [[ $outdated_count -gt 0 ]]; then
            log_warning "Found $outdated_count outdated dependencies"
            return 1
        else
            log_success "All dependencies are up to date"
            return 0
        fi
    else
        log_warning "Failed to check outdated dependencies"
        return 1
    fi
}

# Analyze dependency tree for security risks
analyze_dependency_tree() {
    log_info "Analyzing dependency tree..."
    local tree_report="$REPORT_DIR/dependency-tree-$TIMESTAMP.txt"
    
    # Generate dependency tree
    cargo tree --format "{p} {l}" > "$tree_report" 2>/dev/null
    
    # Count dependencies
    local total_deps=$(cargo tree --format "{p}" | sort -u | wc -l)
    local direct_deps=$(cargo metadata --format-version 1 | jq -r '.packages[] | select(.source == null) | .dependencies | length' 2>/dev/null || echo "unknown")
    
    log_info "Total dependencies: $total_deps"
    log_info "Direct dependencies: $direct_deps"
    
    # Check for suspicious patterns
    local suspicious_patterns=(
        "eval"
        "exec"
        "system"
        "shell"
        "crypto"
        "unsafe"
    )
    
    local suspicious_count=0
    for pattern in "${suspicious_patterns[@]}"; do
        local matches=$(grep -ci "$pattern" "$tree_report" || echo 0)
        if [[ $matches -gt 0 ]]; then
            suspicious_count=$((suspicious_count + matches))
            log_info "Found $matches dependencies matching pattern: $pattern"
        fi
    done
    
    if [[ $suspicious_count -gt 0 ]]; then
        log_warning "Found $suspicious_count dependencies with potentially suspicious names"
    fi
    
    return 0
}

# Parse audit results and apply severity filtering
parse_audit_results() {
    local audit_file="$1"
    local filtered_report="$REPORT_DIR/filtered-vulnerabilities-$TIMESTAMP.json"
    
    if [[ ! -f "$audit_file" ]]; then
        log_error "Audit file not found: $audit_file"
        return 1
    fi
    
    # Convert severity threshold to numeric value for comparison
    local threshold_value
    case $SEVERITY_THRESHOLD in
        critical) threshold_value=4 ;;
        high) threshold_value=3 ;;
        medium) threshold_value=2 ;;
        low) threshold_value=1 ;;
        *) threshold_value=2 ;;
    esac
    
    if command -v jq &> /dev/null; then
        # Use jq for sophisticated filtering
        jq --arg threshold "$threshold_value" '
            .vulnerabilities.list | map(
                select(
                    (if .advisory.severity == "critical" then 4
                     elif .advisory.severity == "high" then 3
                     elif .advisory.severity == "medium" then 2
                     elif .advisory.severity == "low" then 1
                     else 0 end) >= ($threshold | tonumber)
                )
            )
        ' "$audit_file" > "$filtered_report"
        
        local vuln_count=$(jq 'length' "$filtered_report")
        echo "$vuln_count:$filtered_report"
    else
        # Fallback to simple grep-based filtering
        local vuln_count=$(grep -c '"severity": *"'$SEVERITY_THRESHOLD'"' "$audit_file" 2>/dev/null || echo 0)
        cp "$audit_file" "$filtered_report"
        echo "$vuln_count:$filtered_report"
    fi
}

# Compare with baseline to detect new vulnerabilities
compare_with_baseline() {
    local current_report="$1"
    local new_vulns_report="$REPORT_DIR/new-vulnerabilities-$TIMESTAMP.json"
    
    if [[ ! -f "$BASELINE_FILE" ]]; then
        log_warning "No baseline file found, treating all vulnerabilities as new"
        cp "$current_report" "$new_vulns_report"
        return 1
    fi
    
    if command -v jq &> /dev/null; then
        # Compare vulnerability IDs
        local baseline_ids=$(jq -r '.vulnerabilities[].id' "$BASELINE_FILE" 2>/dev/null | sort)
        local current_ids=$(jq -r '.[].advisory.id' "$current_report" 2>/dev/null | sort)
        
        # Find new vulnerability IDs
        local new_ids=$(comm -13 <(echo "$baseline_ids") <(echo "$current_ids"))
        local new_count=$(echo "$new_ids" | grep -c . || echo 0)
        
        if [[ $new_count -gt 0 ]]; then
            log_warning "Found $new_count new vulnerabilities since baseline"
            
            # Extract new vulnerabilities
            echo "$new_ids" | while read -r id; do
                jq --arg id "$id" '.[] | select(.advisory.id == $id)' "$current_report" 2>/dev/null
            done | jq -s '.' > "$new_vulns_report"
            
            return 1
        else
            log_success "No new vulnerabilities since baseline"
            echo '[]' > "$new_vulns_report"
            return 0
        fi
    else
        # Simple comparison without jq
        log_warning "jq not available, skipping baseline comparison"
        cp "$current_report" "$new_vulns_report"
        return 1
    fi
}

# Update vulnerability baseline
update_baseline() {
    local current_report="$1"
    
    if [[ -f "$current_report" ]]; then
        local timestamp=$(date -u +%Y-%m-%dT%H:%M:%SZ)
        
        if command -v jq &> /dev/null; then
            jq --arg timestamp "$timestamp" '{
                vulnerabilities: .,
                timestamp: $timestamp,
                updated_by: "dependency-audit-script"
            }' "$current_report" > "$BASELINE_FILE"
        else
            # Fallback without jq
            echo "{\"vulnerabilities\": [], \"timestamp\": \"$timestamp\"}" > "$BASELINE_FILE"
        fi
        
        log_success "Baseline updated with current vulnerabilities"
    else
        log_error "Cannot update baseline: current report not found"
        return 1
    fi
}

# Send webhook notification
send_webhook_notification() {
    local vulnerability_count="$1"
    local report_file="$2"
    
    if [[ -z "$ALERT_WEBHOOK" ]] || ! command -v curl &> /dev/null; then
        return 0
    fi
    
    local payload
    if [[ $vulnerability_count -gt 0 ]]; then
        payload=$(cat << EOF
{
    "text": "🚨 LightningMD Dependency Audit Alert",
    "attachments": [
        {
            "color": "danger",
            "title": "Vulnerabilities Detected",
            "text": "Found $vulnerability_count vulnerabilities in dependencies",
            "fields": [
                {
                    "title": "Severity Threshold",
                    "value": "$SEVERITY_THRESHOLD",
                    "short": true
                },
                {
                    "title": "Timestamp",
                    "value": "$(date)",
                    "short": true
                }
            ]
        }
    ]
}
EOF
        )
    else
        payload=$(cat << EOF
{
    "text": "✅ LightningMD Dependency Audit - No Issues",
    "attachments": [
        {
            "color": "good",
            "title": "Audit Completed Successfully",
            "text": "No vulnerabilities found in dependencies",
            "fields": [
                {
                    "title": "Timestamp",
                    "value": "$(date)",
                    "short": true
                }
            ]
        }
    ]
}
EOF
        )
    fi
    
    if curl -s -X POST -H "Content-Type: application/json" -d "$payload" "$ALERT_WEBHOOK" > /dev/null; then
        log_success "Webhook notification sent successfully"
    else
        log_warning "Failed to send webhook notification"
    fi
}

# Generate comprehensive report
generate_report() {
    local audit_report="$1"
    local outdated_report="$2"
    local vulnerability_count="$3"
    
    local final_report="$REPORT_DIR/dependency-audit-report-$TIMESTAMP.$OUTPUT_FORMAT"
    
    case $OUTPUT_FORMAT in
        json)
            generate_json_report "$final_report" "$audit_report" "$outdated_report" "$vulnerability_count"
            ;;
        sarif)
            generate_sarif_report "$final_report" "$audit_report" "$vulnerability_count"
            ;;
        csv)
            generate_csv_report "$final_report" "$audit_report" "$vulnerability_count"
            ;;
        *)
            generate_text_report "$final_report" "$audit_report" "$outdated_report" "$vulnerability_count"
            ;;
    esac
    
    log_info "Comprehensive report generated: $final_report"
    echo "$final_report"
}

generate_text_report() {
    local report_file="$1"
    local audit_report="$2"
    local outdated_report="$3"
    local vulnerability_count="$4"
    
    cat > "$report_file" << EOF
# LightningMD Dependency Audit Report
Generated: $(date)
Severity Threshold: $SEVERITY_THRESHOLD
Vulnerabilities Found: $vulnerability_count

## Executive Summary
$(if [[ $vulnerability_count -eq 0 ]]; then
    echo "✅ No vulnerabilities found at the specified severity level."
else
    echo "⚠️  Found $vulnerability_count vulnerabilities requiring attention."
fi)

## Vulnerability Details
EOF

    if [[ -f "$audit_report" ]] && command -v jq &> /dev/null; then
        jq -r '.[] | "
### \(.advisory.title)
- **ID**: \(.advisory.id)
- **Severity**: \(.advisory.severity)
- **Package**: \(.package.name) v\(.package.version)
- **Description**: \(.advisory.description)
- **Solution**: \(.advisory.solution // "Update to latest version")
- **URL**: \(.advisory.url)
"' "$audit_report" >> "$report_file" 2>/dev/null || echo "Could not parse vulnerability details" >> "$report_file"
    fi
    
    echo "" >> "$report_file"
    echo "## Outdated Dependencies" >> "$report_file"
    
    if [[ -f "$outdated_report" ]] && command -v jq &> /dev/null; then
        jq -r '.dependencies[]? | "- \(.name): \(.project) → \(.latest)"' "$outdated_report" >> "$report_file" 2>/dev/null || echo "No outdated dependencies information available" >> "$report_file"
    fi
    
    cat >> "$report_file" << EOF

## Recommendations
1. Update vulnerable dependencies to patched versions
2. Monitor security advisories for your dependencies
3. Implement regular dependency audits in CI/CD pipeline
4. Consider using dependency pinning for critical dependencies
5. Evaluate alternatives for dependencies with persistent vulnerabilities

## Next Steps
- Review each vulnerability for applicability to your use case
- Plan dependency updates with appropriate testing
- Update the vulnerability baseline after fixes: \`$0 -u\`
- Consider implementing automated dependency updates for low-risk updates
EOF
}

generate_json_report() {
    local report_file="$1"
    local audit_report="$2"
    local outdated_report="$3"
    local vulnerability_count="$4"
    
    if command -v jq &> /dev/null; then
        jq -n --arg timestamp "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
             --arg threshold "$SEVERITY_THRESHOLD" \
             --argjson vuln_count "$vulnerability_count" \
             --slurpfile vulnerabilities "$audit_report" \
             --slurpfile outdated "$outdated_report" \
             '{
                 timestamp: $timestamp,
                 severity_threshold: $threshold,
                 vulnerability_count: $vuln_count,
                 vulnerabilities: $vulnerabilities[0],
                 outdated_dependencies: $outdated[0],
                 summary: {
                     status: (if $vuln_count == 0 then "clean" else "vulnerabilities_found" end),
                     recommendation: (if $vuln_count == 0 then "Continue monitoring" else "Review and update dependencies" end)
                 }
             }' > "$report_file"
    else
        echo '{"error": "jq not available for JSON report generation"}' > "$report_file"
    fi
}

generate_sarif_report() {
    local report_file="$1"
    local audit_report="$2"
    local vulnerability_count="$3"
    
    # SARIF (Static Analysis Results Interchange Format) for integration with security tools
    if command -v jq &> /dev/null && [[ -f "$audit_report" ]]; then
        jq --arg timestamp "$(date -u +%Y-%m-%dT%H:%M:%SZ)" '{
            "$schema": "https://schemastore.azurewebsites.net/schemas/json/sarif-2.1.0.json",
            "version": "2.1.0",
            "runs": [
                {
                    "tool": {
                        "driver": {
                            "name": "LightningMD Dependency Audit",
                            "version": "1.0.0",
                            "informationUri": "https://github.com/lightning-md/lightning-md"
                        }
                    },
                    "results": [
                        .[] | {
                            "ruleId": .advisory.id,
                            "message": {
                                "text": .advisory.title
                            },
                            "level": (
                                if .advisory.severity == "critical" then "error"
                                elif .advisory.severity == "high" then "error"
                                elif .advisory.severity == "medium" then "warning"
                                else "note"
                                end
                            ),
                            "locations": [
                                {
                                    "physicalLocation": {
                                        "artifactLocation": {
                                            "uri": "Cargo.toml"
                                        }
                                    }
                                }
                            ],
                            "properties": {
                                "package": .package.name,
                                "version": .package.version,
                                "severity": .advisory.severity,
                                "url": .advisory.url
                            }
                        }
                    ]
                }
            ]
        }' "$audit_report" > "$report_file"
    else
        echo '{"error": "Cannot generate SARIF report"}' > "$report_file"
    fi
}

generate_csv_report() {
    local report_file="$1"
    local audit_report="$2"
    local vulnerability_count="$3"
    
    echo "ID,Package,Version,Severity,Title,Description,URL" > "$report_file"
    
    if command -v jq &> /dev/null && [[ -f "$audit_report" ]]; then
        jq -r '.[] | [
            .advisory.id,
            .package.name,
            .package.version,
            .advisory.severity,
            .advisory.title,
            (.advisory.description | gsub(","; ";")),
            .advisory.url
        ] | @csv' "$audit_report" >> "$report_file" 2>/dev/null
    fi
}

# Main execution function
main() {
    local exit_code=0
    local vulnerability_count=0
    local audit_report=""
    local outdated_report=""
    
    log_info "Starting LightningMD dependency audit..."
    
    # Parse arguments
    parse_args "$@"
    
    # Initialize environment
    init_audit_env
    
    # Check dependencies
    check_dependencies
    
    # Change to project directory
    cd "$PROJECT_ROOT"
    
    # Run cargo audit
    if audit_report=$(run_cargo_audit); then
        log_success "Vulnerability scan completed"
    else
        audit_exit_code=$?
        if [[ $audit_exit_code -eq 1 ]]; then
            log_warning "Vulnerabilities found"
        else
            log_error "Audit scan failed"
            exit_code=2
        fi
    fi
    
    # Parse and filter results
    if [[ -f "$audit_report" ]]; then
        local parse_result=$(parse_audit_results "$audit_report")
        vulnerability_count=$(echo "$parse_result" | cut -d: -f1)
        local filtered_report=$(echo "$parse_result" | cut -d: -f2)
        
        log_info "Found $vulnerability_count vulnerabilities at $SEVERITY_THRESHOLD+ severity"
        
        # Compare with baseline
        if ! compare_with_baseline "$filtered_report"; then
            log_warning "New vulnerabilities detected since baseline"
            exit_code=1
        fi
        
        # Update baseline if requested
        if [[ $UPDATE_BASELINE == true ]]; then
            update_baseline "$filtered_report"
        fi
        
        # Set exit code based on vulnerability count
        if [[ $vulnerability_count -gt 0 ]]; then
            exit_code=1
        fi
    fi
    
    # Check outdated dependencies
    if [[ $CHECK_OUTDATED == true ]]; then
        if ! check_outdated_dependencies; then
            log_warning "Outdated dependencies found"
            [[ $FAIL_ON_WARNINGS == true ]] && exit_code=1
        fi
        outdated_report="$REPORT_DIR/outdated-$TIMESTAMP.json"
    fi
    
    # Analyze dependency tree
    analyze_dependency_tree
    
    # Generate comprehensive report
    local final_report=$(generate_report "$audit_report" "$outdated_report" "$vulnerability_count")
    
    # Send notifications
    send_webhook_notification "$vulnerability_count" "$final_report"
    
    # Final summary
    if [[ $exit_code -eq 0 ]]; then
        log_success "Dependency audit completed successfully - no critical issues found"
    elif [[ $exit_code -eq 1 ]]; then
        log_warning "Dependency audit completed with warnings - vulnerabilities or outdated dependencies found"
    else
        log_error "Dependency audit failed"
    fi
    
    log_info "Detailed report available at: $final_report"
    
    exit $exit_code
}

# Run main function with all arguments
main "$@"