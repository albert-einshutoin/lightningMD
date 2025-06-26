# Sandbox Class

**Secure sandboxed rendering environment for maximum content security**

```rust
pub struct Sandbox {
    config: SandboxConfig,
    violations: Vec<SecurityViolation>,
    resource_limits: ResourceLimits,
}
```

The `Sandbox` struct provides an isolated environment for processing untrusted Markdown content with comprehensive security controls, resource limits, and detailed violation tracking. It acts as an additional security layer on top of standard sanitization, offering fine-grained control over content processing.

---

## 🏗️ Constructors

### `new(config: SandboxConfig) -> Self`

Creates a new sandbox with the specified configuration.

```rust
use lightning_md::security::{Sandbox, SandboxConfig};

// Create with strict configuration
let config = SandboxConfig::strict();
let sandbox = Sandbox::new(config);

// Create with custom configuration
let mut config = SandboxConfig::safe();
config.allowed_domains.insert("trusted.com".to_string());
let sandbox = Sandbox::new(config);
```

### `with_resource_limits(self, limits: ResourceLimits) -> Self`

Configures resource limits for the sandbox environment.

```rust
use lightning_md::security::{Sandbox, SandboxConfig, ResourceLimits};

let limits = ResourceLimits {
    max_processing_time_ms: 3000,  // 3 seconds
    max_memory_mb: 50,             // 50MB
    max_ast_nodes: 10000,          // 10k nodes
};

let sandbox = Sandbox::new(SandboxConfig::strict())
    .with_resource_limits(limits);
```

---

## 📝 Core Security Methods

### `process_ast(&mut self, ast: &mut AstNode, depth: usize) -> LMDResult<()>`

Validates and sanitizes an AST within the sandbox environment.

```rust
use lightning_md::{Parser, security::{Sandbox, SandboxConfig}};

let parser = Parser::new();
let mut ast = parser.parse(untrusted_content)?;

let mut sandbox = Sandbox::new(SandboxConfig::strict());

// Process the AST with security checks
match sandbox.process_ast(&mut ast, 0) {
    Ok(()) => {
        println!("Content passed security checks");
    }
    Err(e) => {
        println!("Security violation: {}", e);
        // AST may be partially sanitized
    }
}

// Check violations even if processing succeeded
if sandbox.has_violations() {
    for violation in sandbox.get_violations() {
        println!("Warning: {:?}", violation);
    }
}
```

**Security Checks Performed:**
- ✅ Nesting depth validation
- ✅ URL protocol and domain filtering
- ✅ HTML content validation
- ✅ Pattern blocking (regex-based)
- ✅ Resource limit enforcement
- ✅ Image URL validation
- ✅ Code block size limits

### `get_violations(&self) -> &[SecurityViolation]`

Returns all security violations detected during processing.

```rust
let violations = sandbox.get_violations();

for violation in violations {
    match violation.violation_type {
        ViolationType::BlockedUrl => {
            println!("Blocked URL: {}", violation.message);
        }
        ViolationType::BlockedPattern => {
            println!("Dangerous pattern detected: {}", violation.message);
        }
        ViolationType::NestingDepthExceeded => {
            println!("Document too deeply nested");
        }
        _ => {
            println!("Security issue: {:?}", violation);
        }
    }
}
```

### `has_violations(&self) -> bool`

Quick check if any security violations occurred.

```rust
if sandbox.has_violations() {
    // Decide whether to reject content or just warn
    let severity = calculate_severity(sandbox.get_violations());
    
    if severity > REJECT_THRESHOLD {
        return Err("Content rejected due to security violations");
    } else {
        log::warn!("Content has minor security issues");
    }
}
```

### `create_report(&self) -> SecurityReport`

Generates a comprehensive security analysis report.

