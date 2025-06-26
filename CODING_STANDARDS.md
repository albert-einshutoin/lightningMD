# LightningMD Coding Standards

## API Design Guidelines

### Error Handling

1. **Use LMDResult for all processing functions**
   ```rust
   // ✅ Good
   pub fn process_markdown(&self, input: &str) -> LMDResult<String>
   
   // ❌ Avoid
   pub fn process_markdown(&self, input: &str) -> Result<String, MyError>
   ```

2. **Convert plugin errors to LMDError**
   ```rust
   // ✅ Good
   self.plugin_registry.register(plugin)
       .map_err(|e| LMDError::ProcessingError(e.to_string()))
   
   // ❌ Avoid
   self.plugin_registry.register(plugin) // Returns Result<(), PluginError>
   ```

3. **Avoid panic! in production code**
   - Use `panic!` only in test code
   - Always return appropriate errors for recoverable conditions

### Function Naming

1. **Constructor patterns**
   - `new()` - Default constructor
   - `with_*()` - Constructor with specific options
   - `from_*()` - Conversion constructor

2. **Processing functions**
   - `to_*()` - Convert to format (e.g., `to_html`, `to_json`)
   - `parse_*()` - Parse input (e.g., `parse_markdown`)
   - `render_*()` - Render output (e.g., `render_html`)
   - `process_*()` - General processing (e.g., `process_files`)

3. **Getter/Setter patterns**
   - `get_*()` - Explicit getter (when needed)
   - Simple property name for most getters (e.g., `options()`)
   - `set_*()` - Setter functions

### Return Types

1. **Consistent Result types**
   - Processing functions: `LMDResult<T>`
   - Plugin functions: `LMDResult<()>` (converted from PluginError)
   - Getters: Direct return type (no Result needed)
   - Constructors: Direct return type or `LMDResult<Self>`

2. **Error conversion patterns**
   ```rust
   // Convert specific errors to LMDError
   .map_err(|e| LMDError::ProcessingError(e.to_string()))
   .map_err(|e| LMDError::ParseError(format!("Invalid input: {}", e)))
   ```

### Documentation

1. **All public functions must have documentation**
   ```rust
   /// Convert Markdown to HTML with error handling
   /// 
   /// # Arguments
   /// * `markdown` - Input markdown text
   /// 
   /// # Returns
   /// * `Ok(String)` - Rendered HTML
   /// * `Err(LMDError)` - Processing error
   /// 
   /// # Example
   /// ```rust
   /// let lmd = LightningMD::new();
   /// let html = lmd.to_html("# Hello").unwrap();
   /// assert!(html.contains("<h1>"));
   /// ```
   pub fn to_html(&self, markdown: &str) -> LMDResult<String>
   ```

2. **Module-level documentation**
   - Every module should have `//!` documentation
   - Explain the module's purpose and main concepts

### Type Safety

1. **Use proper types instead of primitives**
   ```rust
   // ✅ Good
   pub struct SecurityLevel(u8);
   
   // ❌ Avoid magic numbers
   pub fn set_security(level: u8) // What do the numbers mean?
   ```

2. **Leverage the type system**
   ```rust
   // ✅ Good - impossible to misuse
   pub enum SecurityMode {
       Strict,
       Safe,
       Trusted,
       Unsafe,
   }
   
   // ❌ Avoid - easy to misuse
   pub fn set_security_mode(mode: &str)
   ```

### Memory Management

1. **Use `&str` for input, `String` for output**
   ```rust
   // ✅ Good
   pub fn process(&self, input: &str) -> LMDResult<String>
   
   // ❌ Avoid unnecessary cloning
   pub fn process(&self, input: String) -> LMDResult<String>
   ```

2. **Prefer borrowing over cloning**
   ```rust
   // ✅ Good
   pub fn analyze(&self, content: &str, options: &AnalysisOptions)
   
   // ❌ Avoid
   pub fn analyze(&self, content: String, options: AnalysisOptions)
   ```

## Code Organization

### Module Structure
```
src/
├── lib.rs              # Main API
├── ast.rs              # AST definitions
├── parser.rs           # Parsing logic
├── renderer/           # Rendering modules
│   ├── mod.rs
│   ├── html.rs
│   └── json.rs
├── plugin/             # Plugin system
├── security/           # Security features
└── tests/              # Test modules
```

### Import Organization
```rust
// Standard library
use std::collections::HashMap;
use std::sync::Arc;

// External crates
use serde::{Serialize, Deserialize};
use pulldown_cmark::Parser;

// Internal modules
use crate::{LMDResult, LMDError};
use crate::ast::AstNode;
```

## Testing Guidelines

### Test Organization
1. Unit tests in same file with `#[cfg(test)]`
2. Integration tests in `tests/` directory
3. Benchmark tests in `benches/` directory

### Test Naming
```rust
#[test]
fn test_markdown_to_html_basic() { }

#[test]
fn test_math_support_inline() { }

#[test]
fn test_error_handling_invalid_input() { }
```

### Test Structure
```rust
#[test]
fn test_feature() {
    // Arrange
    let lmd = LightningMD::new();
    let input = "# Test";
    
    // Act
    let result = lmd.to_html(input);
    
    // Assert
    assert!(result.is_ok());
    let html = result.unwrap();
    assert!(html.contains("<h1>Test</h1>"));
}
```

## Performance Guidelines

1. **Avoid unnecessary allocations**
2. **Use string slices when possible**
3. **Leverage SIMD when available**
4. **Pool frequently allocated objects**
5. **Measure before optimizing**

## Security Guidelines

1. **Always escape HTML output by default**
2. **Validate URLs and attributes**
3. **Sanitize user input**
4. **Use safe defaults**
5. **Provide security configuration options**

## WASM Compatibility

1. **All WASM functions should handle errors gracefully**
2. **Convert Rust errors to JsValue**
3. **Use `wasm_bindgen` attributes consistently**
4. **Provide TypeScript definitions for all exports**

## Commit Message Format

```
<type>(<scope>): <description>

<body>

<footer>
```

Types: feat, fix, docs, style, refactor, test, chore
Scopes: parser, renderer, plugin, wasm, api, etc.

Example:
```
feat(math): add LaTeX math support

- Implement InlineMath and DisplayMath AST nodes
- Add HTML rendering with proper CSS classes
- Include comprehensive test suite

Closes #123
```