#!/bin/bash

# LightningMD Secret Scanning Script
# Comprehensive secret detection and prevention system
# Usage: ./scripts/check-secrets.sh [options]

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
SECRETS_DIR="$PROJECT_ROOT/.security/secrets"
REPORT_DIR="$SECRETS_DIR/reports"
CONFIG_FILE="$SECRETS_DIR/config.toml"
ALLOWLIST_FILE="$SECRETS_DIR/allowlist.txt"
PATTERNS_FILE="$SECRETS_DIR/patterns.txt"
LOG_FILE="$SECRETS_DIR/secret-scan.log"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
NC='\033[0m' # No Color

# Global variables
VERBOSE=false
QUIET=false
FAIL_ON_SECRETS=true
SCAN_HISTORY=false
SCAN_STAGED=false
ENTROPY_THRESHOLD=4.5
MAX_FILE_SIZE="10MB"
OUTPUT_FORMAT="text"
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")
ALERT_WEBHOOK=""
EXCLUDE_PATTERNS=()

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

log_secret() {
    echo -e "${PURPLE}SECRET: $1${NC}" | tee -a "$LOG_FILE"
}

usage() {
    cat << EOF
LightningMD Secret Scanning Script

Usage: $0 [OPTIONS] [PATH...]

OPTIONS:
    -h, --help              Show this help message
    -v, --verbose           Enable verbose output
    -q, --quiet             Suppress non-error output
    -f, --fail-on-secrets   Exit with error code if secrets found (default)
    -n, --no-fail           Don't exit with error code on secrets
    -s, --scan-staged       Scan only staged files (git)
    -H, --scan-history      Scan git history for secrets
    -e, --entropy THRESHOLD Entropy threshold for high-entropy detection (default: 4.5)
    -m, --max-size SIZE     Maximum file size to scan (default: 10MB)
    -o, --output FORMAT     Output format (text,json,sarif,csv)
    -w, --webhook URL       Webhook URL for alerts
    -x, --exclude PATTERN   Exclude pattern (can be used multiple times)
    -c, --config FILE       Custom config file path

EXAMPLES:
    $0                      # Scan entire repository
    $0 -s                   # Scan only staged files
    $0 -H                   # Scan git history
    $0 src/                 # Scan specific directory
    $0 -x "*.test.rs" -x "test_*" # Exclude test files
    $0 -o json -w https://... # JSON output with webhook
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
            -f|--fail-on-secrets)
                FAIL_ON_SECRETS=true
                shift
                ;;
            -n|--no-fail)
                FAIL_ON_SECRETS=false
                shift
                ;;
            -s|--scan-staged)
                SCAN_STAGED=true
                shift
                ;;
            -H|--scan-history)
                SCAN_HISTORY=true
                shift
                ;;
            -e|--entropy)
                ENTROPY_THRESHOLD="$2"
                shift 2
                ;;
            -m|--max-size)
                MAX_FILE_SIZE="$2"
                shift 2
                ;;
            -o|--output)
                OUTPUT_FORMAT="$2"
                shift 2
                ;;
            -w|--webhook)
                ALERT_WEBHOOK="$2"
                shift 2
                ;;
            -x|--exclude)
                EXCLUDE_PATTERNS+=("$2")
                shift 2
                ;;
            -c|--config)
                CONFIG_FILE="$2"
                shift 2
                ;;
            --)
                shift
                break
                ;;
            -*)
                log_error "Unknown option: $1"
                usage
                exit 1
                ;;
            *)
                SCAN_PATHS+=("$1")
                shift
                ;;
        esac
    done
    
    # Add remaining arguments as paths
    SCAN_PATHS+=("$@")
}