```rust
let report = sandbox.create_report();

println!("Security Report:");
println!("  Total violations: {}", report.total_violations);
println!("  Violations by type:");
for (vtype, count) in &report.violations_by_type {
    println!("    {}: {}", vtype, count);
}

println!("  Blocked URLs:");
for url in &report.blocked_urls {
    println!("    - {}", url);
}

println!("  Recommendations:");
for rec in &report.recommendations {
    println!("    - {}", rec);
}
```

---

## ⚙️ Configuration

### SandboxConfig Structure

```rust
pub struct SandboxConfig {
    /// Allowed URL protocols (e.g., "https", "http")
    pub allowed_protocols: HashSet<String>,
    
    /// Allowed domains for external resources
    pub allowed_domains: HashSet<String>,
    
    /// Maximum nesting depth for nested structures
    pub max_nesting_depth: usize,
    
    /// Maximum output size in bytes
    pub max_output_size: usize,
    
    /// Patterns to block in content (regex)
    pub blocked_patterns: Vec<String>,
    
    /// Allow inline styles
    pub allow_inline_styles: bool,
    
    /// Allow data URLs for images
    pub allow_data_urls: bool,
    
    /// Strip all HTML
    pub strip_html: bool,
    
    /// Maximum number of links
    pub max_links: Option<usize>,
    
    /// Maximum number of images
    pub max_images: Option<usize>,
}
```

### Predefined Configurations

#### `SandboxConfig::strict()`

Maximum security for untrusted content.

```rust
let config = SandboxConfig::strict();
// Equivalent to:
SandboxConfig {
    allowed_protocols: ["https"].into(),
    allowed_domains: HashSet::new(),  // No external domains
    max_nesting_depth: 5,
    max_output_size: 512 * 1024,      // 512KB
    blocked_patterns: vec![
        r"<script".to_string(),
        r"javascript:".to_string(),
        r"data:(?!image/)".to_string(),
        r"vbscript:".to_string(),
        r"onclick\s*=".to_string(),
        r"onerror\s*=".to_string(),
        r"onload\s*=".to_string(),
    ],
    allow_inline_styles: false,
    allow_data_urls: false,
    strip_html: true,
    max_links: Some(100),
    max_images: Some(50),
}
```

#### `SandboxConfig::safe()`

Balanced security for typical use cases.

```rust
let config = SandboxConfig::safe();
// More permissive than strict:
// - Allows http and mailto protocols
// - Higher limits (1MB output, 500 links)
// - Allows inline styles and data URLs
// - HTML not stripped by default
```

#### `SandboxConfig::trusted()`

Minimal restrictions for trusted content.

```rust
let config = SandboxConfig::trusted();
// Most permissive:
// - Allows file:// URLs
// - 10MB output size
// - No link/image limits
// - Only blocks inline <script> tags
```

### ResourceLimits Structure

```rust
pub struct ResourceLimits {
    /// Maximum processing time in milliseconds
    pub max_processing_time_ms: u64,
    
    /// Maximum memory usage in megabytes
    pub max_memory_mb: usize,
    
    /// Maximum number of AST nodes
    pub max_ast_nodes: usize,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_processing_time_ms: 5000,  // 5 seconds
            max_memory_mb: 100,            // 100MB
            max_ast_nodes: 50000,          // 50k nodes
        }
    }
}
```

---

## 🛡️ Violation Reporting

### SecurityViolation Structure

```rust
pub struct SecurityViolation {
    pub violation_type: ViolationType,
    pub message: String,
    pub location: Option<String>,
    pub blocked_content: Option<String>,
}

pub enum ViolationType {
    BlockedUrl,
    BlockedDomain,
    BlockedPattern,
    NestingDepthExceeded,
    OutputSizeExceeded,
    ResourceLimitExceeded,
    MalformedHtml,
    DangerousContent,
}
```

### SecurityReport Structure

```rust
pub struct SecurityReport {
    pub total_violations: usize,
    pub violations_by_type: HashMap<String, usize>,
    pub blocked_urls: Vec<String>,
    pub blocked_patterns: Vec<String>,
    pub recommendations: Vec<String>,
}
```

