# LightningMD CLI Usage Guide

LightningMD provides a powerful command-line interface for high-performance Markdown processing with advanced features.

## Installation

```bash
cargo install lightningmd
# or
cargo build --release
```

## Basic Commands

### Single File Conversion

```bash
# Convert Markdown to HTML
lmd html -i document.md -o output.html

# Convert to JSON AST
lmd json -i document.md -o ast.json --pretty

# Parse and display AST (debugging)
lmd parse -i document.md
```

### Batch Processing

Process multiple files at once with parallel processing:

```bash
# Convert entire directory
lmd batch -i docs/ -o site/ --verbose

# Preserve directory structure
lmd batch -i src/ -o dist/ --preserve-structure

# Use specific preset
lmd batch -i content/ -o public/ --preset blog --jobs 8

# Force overwrite existing files
lmd batch -i . -o output/ --force
```

### Watch Mode

Automatically convert files when they change:

```bash
# Watch directory for changes
lmd watch -i src/ -o dist/

# Include initial build
lmd watch -i docs/ -o site/ --initial-build

# Use preset and ignore patterns
lmd watch -i content/ -o public/ --preset docs --ignore "temp/**,*.tmp"
```

### Document Analysis

Analyze Markdown documents for insights:

```bash
# Full analysis
lmd analyze -i document.md

# JSON output
lmd analyze -i document.md --format json

# Specific analysis components
lmd analyze -i doc.md --metrics --structure --insights

# Disable certain features
lmd analyze -i doc.md --no-accessibility --no-reading-time
```

### Custom Templates

Apply custom HTML templates:

```bash
# Use custom template
lmd template -i document.md -o page.html -t theme.html

# Pass template variables
lmd template -i doc.md -o page.html -t template.html --vars "author=John,version=1.0"

# Use with preset
lmd template -i content.md -o final.html -t blog-template.html --preset blog
```

### Configuration Management

```bash
# Create default configuration
lmd config --init

# Validate configuration
lmd config --validate

# Show current configuration
lmd config --show

# Use custom config file
lmd config --init -f custom-config.toml
```

### Security Features

```bash
# Secure conversion with sandboxing
lmd secure -i document.md -o safe.html --security-report

# Custom security settings
lmd secure -i doc.md -o output.html \
  --allowed-domains "example.com,docs.rs" \
  --allowed-protocols "https" \
  --block-patterns "script,onclick" \
  --max-depth 5 \
  --strip-html
```

### Statistics and Benchmarking

```bash
# Document statistics
lmd stats -i document.md

# JSON statistics
lmd stats -i document.md --format json

# Content extraction
lmd extract -i document.md --type headings
lmd extract -i document.md --type links --format json
lmd extract -i document.md --type code-blocks --filter javascript

# Performance benchmarking
lmd bench -i large-document.md --iterations 1000
lmd bench -i test.md --format json --iterations 500
```

## Configuration File

Create `lightningmd.toml` for project-specific settings:

```toml
[parser]
tables = true
footnotes = true
strikethrough = true
tasklists = true
smart_punctuation = true
html = true
security_mode = "safe"
autolink = true
emoji = true
mentions = true
highlight = true

[output]
extension = "html"
preserve_structure = true
force = false
template_path = "templates/default.html"

[watch]
ignore_patterns = ["node_modules/**", ".git/**", "*.tmp"]
initial_build = true
debounce_ms = 500

[batch]
max_jobs = 4
show_progress = true
continue_on_error = false
```

## Template System

Create custom HTML templates with variables:

```html
<!DOCTYPE html>
<html>
<head>
    <title>{{title}}</title>
    <meta name="author" content="{{author}}">
</head>
<body>
    {{content}}
    <footer>Generated on {{timestamp}}</footer>
</body>
</html>
```

Available template variables:
- `{{content}}` - Converted HTML content
- `{{title}}` - Document title (from filename)
- `{{file_path}}` - Source file path
- `{{timestamp}}` - Generation timestamp
- Custom variables via `--vars key=value`

## Presets

Built-in configuration presets:

- **`blog`** - Optimized for blog posts (GFM, emoji, syntax highlighting)
- **`docs`** - Technical documentation (tables, footnotes, math)
- **`github`** - GitHub-compatible output (full GFM support)

```bash
# Use preset
lmd html -i document.md -o output.html --preset blog
lmd batch -i posts/ -o site/ --preset blog
```

## Performance Tips

1. **Batch Processing**: Use `batch` command for multiple files
2. **Parallel Jobs**: Increase `--jobs` for faster processing
3. **Watch Mode**: Use for development workflows
4. **Streaming**: CLI uses fast streaming renderer by default
5. **Incremental**: Batch mode skips unchanged files

## Integration Examples

### Build Scripts

```bash
#!/bin/bash
# Build documentation
lmd batch -i docs/ -o dist/docs/ --preset docs --verbose
lmd analyze -i README.md --format json > dist/analysis.json
```

### CI/CD Pipeline

