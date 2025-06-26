# SecurityConfig Class

**Comprehensive security configuration for HTML sanitization and content filtering**

```rust
pub struct SecurityConfig {
    pub mode: SecurityMode,
    pub allowed_tags: HashSet<String>,
    pub allowed_attributes: HashMap<String, Vec<String>>,
    pub allowed_url_schemes: Vec<String>,
    pub csp_nonce: Option<String>,
}
```

The `SecurityConfig` struct provides fine-grained control over security policies for Markdown rendering. It supports multiple security modes, customizable tag/attribute allowlists, URL scheme filtering, and CSP nonce integration for maximum flexibility in different security contexts.

---

## 🏗️ Constructors

### `default() -> Self`

Creates a security configuration with safe defaults suitable for most applications.

```rust
use lightning_md::SecurityConfig;

let config = SecurityConfig::default();
// Equivalent to SecurityConfig::safe()
```

**Default Configuration:**
- **Mode:** `SecurityMode::Safe`
- **Allowed Tags:** Common formatting and structure tags
- **Allowed Attributes:** Safe attributes for links and images
- **URL Schemes:** `http`, `https`, `mailto`, `ftp`
- **CSP Nonce:** None

### `strict() -> Self`

Creates the most restrictive security configuration for untrusted content.

```rust
use lightning_md::SecurityConfig;

let config = SecurityConfig::strict();

// Use for untrusted user input
let lmd = LightningMD::with_security(config);
```

**Strict Configuration:**
- **Mode:** `SecurityMode::Strict`
- **Allowed Tags:** Text formatting only (`p`, `br`, `strong`, `em`, etc.)
- **Allowed Attributes:** None
- **URL Schemes:** `https` only
- **HTML:** Completely blocked

### `safe() -> Self`

Creates a balanced security configuration (same as default).

```rust
let config = SecurityConfig::safe();

// Allows common HTML but blocks dangerous content
```

**Safe Configuration:**
- **Allowed Tags:** 
  ```rust
  ["p", "br", "strong", "em", "code", "pre", 
   "h1", "h2", "h3", "h4", "h5", "h6",
   "ul", "ol", "li", "blockquote", 
   "a", "img", "table", "thead", "tbody", "tr", "td", "th"]
  ```
- **Allowed Attributes:**
  ```rust
  {
      "a": ["href", "title"],
      "img": ["src", "alt", "title"],
      "code": ["class"],
      "pre": ["class"]
  }
  ```

### `trusted() -> Self`

Creates a permissive configuration for trusted content with extended features.

```rust
let config = SecurityConfig::trusted();

// Allows embedded content from trusted authors
```

**Trusted Configuration:**
- **Mode:** `SecurityMode::Trusted`
- **Additional Tags:** `iframe`, `video`, `audio`, `source`, `div`, `span`, `section`, `article`
- **Extended Attributes:**
  ```rust
  {
      "iframe": ["src", "width", "height", "frameborder"],
      "video": ["src", "controls", "width", "height"],
      // ... plus all safe mode attributes
  }
  ```

### `unsafe_mode() -> Self`

Creates a configuration with no restrictions - use with extreme caution!

```rust
let config = SecurityConfig::unsafe_mode();

// WARNING: Only use for static site generation
// NEVER use with user-provided content!
```

**Unsafe Configuration:**
- **Mode:** `SecurityMode::Unsafe`
- **All tags allowed**
- **All attributes allowed**
- **No URL filtering**
- **No content sanitization**

---

## 📝 Core Security Methods

### `is_allowed_tag(&self, tag: &str) -> bool`

Checks if a specific HTML tag is allowed by the current configuration.

```rust
let config = SecurityConfig::safe();

assert!(config.is_allowed_tag("p"));
assert!(config.is_allowed_tag("strong"));
assert!(!config.is_allowed_tag("script"));
assert!(!config.is_allowed_tag("iframe"));

// Unsafe mode allows everything
let unsafe_config = SecurityConfig::unsafe_mode();
assert!(unsafe_config.is_allowed_tag("script")); // Dangerous!
```

### `is_allowed_attribute(&self, tag: &str, attr: &str) -> bool`

Checks if a specific attribute is allowed for a given tag.

```rust
let config = SecurityConfig::safe();

// Check link attributes
assert!(config.is_allowed_attribute("a", "href"));
assert!(config.is_allowed_attribute("a", "title"));
assert!(!config.is_allowed_attribute("a", "onclick"));

// Check image attributes  
assert!(config.is_allowed_attribute("img", "src"));
assert!(config.is_allowed_attribute("img", "alt"));
assert!(!config.is_allowed_attribute("img", "onload"));

// Check code attributes
assert!(config.is_allowed_attribute("code", "class"));
assert!(!config.is_allowed_attribute("code", "onclick"));
```

### `is_safe_url(&self, url: &str) -> bool`

Validates if a URL is safe according to the configured security policy.