---

## ⚡ Performance Characteristics

### Resource Monitoring

The sandbox monitors resource usage during processing:

```rust
use std::time::Instant;

let start = Instant::now();
let initial_memory = get_current_memory();

let mut sandbox = Sandbox::new(config);
match sandbox.process_ast(&mut ast, 0) {
    Ok(()) => {
        let duration = start.elapsed();
        let memory_used = get_current_memory() - initial_memory;
        
        println!("Processing time: {:?}", duration);
        println!("Memory used: {} MB", memory_used / 1024 / 1024);
    }
    Err(LMDError::SecurityViolation(msg)) => {
        if msg.contains("Resource limit exceeded") {
            println!("Content too complex for sandbox limits");
        }
    }
    Err(e) => {
        println!("Other error: {}", e);
    }
}
```

### Performance Impact

```
Operation               | Overhead vs. No Sandbox | Notes
------------------------|-------------------------|---------------------------
Simple paragraph (1KB)  | +50%                    | ~5μs additional
Complex document (10KB) | +40%                    | ~40μs additional
URL validation          | +60%                    | Domain checking overhead
Pattern matching        | +O(n*p)                 | n=content size, p=patterns
Nesting validation      | +O(d)                   | d=depth
Resource tracking       | +5-10%                  | Continuous monitoring
```

### Optimization Strategies

1. **Batch Similar Content**
   ```rust
   // Process similar content with same sandbox instance
   let mut sandbox = Sandbox::new(config);
   
   for content in similar_contents {
       let mut ast = parser.parse(content)?;
       sandbox.process_ast(&mut ast, 0)?;
       
       // Clear violations between documents
       sandbox.clear_violations();
   }
   ```

2. **Precompile Patterns**
   ```rust
   use regex::RegexSet;
   
   // Precompile regex patterns for better performance
   let patterns = RegexSet::new(&config.blocked_patterns)?;
   
   // Custom pattern checking (example)
   if patterns.is_match(&content) {
       // Fast path: reject without detailed checking
       return Err("Blocked pattern detected");
   }
   ```

3. **Progressive Security Levels**
   ```rust
   // Start with lightweight checks
   if quick_security_check(&content) {
       // Only use sandbox for suspicious content
       let mut sandbox = Sandbox::new(SandboxConfig::strict());
       sandbox.process_ast(&mut ast, 0)?;
   }
   ```

---

## 🧪 Usage Examples

### Basic Sandbox Usage

```rust
use lightning_md::{Parser, security::{Sandbox, SandboxConfig}};

fn process_user_content(markdown: &str) -> Result<String, Box<dyn Error>> {
    // Parse markdown
    let parser = Parser::new();
    let mut ast = parser.parse(markdown)?;
    
    // Apply sandbox security
    let mut sandbox = Sandbox::new(SandboxConfig::strict());
    sandbox.process_ast(&mut ast, 0)?;
    
    // Check for violations
    if sandbox.has_violations() {
        let report = sandbox.create_report();
        log::warn!("Security violations detected: {:?}", report);
        
        // Optionally reject content
        if report.total_violations > 5 {
            return Err("Too many security violations".into());
        }
    }
    
    // Render sanitized content
    let renderer = HtmlRenderer::new();
    Ok(renderer.render(&ast)?)
}
```

### Custom Domain Allowlist

```rust
use std::collections::HashSet;

fn create_corporate_sandbox() -> Sandbox {
    let mut config = SandboxConfig::safe();
    
    // Only allow company domains
    config.allowed_domains = [
        "company.com",
        "cdn.company.com",
        "docs.company.com",
        "github.com",  // For code examples
    ].iter().map(|s| s.to_string()).collect();
    
    // Block competitor domains
    config.blocked_patterns.push(r"competitor\.com".to_string());
    
    Sandbox::new(config)
}
```

### Content Analysis Pipeline

