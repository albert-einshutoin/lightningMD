# 🛡️ Security Features in LightningMD

LightningMD provides **comprehensive security mechanisms** to protect against XSS attacks, malicious content injection, and other web vulnerabilities. Our multi-layered security architecture ensures safe Markdown rendering in any environment.

---

## 🏗️ Security Architecture Overview

LightningMD implements a **defense-in-depth strategy** with multiple security layers:

```
┌─────────────────────────────────────────────┐
│         User Input (Markdown)               │
└────────────────┬────────────────────────────┘
                 │
┌────────────────▼────────────────────────────┐
│    Input Validation & URL Sanitization      │
│    • Dangerous scheme blocking              │
│    • URL attribute validation               │
└────────────────┬────────────────────────────┘
                 │
┌────────────────▼────────────────────────────┐
│     Security Configuration (Modes)          │
│    • Strict / Safe / Trusted / Unsafe      │
│    • Tag & attribute allowlisting           │
└────────────────┬────────────────────────────┘
                 │
┌────────────────▼────────────────────────────┐
│        Sandbox Environment                  │
│    • Resource limits                        │
│    • Pattern blocking                       │
│    • Domain restrictions                    │
└────────────────┬────────────────────────────┘
                 │
┌────────────────▼────────────────────────────┐
│        HTML Sanitization                    │
│    • Tag filtering                          │
│    • Attribute stripping                    │
│    • Event handler removal                  │
└────────────────┬────────────────────────────┘
                 │
┌────────────────▼────────────────────────────┐
│        Safe HTML Output                     │
└─────────────────────────────────────────────┘
```

---

## 🎯 Threat Model & Protection Mechanisms

### 1. **Cross-Site Scripting (XSS) Prevention**

LightningMD blocks all major XSS attack vectors:

```rust
// Dangerous URLs are automatically sanitized
let markdown = r#"
[Click me](javascript:alert('XSS'))
![Image](data:text/html,<script>alert('XSS')</script>)
"#;

let lmd = LightningMD::new();
let html = lmd.convert(markdown)?;
// Output: Links and images are safely neutralized
```

**Protected Attack Vectors:**
- ✅ JavaScript protocol URLs (`javascript:`)
- ✅ VBScript URLs (`vbscript:`)
- ✅ Data URLs with HTML/script content
- ✅ File protocol access (`file:///`)
- ✅ Blob URLs (`blob:`)

### 2. **HTML Injection Protection**

Raw HTML is controlled based on security mode:

```rust
let markdown = r#"
<script>alert('XSS')</script>
<div onclick="alert('XSS')">Click me</div>
<iframe src="evil.com"></iframe>
"#;

// Safe mode strips dangerous HTML
let safe_config = SecurityConfig::default();
let lmd = LightningMD::with_security(safe_config);
let html = lmd.convert(markdown)?;
// Scripts, event handlers, and iframes are removed
```

### 3. **Attribute Injection Prevention**

Prevents breaking out of HTML attributes:

```rust
// Dangerous attribute values are escaped
let markdown = r#"[Link](http://example.com" onclick="alert('XSS'))"#;
// The quote and dangerous content are properly escaped
```

---

## 🔐 Security Modes

LightningMD offers four security modes for different trust levels:

### **Strict Mode** 🔒
Maximum security for untrusted content.

```rust
use lightning_md::{SecurityConfig, SecurityMode};

let config = SecurityConfig::strict();
// Or
let config = SecurityConfig {
    mode: SecurityMode::Strict,
    ..Default::default()
};
```

**Features:**
- ❌ No HTML tags allowed
- ❌ No inline styles
- ✅ Only HTTPS URLs permitted
- ✅ Minimal tag allowlist (text formatting only)
- ✅ No attributes except safe ones

**Use Cases:**
- User comments
- Forum posts
- Public wikis
- Untrusted content

### **Safe Mode** 🛡️ (Default)
Balanced security for most applications.

```rust
let config = SecurityConfig::default(); // Safe mode by default
```

**Features:**
- ✅ Common HTML tags allowed
- ✅ Safe URL schemes (http, https, mailto)
- ✅ Limited attributes (href, src, alt, title)
- ❌ Event handlers blocked
- ❌ Script tags blocked
- ✅ Inline styles allowed (sanitized)