```rust
let config = SecurityConfig::safe();

// Safe URLs
assert!(config.is_safe_url("https://example.com"));
assert!(config.is_safe_url("http://example.com"));
assert!(config.is_safe_url("mailto:user@example.com"));
assert!(config.is_safe_url("/relative/path"));
assert!(config.is_safe_url("#anchor"));

// Dangerous URLs
assert!(!config.is_safe_url("javascript:alert('xss')"));
assert!(!config.is_safe_url("data:text/html,<script>alert('xss')</script>"));
assert!(!config.is_safe_url("vbscript:msgbox('xss')"));

// Strict mode only allows HTTPS
let strict = SecurityConfig::strict();
assert!(strict.is_safe_url("https://example.com"));
assert!(!strict.is_safe_url("http://example.com"));
```

---

## ⚙️ Configuration Options

### Security Modes

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityMode {
    /// Complete HTML prohibition, strict link validation
    Strict,
    /// Default: sanitized HTML allowed, safe URLs only
    Safe,
    /// Trusted HTML allowed with extended tag support
    Trusted,
    /// Raw HTML pass-through (developer responsibility)
    Unsafe,
}
```

### Customizing Allowed Tags

```rust
use std::collections::HashSet;

let mut config = SecurityConfig::safe();

// Add custom tags
config.allowed_tags.insert("mark".to_string());
config.allowed_tags.insert("kbd".to_string());

// Remove tags
config.allowed_tags.remove("iframe");

// Clear all tags (blocks everything)
config.allowed_tags.clear();
```

### Customizing Allowed Attributes

```rust
use std::collections::HashMap;

let mut config = SecurityConfig::safe();

// Add attributes for a tag
config.allowed_attributes
    .entry("a".to_string())
    .or_insert_with(Vec::new)
    .push("target".to_string());

// Add a new tag with attributes
config.allowed_attributes.insert(
    "button".to_string(),
    vec!["type".to_string(), "class".to_string()]
);

// Remove all attributes for a tag
config.allowed_attributes.remove("img");
```

### Customizing URL Schemes

```rust
let mut config = SecurityConfig::safe();

// Add additional schemes
config.allowed_url_schemes.push("tel".to_string());
config.allowed_url_schemes.push("sms".to_string());

// Remove a scheme
config.allowed_url_schemes.retain(|s| s != "ftp");

// Only allow HTTPS
config.allowed_url_schemes = vec!["https".to_string()];
```

### Content Security Policy (CSP) Nonce

```rust
let mut config = SecurityConfig::safe();

// Set a CSP nonce for inline scripts/styles
config.csp_nonce = Some("random-nonce-12345".to_string());

// Use in rendered output
let html = renderer.render_with_csp(&ast, &config)?;
// Inline styles will include: style="..." nonce="random-nonce-12345"
```

---

## ⚡ Performance Characteristics

### Configuration Caching

SecurityConfig is designed to be created once and reused:

```rust
use once_cell::sync::Lazy;

// Global configuration for consistent security
static BLOG_CONFIG: Lazy<SecurityConfig> = Lazy::new(|| {
    let mut config = SecurityConfig::safe();
    config.allowed_tags.insert("video".to_string());
    config
});

// Use throughout application
let lmd = LightningMD::with_security(BLOG_CONFIG.clone());
```

### Performance Impact

```
Operation                | Time Impact | Memory Impact
-------------------------|-------------|---------------
Tag lookup               | O(1)        | HashSet overhead
Attribute lookup         | O(1)        | HashMap overhead
URL validation           | O(n)        | None
Configuration creation   | O(m)        | m = total elements
Configuration clone      | O(m)        | Deep copy

Where n = URL length, m = number of configured elements
```

### Optimization Tips

1. **Pre-compile Configurations**
   ```rust
   // Create configurations at startup
   lazy_static! {
       static ref CONFIGS: HashMap<&'static str, SecurityConfig> = {
           let mut m = HashMap::new();
           m.insert("comment", SecurityConfig::strict());
           m.insert("post", SecurityConfig::safe());
           m.insert("admin", SecurityConfig::trusted());
           m
       };
   }
   ```

2. **Avoid Repeated Cloning**
   ```rust
   // Bad: Creates new config for each conversion
   for content in contents {
       let config = SecurityConfig::safe(); // Allocation
       let lmd = LightningMD::with_security(config);
       results.push(lmd.convert(content)?);
   }

   // Good: Reuse configuration
   let config = SecurityConfig::safe();
   let lmd = LightningMD::with_security(config);
   for content in contents {
       results.push(lmd.convert(content)?);
   }
   ```

---

## 🧪 Usage Examples

### Basic Security Setup

```rust
use lightning_md::{LightningMD, SecurityConfig, SecurityMode};

// For user comments
let comment_config = SecurityConfig::strict();
let comment_renderer = LightningMD::with_security(comment_config);

// For blog posts
let post_config = SecurityConfig::safe();
let post_renderer = LightningMD::with_security(post_config);

// For admin content
let admin_config = SecurityConfig::trusted();
let admin_renderer = LightningMD::with_security(admin_config);
```

### Custom Security Policy

```rust
use std::collections::{HashMap, HashSet};