```rust
#[derive(Debug)]
struct ContentAnalysis {
    security_score: f32,
    violations: Vec<SecurityViolation>,
    recommendations: Vec<String>,
    requires_moderation: bool,
}

fn analyze_content(markdown: &str) -> ContentAnalysis {
    let parser = Parser::new();
    let mut ast = parser.parse(markdown).unwrap();
    
    let mut sandbox = Sandbox::new(SandboxConfig::safe());
    let _ = sandbox.process_ast(&mut ast, 0);
    
    let report = sandbox.create_report();
    
    // Calculate security score (0-100, higher is safer)
    let security_score = calculate_security_score(&report);
    
    ContentAnalysis {
        security_score,
        violations: sandbox.get_violations().to_vec(),
        recommendations: report.recommendations,
        requires_moderation: security_score < 70.0,
    }
}

fn calculate_security_score(report: &SecurityReport) -> f32 {
    let base_score = 100.0;
    let penalty_per_violation = 5.0;
    
    let score = base_score - (report.total_violations as f32 * penalty_per_violation);
    score.max(0.0)
}
```

### Multi-Stage Security Pipeline

```rust
use lightning_md::security::*;

enum SecurityLevel {
    Public,
    Authenticated,
    Trusted,
    Admin,
}

fn get_sandbox_for_level(level: SecurityLevel) -> Sandbox {
    match level {
        SecurityLevel::Public => {
            let mut config = SandboxConfig::strict();
            config.max_output_size = 100 * 1024; // 100KB
            config.max_links = Some(10);
            config.max_images = Some(5);
            Sandbox::new(config)
        }
        SecurityLevel::Authenticated => {
            let mut config = SandboxConfig::safe();
            config.max_output_size = 500 * 1024; // 500KB
            Sandbox::new(config)
        }
        SecurityLevel::Trusted => {
            Sandbox::new(SandboxConfig::trusted())
        }
        SecurityLevel::Admin => {
            // Even admins get some protection
            let mut config = SandboxConfig::trusted();
            config.blocked_patterns = vec![
                r"<script[^>]*>.*?</script>".to_string()
            ];
            Sandbox::new(config)
        }
    }
}
```

### Violation Monitoring & Metrics

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct SecurityMetrics {
    total_processed: AtomicUsize,
    total_violations: AtomicUsize,
    blocked_urls: AtomicUsize,
    blocked_patterns: AtomicUsize,
}

impl SecurityMetrics {
    fn record_violations(&self, violations: &[SecurityViolation]) {
        self.total_violations.fetch_add(violations.len(), Ordering::Relaxed);
        
        for violation in violations {
            match violation.violation_type {
                ViolationType::BlockedUrl | ViolationType::BlockedDomain => {
                    self.blocked_urls.fetch_add(1, Ordering::Relaxed);
                }
                ViolationType::BlockedPattern => {
                    self.blocked_patterns.fetch_add(1, Ordering::Relaxed);
                }
                _ => {}
            }
        }
    }
    
    fn report(&self) {
        println!("Security Metrics:");
        println!("  Total processed: {}", self.total_processed.load(Ordering::Relaxed));
        println!("  Total violations: {}", self.total_violations.load(Ordering::Relaxed));
        println!("  Blocked URLs: {}", self.blocked_urls.load(Ordering::Relaxed));
        println!("  Blocked patterns: {}", self.blocked_patterns.load(Ordering::Relaxed));
    }
}

// Usage
let metrics = Arc::new(SecurityMetrics::default());