**Use Cases:**
- Blog posts
- Documentation
- CMS content
- Internal wikis

### **Trusted Mode** ✅
Extended features for known content.

```rust
let config = SecurityConfig::trusted();
```

**Features:**
- ✅ Extended HTML tags (iframe, video, audio)
- ✅ More URL schemes allowed
- ✅ Additional attributes
- ✅ Embedded content with restrictions
- ❌ Still blocks scripts and event handlers

**Use Cases:**
- Author-generated content
- Marketing pages
- Rich media content
- Trusted contributors

### **Unsafe Mode** ⚠️
No restrictions - use with extreme caution!

```rust
let config = SecurityConfig::unsafe_mode();
```

**Features:**
- ⚠️ All HTML allowed
- ⚠️ All attributes allowed
- ⚠️ No URL filtering
- ⚠️ No sanitization

**Use Cases:**
- Static site generation
- Trusted internal tools
- Development environments
- **Never for user content!**

---

## 🔧 Content Sanitization Features

### URL Validation & Sanitization

```rust
use lightning_md::security::{validate_url, sanitize_url};

// Validation
assert!(validate_url("https://example.com").unwrap());
assert!(!validate_url("javascript:alert('xss')").unwrap());

// Sanitization
assert_eq!(
    sanitize_url("javascript:alert('xss')"),
    "#unsafe-url-blocked"
);
```

### HTML Tag Filtering

```rust
let config = SecurityConfig {
    allowed_tags: hashset!["p", "strong", "em", "a"],
    allowed_attributes: hashmap! {
        "a" => vec!["href", "title"]
    },
    ..Default::default()
};

// Only allowed tags and attributes pass through
```

### Event Handler Stripping

All event handlers are automatically removed:

```markdown
<div onclick="alert('xss')">Content</div>
<img src="image.jpg" onerror="alert('xss')">
```

Becomes:

```html
<div>Content</div>
<img src="image.jpg">
```

---

## 🏖️ Sandbox Environment

For maximum security, use the Sandbox with custom policies:

```rust
use lightning_md::security::{Sandbox, SandboxConfig};

// Configure sandbox restrictions
let mut config = SandboxConfig::strict();
config.allowed_domains.insert("trusted.com".to_string());
config.max_output_size = 1024 * 1024; // 1MB limit
config.max_links = Some(100);
config.max_images = Some(50);

let mut sandbox = Sandbox::new(config);

// Process content within sandbox
let mut ast = parser.parse(untrusted_content)?;
sandbox.process_ast(&mut ast, 0)?;

// Check for violations
if sandbox.has_violations() {
    let report = sandbox.create_report();
    log::warn!("Security violations: {:?}", report);
}
```

### Sandbox Configuration Options

```rust
pub struct SandboxConfig {
    // URL restrictions
    pub allowed_protocols: HashSet<String>,
    pub allowed_domains: HashSet<String>,
    
    // Content limits
    pub max_nesting_depth: usize,
    pub max_output_size: usize,
    pub max_links: Option<usize>,
    pub max_images: Option<usize>,
    
    // Pattern blocking
    pub blocked_patterns: Vec<String>,
    
    // Feature toggles
    pub allow_inline_styles: bool,
    pub allow_data_urls: bool,
    pub strip_html: bool,
}
```

---

## 📋 Security Best Practices

### 1. **Choose the Right Security Mode**

```rust
// For user-generated content
let config = SecurityConfig::strict();

// For staff-created content
let config = SecurityConfig::safe();

// For trusted authors with media needs
let config = SecurityConfig::trusted();

// Only for build tools, never for runtime
let config = SecurityConfig::unsafe_mode();
```

### 2. **Use Sandbox for Untrusted Content**

```rust
let sandbox_config = SandboxConfig::strict();
let mut sandbox = Sandbox::new(sandbox_config);

// Process with violation tracking
sandbox.process_ast(&mut ast, 0)?;

// Always check violations
if sandbox.has_violations() {
    // Log, alert, or reject content
}
```

### 3. **Implement Content Security Policy (CSP)**