# Initialize secrets scanning environment
init_secrets_env() {
    mkdir -p "$SECRETS_DIR" "$REPORT_DIR"
    touch "$LOG_FILE"
    
    # Create default config if it doesn't exist
    if [[ ! -f "$CONFIG_FILE" ]]; then
        cat > "$CONFIG_FILE" << EOF
[secrets]
# Secret scanning configuration
entropy_threshold = 4.5
max_file_size = "10MB"
scan_binary_files = false
timeout_seconds = 300

[detection]
# Detection settings
enable_entropy_analysis = true
enable_pattern_matching = true
enable_keyword_detection = true
enable_base64_detection = true
enable_hex_detection = true

[thresholds]
# Confidence thresholds (0.0 to 1.0)
high_confidence = 0.8
medium_confidence = 0.6
low_confidence = 0.4

[patterns]
# Custom regex patterns for secrets
# Each pattern should be a valid regex
custom_patterns = []

[keywords]
# Keywords that indicate potential secrets
secret_keywords = [
    "password", "passwd", "pwd",
    "secret", "key", "token",
    "api_key", "apikey", "api-key",
    "private_key", "private-key",
    "access_token", "auth_token",
    "session_token", "jwt_token",
    "oauth_token", "bearer_token",
    "client_secret", "client_id",
    "database_url", "db_url",
    "connection_string", "conn_str"
]

[file_types]
# File types to scan
include_extensions = [
    ".rs", ".toml", ".json", ".yaml", ".yml",
    ".env", ".config", ".ini", ".conf",
    ".sh", ".bash", ".zsh", ".fish",
    ".py", ".js", ".ts", ".go", ".java",
    ".cpp", ".c", ".h", ".hpp"
]

# File types to exclude
exclude_extensions = [
    ".lock", ".log", ".bin", ".exe",
    ".dll", ".so", ".dylib",
    ".jpg", ".jpeg", ".png", ".gif",
    ".pdf", ".doc", ".docx"
]

[git]
# Git-specific settings
scan_commit_messages = true
scan_branch_names = false
max_history_commits = 1000
EOF
    fi
    
    # Create default patterns file
    if [[ ! -f "$PATTERNS_FILE" ]]; then
        cat > "$PATTERNS_FILE" << 'EOF'
# Secret detection patterns
# Format: <pattern_name>:<regex>:<confidence>

# API Keys
aws_access_key:AKIA[0-9A-Z]{16}:0.9
aws_secret_key:(?i)['\"]?[A-Za-z0-9/+=]{40}['\"]?:0.8
github_token:gh[pousr]_[A-Za-z0-9]{36}:0.9
slack_token:xox[baprs]-[0-9a-zA-Z\-]{10,48}:0.9
stripe_key:sk_live_[0-9a-zA-Z]{24}:0.9
twilio_sid:AC[a-z0-9]{32}:0.8
jwt_token:eyJ[A-Za-z0-9_/+=]+\.eyJ[A-Za-z0-9_/+=]+\.[A-Za-z0-9_/+=]+:0.8

# Database connections
postgres_url:postgres://[^:]+:[^@]+@[^/]+/[^?\s]+:0.9
mysql_url:mysql://[^:]+:[^@]+@[^/]+/[^?\s]+:0.9
mongodb_url:mongodb://[^:]+:[^@]+@[^/]+/[^?\s]+:0.9

# Private keys
rsa_private_key:-----BEGIN RSA PRIVATE KEY-----:0.9
ed25519_private_key:-----BEGIN OPENSSH PRIVATE KEY-----:0.9
ecdsa_private_key:-----BEGIN EC PRIVATE KEY-----:0.9

# Generic patterns
generic_password:(?i)password\s*[=:]\s*['\"]?[A-Za-z0-9!@#$%^&*()_+\-=\[\]{}|;':\",./<>?`~]{8,}['\"]?:0.6
generic_secret:(?i)secret\s*[=:]\s*['\"]?[A-Za-z0-9!@#$%^&*()_+\-=\[\]{}|;':\",./<>?`~]{16,}['\"]?:0.6
generic_token:(?i)token\s*[=:]\s*['\"]?[A-Za-z0-9!@#$%^&*()_+\-=\[\]{}|;':\",./<>?`~]{16,}['\"]?:0.6
generic_key:(?i)key\s*[=:]\s*['\"]?[A-Za-z0-9!@#$%^&*()_+\-=\[\]{}|;':\",./<>?`~]{16,}['\"]?:0.6

# High entropy strings
high_entropy_hex:['\"]?[0-9a-fA-F]{32,}['\"]?:0.7
high_entropy_base64:['\"]?[A-Za-z0-9+/]{32,}={0,2}['\"]?:0.7
EOF
    fi
    
    # Create default allowlist
    if [[ ! -f "$ALLOWLIST_FILE" ]]; then
        cat > "$ALLOWLIST_FILE" << 'EOF'
# Allowlist for known false positives
# Format: <file_path>:<line_number>:<pattern> or <file_path>:<pattern> or <pattern>

# Example entries:
# tests/fixtures/test_data.rs:password = "test_password_123"
# examples/config.toml:api_key = "example-key-not-real"
# README.md:secret_key_example

# Test files and examples
test_password_123
example-key-not-real
secret_key_example
demo_token_12345
test_api_key_xyz
sample_jwt_token
dummy_secret_value
EOF
    fi
}

# Check if required tools are available
check_dependencies() {
    local missing_tools=()
    
    # Check for core tools
    if ! command -v find &> /dev/null; then
        missing_tools+=("find")
    fi
    
    # Check for git if scanning git history
    if [[ $SCAN_HISTORY == true ]] || [[ $SCAN_STAGED == true ]]; then
        if ! command -v git &> /dev/null; then
            missing_tools+=("git")
        fi
    fi
    
    # Check for optional tools
    if ! command -v rg &> /dev/null && ! command -v grep &> /dev/null; then
        missing_tools+=("ripgrep or grep")
    fi
    
    if [[ ${#missing_tools[@]} -gt 0 ]]; then
        log_error "Missing required tools: ${missing_tools[*]}"
        exit 1
    fi
}

# Load patterns from configuration
load_patterns() {
    local patterns=()
    
    # Load from patterns file
    if [[ -f "$PATTERNS_FILE" ]]; then
        while IFS= read -r line; do
            # Skip comments and empty lines
            if [[ $line =~ ^[[:space:]]*# ]] || [[ -z "${line// }" ]]; then
                continue
            fi
            patterns+=("$line")
        done < "$PATTERNS_FILE"
    fi
    
    printf '%s\n' "${patterns[@]}"
}

# Load allowlist entries
load_allowlist() {
    local allowlist=()
    
    if [[ -f "$ALLOWLIST_FILE" ]]; then
        while IFS= read -r line; do
            # Skip comments and empty lines
            if [[ $line =~ ^[[:space:]]*# ]] || [[ -z "${line// }" ]]; then
                continue
            fi
            allowlist+=("$line")
        done < "$ALLOWLIST_FILE"
    fi
    
    printf '%s\n' "${allowlist[@]}"
}

# Calculate entropy of a string
calculate_entropy() {
    local string="$1"
    local length=${#string}
    
    if [[ $length -eq 0 ]]; then
        echo "0"
        return
    fi
    
    # Count character frequencies
    declare -A freq
    for ((i=0; i<length; i++)); do
        char="${string:$i:1}"
        freq[$char]=$((${freq[$char]:-0} + 1))
    done
    
    # Calculate entropy
    local entropy=0
    for count in "${freq[@]}"; do
        if [[ $count -gt 0 ]]; then
            local prob=$(echo "scale=10; $count / $length" | bc -l 2>/dev/null || echo "0")
            if [[ $prob != "0" ]]; then
                local log_prob=$(echo "scale=10; l($prob) / l(2)" | bc -l 2>/dev/null || echo "0")
                entropy=$(echo "scale=10; $entropy - ($prob * $log_prob)" | bc -l 2>/dev/null || echo "$entropy")
            fi
        fi
    done
    
    echo "$entropy"
}

# Check if a finding is in the allowlist
is_allowlisted() {
    local file_path="$1"
    local line_number="$2"
    local content="$3"
    local allowlist
    
    allowlist=$(load_allowlist)
    
    while IFS= read -r entry; do
        if [[ -z "$entry" ]]; then
            continue
        fi
        
        # Check different allowlist formats
        if [[ "$entry" == *":"*":"* ]]; then
            # Format: file:line:pattern
            local allow_file allow_line allow_pattern
            allow_file=$(echo "$entry" | cut -d: -f1)
            allow_line=$(echo "$entry" | cut -d: -f2)
            allow_pattern=$(echo "$entry" | cut -d: -f3-)
            
            if [[ "$file_path" == *"$allow_file"* ]] && [[ "$line_number" == "$allow_line" ]] && [[ "$content" == *"$allow_pattern"* ]]; then
                return 0
            fi
        elif [[ "$entry" == *":"* ]]; then
            # Format: file:pattern
            local allow_file allow_pattern
            allow_file=$(echo "$entry" | cut -d: -f1)
            allow_pattern=$(echo "$entry" | cut -d: -f2-)
            
            if [[ "$file_path" == *"$allow_file"* ]] && [[ "$content" == *"$allow_pattern"* ]]; then
                return 0
            fi
        else
            # Format: pattern only
            if [[ "$content" == *"$entry"* ]]; then
                return 0
            fi
        fi
    done <<< "$allowlist"
    
    return 1
}

# Scan file for secrets using pattern matching
scan_file_patterns() {
    local file_path="$1"
    local findings=()
    local patterns
    
    patterns=$(load_patterns)
    
    while IFS= read -r pattern_line; do
        if [[ -z "$pattern_line" ]]; then
            continue
        fi
        
        local pattern_name pattern_regex pattern_confidence
        IFS=':' read -r pattern_name pattern_regex pattern_confidence <<< "$pattern_line"
        
        if [[ -z "$pattern_regex" ]]; then
            continue
        fi
        
        # Use ripgrep if available, otherwise fall back to grep
        local matches
        if command -v rg &> /dev/null; then
            matches=$(rg -n -o "$pattern_regex" "$file_path" 2>/dev/null || true)
        else
            matches=$(grep -n -o -E "$pattern_regex" "$file_path" 2>/dev/null || true)
        fi
        
        while IFS= read -r match; do
            if [[ -z "$match" ]]; then
                continue
            fi
            
            local line_number content
            line_number=$(echo "$match" | cut -d: -f1)
            content=$(echo "$match" | cut -d: -f2-)
            
            # Check if this finding is allowlisted
            if is_allowlisted "$file_path" "$line_number" "$content"; then
                continue
            fi
            
            findings+=("$file_path:$line_number:$pattern_name:$pattern_confidence:$content")
        done <<< "$matches"
        
    done <<< "$patterns"
    
    printf '%s\n' "${findings[@]}"
}

# Scan file for high entropy strings
scan_file_entropy() {
    local file_path="$1"
    local findings=()
    
    # Read file line by line
    local line_number=0
    while IFS= read -r line; do
        line_number=$((line_number + 1))
        
        # Extract potential secrets (quoted strings, assignment values, etc.)
        local candidates=()
        
        # Find quoted strings
        while IFS= read -r candidate; do
            if [[ -n "$candidate" ]]; then
                candidates+=("$candidate")
            fi
        done <<< "$(echo "$line" | grep -o -E '['\''\""][^'\''\"]{16,}['\''\""]' | sed 's/^['\''\""]//;s/['\''\""]$//' || true)"
        
        # Find assignment values
        while IFS= read -r candidate; do
            if [[ -n "$candidate" ]]; then
                candidates+=("$candidate")
            fi
        done <<< "$(echo "$line" | grep -o -E '[a-zA-Z_][a-zA-Z0-9_]*\s*[=:]\s*['\''\""]?([A-Za-z0-9+/=]{16,})['\''\""]?' | sed 's/.*[=:]\s*['\''\""]?//;s/['\''\""]$//' || true)"
        
        # Check entropy of candidates
        for candidate in "${candidates[@]}"; do
            # Skip if too short
            if [[ ${#candidate} -lt 16 ]]; then
                continue
            fi
            
            # Calculate entropy
            local entropy
            entropy=$(calculate_entropy "$candidate")
            
            # Check if entropy is above threshold
            if command -v bc &> /dev/null; then
                if (( $(echo "$entropy > $ENTROPY_THRESHOLD" | bc -l) )); then
                    # Check if this finding is allowlisted
                    if is_allowlisted "$file_path" "$line_number" "$candidate"; then
                        continue
                    fi
                    
                    local confidence=$(echo "scale=2; $entropy / 8.0" | bc -l)
                    if (( $(echo "$confidence > 1.0" | bc -l) )); then
                        confidence="1.0"
                    fi
                    
                    findings+=("$file_path:$line_number:high_entropy:$confidence:$candidate")
                fi
            fi
        done
        
    done < "$file_path"
    
    printf '%s\n' "${findings[@]}"
}

# Scan a single file
scan_file() {
    local file_path="$1"
    local findings=()
    
    # Check file size
    if command -v stat &> /dev/null; then
        local file_size
        file_size=$(stat -c%s "$file_path" 2>/dev/null || stat -f%z "$file_path" 2>/dev/null || echo 0)
        local max_bytes
        max_bytes=$(echo "$MAX_FILE_SIZE" | sed 's/MB$/000000/;s/KB$/000/;s/GB$/000000000/')
        
        if [[ $file_size -gt $max_bytes ]]; then
            log_warning "Skipping $file_path (too large: $file_size bytes)"
            return 0
        fi
    fi
    
    # Check if file is binary
    if file "$file_path" | grep -q "binary"; then
        log_info "Skipping binary file: $file_path"
        return 0
    fi
    
    # Pattern-based scanning
    while IFS= read -r finding; do
        if [[ -n "$finding" ]]; then
            findings+=("$finding")
        fi
    done <<< "$(scan_file_patterns "$file_path")"
    
    # Entropy-based scanning
    while IFS= read -r finding; do
        if [[ -n "$finding" ]]; then
            findings+=("$finding")
        fi
    done <<< "$(scan_file_entropy "$file_path")"
    
    printf '%s\n' "${findings[@]}"
}

# Get list of files to scan
get_scan_files() {
    local scan_paths=("${SCAN_PATHS[@]:-$PROJECT_ROOT}")
    local files=()
    
    if [[ $SCAN_STAGED == true ]]; then
        # Scan only staged files
        while IFS= read -r file; do
            if [[ -f "$file" ]]; then
                files+=("$file")
            fi
        done <<< "$(git diff --cached --name-only --diff-filter=ACM)"
    else
        # Scan specified paths or entire repository
        for path in "${scan_paths[@]}"; do
            if [[ -f "$path" ]]; then
                files+=("$path")
            elif [[ -d "$path" ]]; then
                # Find files with specific extensions
                local find_args=()
                
                # Add include patterns
                local include_extensions=(.rs .toml .json .yaml .yml .env .config .ini .conf .sh .bash .zsh .fish .py .js .ts .go .java .cpp .c .h .hpp)
                for ext in "${include_extensions[@]}"; do
                    find_args+=("-name" "*$ext" "-o")
                done
                
                # Remove the last -o
                if [[ ${#find_args[@]} -gt 0 ]]; then
                    unset 'find_args[-1]'
                fi
                
                # Add exclude patterns
                local exclude_args=()
                local exclude_extensions=(.lock .log .bin .exe .dll .so .dylib .jpg .jpeg .png .gif .pdf .doc .docx)
                for ext in "${exclude_extensions[@]}"; do
                    exclude_args+=("!" "-name" "*$ext")
                done
                
                # Add custom exclude patterns
                for pattern in "${EXCLUDE_PATTERNS[@]}"; do
                    exclude_args+=("!" "-name" "$pattern")
                done
                
                # Find files
                while IFS= read -r file; do
                    if [[ -f "$file" ]]; then
                        files+=("$file")
                    fi
                done <<< "$(find "$path" -type f \( "${find_args[@]}" \) "${exclude_args[@]}" 2>/dev/null)"
            fi
        done
    fi
    
    printf '%s\n' "${files[@]}"
}

# Scan git history for secrets
scan_git_history() {
    log_info "Scanning git history for secrets..."
    local findings=()
    local temp_file=$(mktemp)
    
    # Get list of commits to scan
    local commits
    commits=$(git log --oneline -n 1000 --pretty=format:"%H" 2>/dev/null || echo "")
    
    if [[ -z "$commits" ]]; then
        log_warning "No git history found or not in a git repository"
        return 0
    fi
    
    # Scan each commit
    while IFS= read -r commit; do
        if [[ -z "$commit" ]]; then
            continue
        fi
        
        # Get commit diff
        git show "$commit" --format="" > "$temp_file" 2>/dev/null || continue
        
        # Scan the diff
        while IFS= read -r finding; do
            if [[ -n "$finding" ]]; then
                # Prepend commit hash to finding
                findings+=("$commit:$finding")
            fi
        done <<< "$(scan_file "$temp_file")"
        
    done <<< "$commits"
    
    rm -f "$temp_file"
    printf '%s\n' "${findings[@]}"
}

# Send webhook notification
send_webhook_notification() {
    local secret_count="$1"
    local report_file="$2"
    
    if [[ -z "$ALERT_WEBHOOK" ]] || ! command -v curl &> /dev/null; then
        return 0
    fi
    
    local payload
    if [[ $secret_count -gt 0 ]]; then
        payload=$(cat << EOF
{
    "text": "🔒 LightningMD Secret Scan Alert",
    "attachments": [
        {
            "color": "danger",
            "title": "Secrets Detected",
            "text": "Found $secret_count potential secrets in the codebase",
            "fields": [
                {
                    "title": "Scan Type",
                    "value": "$(if [[ $SCAN_STAGED == true ]]; then echo "Staged Files"; elif [[ $SCAN_HISTORY == true ]]; then echo "Git History"; else echo "Full Repository"; fi)",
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
    "text": "✅ LightningMD Secret Scan - No Secrets Found",
    "attachments": [
        {
            "color": "good",
            "title": "Scan Completed Successfully",
            "text": "No secrets detected in the codebase",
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
    local findings=("$@")
    local findings_count=${#findings[@]}
    local report_file="$REPORT_DIR/secret-scan-$TIMESTAMP.$OUTPUT_FORMAT"
    
    case $OUTPUT_FORMAT in
        json)
            generate_json_report "$report_file" "${findings[@]}"
            ;;
        sarif)
            generate_sarif_report "$report_file" "${findings[@]}"
            ;;
        csv)
            generate_csv_report "$report_file" "${findings[@]}"
            ;;
        *)
            generate_text_report "$report_file" "${findings[@]}"
            ;;
    esac
    
    log_info "Secret scan report generated: $report_file"
    echo "$report_file"
}

generate_text_report() {
    local report_file="$1"
    shift
    local findings=("$@")
    
    cat > "$report_file" << EOF
# LightningMD Secret Scan Report
Generated: $(date)
Scan Type: $(if [[ $SCAN_STAGED == true ]]; then echo "Staged Files"; elif [[ $SCAN_HISTORY == true ]]; then echo "Git History"; else echo "Full Repository"; fi)
Entropy Threshold: $ENTROPY_THRESHOLD
Secrets Found: ${#findings[@]}

## Executive Summary
$(if [[ ${#findings[@]} -eq 0 ]]; then
    echo "✅ No secrets found in the scanned files."
else
    echo "⚠️  Found ${#findings[@]} potential secrets that require review."
fi)

## Secret Findings
EOF

    if [[ ${#findings[@]} -gt 0 ]]; then
        local finding_num=1
        for finding in "${findings[@]}"; do
            local file_path line_number pattern_name confidence content
            IFS=':' read -r file_path line_number pattern_name confidence content <<< "$finding"
            
            cat >> "$report_file" << EOF

### Finding #$finding_num
- **File**: $file_path
- **Line**: $line_number
- **Pattern**: $pattern_name
- **Confidence**: $confidence
- **Content**: \`$content\`

EOF
            finding_num=$((finding_num + 1))
        done
    else
        echo "No secrets detected." >> "$report_file"
    fi
    
    cat >> "$report_file" << EOF

## Recommendations
1. Review each finding to confirm if it's a real secret
2. Remove or replace any confirmed secrets
3. Add false positives to the allowlist: $ALLOWLIST_FILE
4. Implement pre-commit hooks to prevent future secret leaks
5. Consider using environment variables or secret management systems
6. Rotate any exposed secrets immediately

## Next Steps
- For real secrets: Remove from code and rotate the secret
- For false positives: Add to allowlist to prevent future alerts
- Update patterns file to improve detection accuracy
- Consider implementing automated secret rotation
EOF
}

generate_json_report() {
    local report_file="$1"
    shift
    local findings=("$@")
    
    cat > "$report_file" << EOF
{
    "timestamp": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
    "scan_type": "$(if [[ $SCAN_STAGED == true ]]; then echo "staged"; elif [[ $SCAN_HISTORY == true ]]; then echo "history"; else echo "full"; fi)",
    "entropy_threshold": $ENTROPY_THRESHOLD,
    "findings_count": ${#findings[@]},
    "findings": [
EOF

    local first=true
    for finding in "${findings[@]}"; do
        local file_path line_number pattern_name confidence content
        IFS=':' read -r file_path line_number pattern_name confidence content <<< "$finding"
        
        [[ $first == true ]] && first=false || echo "," >> "$report_file"
        
        cat >> "$report_file" << EOF
        {
            "file": "$file_path",
            "line": $line_number,
            "pattern": "$pattern_name",
            "confidence": $confidence,
            "content": "$content"
        }
EOF
    done
    
    cat >> "$report_file" << EOF
    ],
    "summary": {
        "status": "$(if [[ ${#findings[@]} -eq 0 ]]; then echo "clean"; else echo "secrets_found"; fi)",
        "recommendation": "$(if [[ ${#findings[@]} -eq 0 ]]; then echo "Continue monitoring"; else echo "Review and remediate findings"; fi)"
    }
}
EOF
}

generate_sarif_report() {
    local report_file="$1"
    shift
    local findings=("$@")
    
    cat > "$report_file" << EOF
{
    "\$schema": "https://schemastore.azurewebsites.net/schemas/json/sarif-2.1.0.json",
    "version": "2.1.0",
    "runs": [
        {
            "tool": {
                "driver": {
                    "name": "LightningMD Secret Scanner",
                    "version": "1.0.0",
                    "informationUri": "https://github.com/lightning-md/lightning-md"
                }
            },
            "results": [
EOF

    local first=true
    for finding in "${findings[@]}"; do
        local file_path line_number pattern_name confidence content
        IFS=':' read -r file_path line_number pattern_name confidence content <<< "$finding"
        
        [[ $first == true ]] && first=false || echo "," >> "$report_file"
        
        local level="warning"
        if (( $(echo "$confidence > 0.8" | bc -l 2>/dev/null || echo 0) )); then
            level="error"
        elif (( $(echo "$confidence < 0.5" | bc -l 2>/dev/null || echo 0) )); then
            level="note"
        fi
        
        cat >> "$report_file" << EOF
                {
                    "ruleId": "$pattern_name",
                    "message": {
                        "text": "Potential secret detected: $pattern_name"
                    },
                    "level": "$level",
                    "locations": [
                        {
                            "physicalLocation": {
                                "artifactLocation": {
                                    "uri": "$file_path"
                                },
                                "region": {
                                    "startLine": $line_number
                                }
                            }
                        }
                    ],
                    "properties": {
                        "confidence": $confidence,
                        "content": "$content"
                    }
                }
EOF
    done
    
    cat >> "$report_file" << EOF
            ]
        }
    ]
}
EOF
}

generate_csv_report() {
    local report_file="$1"
    shift
    local findings=("$@")
    
    echo "File,Line,Pattern,Confidence,Content" > "$report_file"
    
    for finding in "${findings[@]}"; do
        local file_path line_number pattern_name confidence content
        IFS=':' read -r file_path line_number pattern_name confidence content <<< "$finding"
        
        # Escape content for CSV
        content=$(echo "$content" | sed 's/,/;/g' | sed 's/"/\\""/g')
        
        echo "\"$file_path\",$line_number,\"$pattern_name\",$confidence,\"$content\"" >> "$report_file"
    done
}

# Main execution function
main() {
    local exit_code=0
    local all_findings=()
    
    log_info "Starting LightningMD secret scan..."
    
    # Initialize default scan paths
    SCAN_PATHS=()
    
    # Parse arguments
    parse_args "$@"
    
    # Initialize environment
    init_secrets_env
    
    # Check dependencies
    check_dependencies
    
    # Change to project directory
    cd "$PROJECT_ROOT"
    
    # Scan files
    if [[ $SCAN_HISTORY == true ]]; then
        log_info "Scanning git history..."
        while IFS= read -r finding; do
            if [[ -n "$finding" ]]; then
                all_findings+=("$finding")
            fi
        done <<< "$(scan_git_history)"
    else
        log_info "Scanning files..."
        local files
        files=$(get_scan_files)
        local file_count=$(echo "$files" | wc -l)
        
        log_info "Scanning $file_count files..."
        
        local current_file=0
        while IFS= read -r file; do
            if [[ -z "$file" ]]; then
                continue
            fi
            
            current_file=$((current_file + 1))
            
            if [[ $VERBOSE == true ]]; then
                log_info "Scanning file $current_file/$file_count: $file"
            fi
            
            while IFS= read -r finding; do
                if [[ -n "$finding" ]]; then
                    all_findings+=("$finding")
                    log_secret "Found potential secret in $finding"
                fi
            done <<< "$(scan_file "$file")"
        done <<< "$files"
    fi
    
    # Generate report
    local report_file
    report_file=$(generate_report "${all_findings[@]}")
    
    # Send notifications
    send_webhook_notification "${#all_findings[@]}" "$report_file"
    
    # Final summary
    if [[ ${#all_findings[@]} -eq 0 ]]; then
        log_success "Secret scan completed successfully - no secrets found"
    else
        log_warning "Secret scan found ${#all_findings[@]} potential secrets"
        if [[ $FAIL_ON_SECRETS == true ]]; then
            exit_code=1
        fi
    fi
    
    log_info "Detailed report available at: $report_file"
    
    exit $exit_code
}

# Run main function with all arguments
main "$@"