// In processing loop
let m = metrics.clone();
let mut sandbox = Sandbox::new(config);
sandbox.process_ast(&mut ast, 0)?;
m.record_violations(sandbox.get_violations());
m.total_processed.fetch_add(1, Ordering::Relaxed);
```

---

## 🔐 Security Policy Templates

### Social Media Platform

```rust
impl SandboxConfig {
    pub fn social_media() -> Self {
        let mut config = Self::safe();
        
        // Prevent spam and phishing
        config.blocked_patterns.extend(vec![
            r"bit\.ly/\w+".to_string(),           // URL shorteners
            r"tinyurl\.com/\w+".to_string(),
            r"(viagra|cialis|pharmacy)".to_string(), // Spam keywords
            r"\b\d{3}-\d{3}-\d{4}\b".to_string(),   // Phone numbers
            r"\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b".to_string(), // Emails
        ]);
        
        // Limit external content
        config.max_links = Some(5);
        config.max_images = Some(3);
        config.allow_data_urls = false;
        
        // Only allow known image hosts
        config.allowed_domains = [
            "imgur.com",
            "i.imgur.com",
            "gfycat.com",
            "giphy.com",
        ].iter().map(|s| s.to_string()).collect();
        
        config
    }
}
```

### Educational Platform

```rust
impl SandboxConfig {
    pub fn educational() -> Self {
        let mut config = Self::safe();
        
        // Allow educational resources
        config.allowed_domains = [
            "wikipedia.org",
            "*.wikipedia.org",
            "khanacademy.org",
            "*.edu",
            "arxiv.org",
            "scholar.google.com",
        ].iter().map(|s| s.to_string()).collect();
        
        // Allow math and diagrams
        config.allow_inline_styles = true;
        config.max_output_size = 5 * 1024 * 1024; // 5MB for detailed content
        
        // Block distractions
        config.blocked_patterns.extend(vec![
            r"(game|gaming|casino)".to_string(),
            r"(dating|adult)".to_string(),
        ]);
        
        config
    }
}
```

---

## ⚠️ Error Handling

### Security Violation Errors

```rust
use lightning_md::error::{LMDError, LMDResult};

match sandbox.process_ast(&mut ast, 0) {
    Ok(()) => {
        // Processing succeeded, but check for warnings
        if sandbox.has_violations() {
            log::warn!("Content processed with warnings");
        }
    }
    Err(LMDError::SecurityViolation(msg)) => {
        // Critical security violation
        match msg.as_str() {
            m if m.contains("Nesting depth exceeded") => {
                return Err("Document structure too complex");
            }
            m if m.contains("Output size exceeded") => {
                return Err("Document too large");
            }
            m if m.contains("Resource limit exceeded") => {
                return Err("Processing timeout or memory limit reached");
            }
            _ => {
                return Err("Security policy violation");
            }
        }
    }
    Err(e) => {
        // Other errors
        return Err(format!("Processing error: {}", e));
    }
}
```

### Recovery Strategies

```rust
fn process_with_fallback(content: &str) -> Result<String, String> {
    // Try strict sandbox first
    let mut strict_sandbox = Sandbox::new(SandboxConfig::strict());
    let mut ast = parser.parse(content).map_err(|e| e.to_string())?;
    
    match strict_sandbox.process_ast(&mut ast, 0) {
        Ok(()) if !strict_sandbox.has_violations() => {
            // Perfect! Use as-is
            return Ok(render_ast(&ast));
        }
        _ => {
            // Try with safe mode
            let mut safe_sandbox = Sandbox::new(SandboxConfig::safe());
            let mut ast = parser.parse(content).map_err(|e| e.to_string())?;
            
            match safe_sandbox.process_ast(&mut ast, 0) {
                Ok(()) => {
                    // Render with warning
                    let html = render_ast(&ast);
                    let warning = "<p class='security-warning'>Content has been sanitized</p>";
                    Ok(format!("{}{}", warning, html))
                }
                Err(_) => {
                    // Too dangerous, return placeholder
                    Err("Content rejected by security policy".to_string())
                }
            }
        }
    }
}
```

---

## 🔗 Related Documentation

- [SandboxConfig](./SandboxConfig.md) - Configuration options
- [SecurityConfig](./SecurityConfig.md) - Security configuration
- [SecurityViolation](./SecurityViolation.md) - Violation types
- [Security Features](../../features/security.md) - Security overview
- [Performance Guide](../../guides/performance.md#sandbox) - Sandbox optimization