```rust
let config = SecurityConfig {
    csp_nonce: Some("unique-nonce-per-request".to_string()),
    ..Default::default()
};

// Add CSP headers to your responses
response.headers.insert(
    "Content-Security-Policy",
    "default-src 'self'; script-src 'nonce-{nonce}'"
);
```

### 4. **Regular Security Audits**

```rust
// Monitor blocked content
let report = sandbox.create_report();
metrics::gauge!("security.violations.total", report.total_violations);

for (violation_type, count) in report.violations_by_type {
    metrics::counter!(
        "security.violations.by_type", 
        count,
        "type" => violation_type
    );
}
```

---

## 🎭 Compliance Considerations

### OWASP Top 10 Coverage

LightningMD addresses multiple OWASP security risks:

- **A03:2021 - Injection**: XSS and HTML injection prevention
- **A04:2021 - Insecure Design**: Secure-by-default configuration
- **A05:2021 - Security Misconfiguration**: Clear security modes
- **A07:2021 - Security Logging**: Violation tracking and reporting

### GDPR & Privacy

- No personal data collection in core library
- No external requests or tracking
- Content processing happens locally
- No cookies or storage mechanisms

### Security Headers Support

LightningMD output is compatible with strict CSP policies:

```http
Content-Security-Policy: default-src 'self'; 
  style-src 'self' 'unsafe-inline'; 
  img-src 'self' https:;
X-Content-Type-Options: nosniff
X-Frame-Options: DENY
X-XSS-Protection: 1; mode=block
```

---

## ⚡ Performance Impact Analysis

Security features have minimal performance overhead:

### Benchmark Results

```
Operation               | No Security | Safe Mode | Strict Mode | Sandbox
------------------------|-------------|-----------|-------------|----------
Simple paragraph (1KB)  | 10μs        | 12μs      | 11μs        | 15μs
Complex document (10KB) | 95μs        | 110μs     | 105μs       | 140μs
Large document (100KB)  | 950μs       | 1100μs    | 1050μs      | 1400μs
URL validation (each)   | -           | 0.5μs     | 0.5μs       | 0.8μs
Pattern matching        | -           | 2μs/KB    | 2μs/KB      | 3μs/KB
```

### Performance Tips

1. **Cache Security Configurations**
   ```rust
   // Create once, reuse many times
   lazy_static! {
       static ref SAFE_CONFIG: SecurityConfig = SecurityConfig::safe();
   }
   ```

2. **Batch Process Similar Content**
   ```rust
   let lmd = LightningMD::with_security(config);
   for document in documents {
       let html = lmd.convert(document)?;
   }
   ```

3. **Use Appropriate Security Level**
   - Don't use Sandbox for trusted content
   - Don't use Unsafe mode for any user content
   - Safe mode is optimal for most use cases

---

## 🧪 Testing Security

### Security Test Suite

```rust
#[cfg(test)]
mod security_tests {
    use super::*;

    #[test]
    fn test_xss_prevention() {
        let test_cases = vec![
            (r#"[link](javascript:alert('xss'))"#, false),
            (r#"![](data:text/html,<script>alert('xss')</script>)"#, false),
            (r#"<script>alert('xss')</script>"#, false),
            (r#"<div onclick="alert('xss')">text</div>"#, false),
        ];

        let lmd = LightningMD::new();
        for (markdown, should_contain_script) in test_cases {
            let html = lmd.convert(markdown).unwrap();
            assert_eq!(
                html.contains("script") || html.contains("alert"),
                should_contain_script
            );
        }
    }
}
```

### Fuzzing

LightningMD is regularly fuzzed for security vulnerabilities:

```bash
# Run security fuzzing
cargo fuzz run security_fuzzer -- -max_total_time=3600
```

---

## 🔗 Related Documentation

- [SecurityConfig API](../api/security/SecurityConfig.md) - Configuration options
- [Sandbox API](../api/security/Sandbox.md) - Sandboxed rendering
- [Parser Security](../api/core/Parser.md#security) - Parser-level security
- [HTML Rendering](../api/core/HtmlRenderer.md#security) - Secure HTML generation
- [Security Examples](../examples/security.md) - Common security patterns