// Create custom configuration for a forum
let mut config = SecurityConfig {
    mode: SecurityMode::Safe,
    allowed_tags: [
        "p", "br", "strong", "em", "code", "pre",
        "ul", "ol", "li", "blockquote", "a", "img",
        "h3", "h4", "h5", "h6" // No h1/h2 for users
    ].iter().map(|s| s.to_string()).collect(),
    
    allowed_attributes: {
        let mut attrs = HashMap::new();
        attrs.insert("a".to_string(), vec!["href".to_string()]);
        attrs.insert("img".to_string(), vec!["src".to_string(), "alt".to_string()]);
        attrs
    },
    
    allowed_url_schemes: vec!["https".to_string()],
    csp_nonce: None,
};

// Further restrictions
config.allowed_tags.remove("iframe");
config.allowed_tags.remove("video");
```

### Dynamic Security Levels

```rust
#[derive(Clone, Copy)]
enum UserRole {
    Guest,
    Member,
    Moderator,
    Admin,
}

fn get_security_config(role: UserRole) -> SecurityConfig {
    match role {
        UserRole::Guest => SecurityConfig::strict(),
        UserRole::Member => {
            let mut config = SecurityConfig::strict();
            config.allowed_tags.insert("img".to_string());
            config.allowed_attributes.insert(
                "img".to_string(),
                vec!["src".to_string(), "alt".to_string()]
            );
            config
        },
        UserRole::Moderator => SecurityConfig::safe(),
        UserRole::Admin => SecurityConfig::trusted(),
    }
}

// Usage
let user_role = get_user_role();
let config = get_security_config(user_role);
let lmd = LightningMD::with_security(config);
```

### Security Policy Templates

```rust
impl SecurityConfig {
    /// Configuration for e-commerce product descriptions
    pub fn ecommerce() -> Self {
        let mut config = Self::safe();
        
        // Allow additional commerce-related tags
        config.allowed_tags.extend([
            "table", "thead", "tbody", "tr", "td", "th",
            "dl", "dt", "dd", "figure", "figcaption"
        ].iter().map(|s| s.to_string()));
        
        // No external links in product descriptions
        config.allowed_url_schemes = vec![];
        
        config
    }
    
    /// Configuration for educational content
    pub fn educational() -> Self {
        let mut config = Self::safe();
        
        // Allow math and diagram tags
        config.allowed_tags.extend([
            "math", "svg", "figure", "figcaption",
            "details", "summary"
        ].iter().map(|s| s.to_string()));
        
        // Allow educational video embeds
        config.allowed_tags.insert("iframe".to_string());
        config.allowed_attributes.insert(
            "iframe".to_string(),
            vec![
                "src".to_string(),
                "width".to_string(),
                "height".to_string(),
                "title".to_string()
            ]
        );
        
        config
    }
}
```

---

## 🛡️ Security Violation Reporting

### Integration with Sandbox

```rust
use lightning_md::security::{Sandbox, SandboxConfig};

let security_config = SecurityConfig::safe();
let sandbox_config = SandboxConfig::from_security_config(&security_config);

let mut sandbox = Sandbox::new(sandbox_config);
let mut ast = parser.parse(content)?;

sandbox.process_ast(&mut ast, 0)?;

if sandbox.has_violations() {
    let report = sandbox.create_report();
    
    // Log violations
    for violation in sandbox.get_violations() {
        log::warn!(
            "Security violation: {:?} - {}",
            violation.violation_type,
            violation.message
        );
    }
    
    // Metrics
    metrics::increment_counter!(
        "security.violations",
        "type" => format!("{:?}", violation.violation_type)
    );
}
```

---

## ⚠️ Common Pitfalls

### 1. Mode vs. Custom Configuration

```rust
// WRONG: Mode doesn't affect custom settings
let mut config = SecurityConfig::strict();
config.allowed_tags.insert("script".to_string()); // Still dangerous!

// RIGHT: Mode sets the baseline
let config = if untrusted {
    SecurityConfig::strict() // Use as-is
} else {
    let mut cfg = SecurityConfig::safe();
    // Customize from safe baseline
    cfg.allowed_tags.insert("video".to_string());
    cfg
};
```

### 2. URL Scheme Validation

```rust
// WRONG: Forgot to restrict schemes
let mut config = SecurityConfig::safe();
config.allowed_tags.insert("a".to_string());
// javascript: URLs still allowed!

// RIGHT: Always configure URL schemes
config.allowed_url_schemes = vec!["https".to_string()];
```

### 3. Attribute Allowlisting

```rust
// WRONG: Added tag but forgot attributes
config.allowed_tags.insert("video".to_string());
// No attributes allowed, video won't work

// RIGHT: Add both tag and attributes
config.allowed_tags.insert("video".to_string());
config.allowed_attributes.insert(
    "video".to_string(),
    vec!["src".to_string(), "controls".to_string()]
);
```

---

## 🔗 Related Documentation

- [SecurityMode Enum](./SecurityMode.md) - Security mode details
- [Sandbox Class](./Sandbox.md) - Advanced security sandboxing
- [HtmlSanitizer](../internal/HtmlSanitizer.md) - HTML sanitization implementation
- [Security Features](../../features/security.md) - Overview of security features
- [Security Examples](../../examples/security.md) - Common security patterns