```yaml
# GitHub Actions
- name: Build Documentation
  run: |
    lmd config --init
    lmd batch -i docs/ -o site/ --preset docs --force
    lmd stats -i docs/ --format json > site/stats.json
```

### Development Workflow

```bash
# Terminal 1: Watch for changes
lmd watch -i src/ -o dist/ --initial-build --preset blog

# Terminal 2: Local server
cd dist && python -m http.server 8000
```

## Advanced Features

### Security Analysis

The `secure` command provides detailed security reporting:

```bash
lmd secure -i untrusted.md -o safe.html --security-report
```

Reports include:
- Blocked URLs and patterns
- Security violations by type
- Recommendations for safer content

### Document Insights

The `analyze` command provides comprehensive analysis:

- **Metrics**: Word count, reading time, complexity score
- **Structure**: Heading hierarchy, table of contents
- **Content**: Links, images, code blocks analysis
- **Style**: Writing patterns, content balance
- **Accessibility**: Alt text, heading structure validation
- **SEO**: Optimization recommendations

### Template Variables

Advanced template usage:

```bash
# Blog post template
lmd template -i post.md -o article.html -t blog.html \
  --vars "author=Jane Doe,category=Tech,tags=rust,markdown"

# Documentation template  
lmd template -i guide.md -o doc.html -t docs.html \
  --vars "version=1.0,project=LightningMD,date=2024-01-15"
```

## Error Handling

LightningMD provides detailed error messages and exit codes:

- `0` - Success
- `1` - General error
- `2` - File not found
- `3` - Permission denied
- `4` - Invalid configuration

Use `--verbose` flag for detailed output during batch operations.

## Custom Rendering Commands

### `render` - Custom format rendering with templates

The `render` command provides advanced template-based rendering with multiple output formats:

```bash
# Basic HTML rendering with default template
lmd render -i document.md -o output.html

# Use predefined blog template
lmd render -i article.md -o blog.html --template blog --var title="My Blog Post" --var author="John Doe"

# Use predefined documentation template
lmd render -i readme.md -o docs.html --template docs --var version="1.0.0"

# Enable advanced features
lmd render -i document.md -o advanced.html --syntax-highlight --math --diagrams --toc --footnotes

# Custom template file
lmd render -i document.md -o custom.html --template ./templates/custom.html --var theme="dark"

# Multiple output formats
lmd render -i document.md -o document.pdf --format pdf --template latex
lmd render -i document.md -o document.tex --format latex --pretty
lmd render -i document.md -o document.txt --format text

# With assets and minification
lmd render -i document.md -o output.html --css styles.css --js scripts.js --minify --assets-dir ./assets

# Advanced template variables
lmd render -i document.md -o output.html \
    --var title="Document Title" \
    --var author="Jane Smith" \
    --var date="2024-01-15" \
    --var theme="professional" \
    --var toc_depth="3"
```

#### Predefined Templates

- **blog**: Optimized for blog posts with author info, dates, and social sharing
- **docs**: Documentation template with TOC, navigation, and search
- **latex**: LaTeX output for academic papers and PDFs

#### Supported Output Formats

- **html**: HTML with custom templates
- **pdf**: PDF generation (requires additional dependencies)
- **epub**: EPUB e-book format
- **latex**: LaTeX document
- **docx**: Microsoft Word format
- **text**: Plain text with formatting
- **xml**: XML structure

#### Rendering Features

- **--syntax-highlight**: Code syntax highlighting with language detection
- **--math**: Mathematical formula rendering (MathJax/KaTeX)
- **--diagrams**: Diagram rendering (Mermaid, PlantUML)
- **--toc**: Automatic table of contents generation
- **--footnotes**: Enhanced footnote processing with back-references
- **--minify**: Minify output for production
- **--pretty**: Pretty-print output for development

#### Plugin System

The custom renderer supports a powerful plugin system:

- **SyntaxHighlightPlugin**: Advanced code highlighting with line numbers
- **MathRenderingPlugin**: Mathematical expressions with MathJax/KaTeX
- **DiagramRenderingPlugin**: Support for Mermaid, PlantUML diagrams
- **TocGenerationPlugin**: Automatic table of contents with anchors
- **FootnoteProcessingPlugin**: Enhanced footnote formatting and numbering

#### Template System

Templates use Handlebars-like syntax with support for:

- Variable substitution: `{{title}}`
- Conditional blocks: `{{#if condition}}...{{/if}}`
- Loops: `{{#each items}}...{{/each}}`
- Partials: `{{>header}}`
- Helper functions: `{{json data}}`

Example blog template:

```html
<!DOCTYPE html>
<html>
<head>
    <title>{{title}}</title>
    <meta name="author" content="{{author}}">
    <meta name="date" content="{{date}}">
</head>
<body>
    <article class="blog-post">
        <header>
            <h1>{{title}}</h1>
            <time datetime="{{date}}">{{formatted_date}}</time>
            <address>by {{author}}</address>
        </header>
        <main>
            {{{content}}}
        </main>
        {{#if toc}}
        <nav class="table-of-contents">
            {{{toc_html}}}
        </nav>
        {{/if}}
    </article>
</body>
</html>
```