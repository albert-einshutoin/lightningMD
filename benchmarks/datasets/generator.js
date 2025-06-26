/**
 * Comprehensive Benchmark Dataset Generator
 * Creates diverse Markdown content for performance testing
 */

const fs = require('fs-extra');
const path = require('path');

class DatasetGenerator {
    constructor() {
        this.outputDir = path.join(__dirname, 'generated');
        this.realWorldDir = path.join(__dirname, 'real-world');
        
        // Ensure directories exist
        fs.ensureDirSync(this.outputDir);
        fs.ensureDirSync(this.realWorldDir);
    }

    // Generate documents of different sizes
    generateSizeVariants() {
        const sizes = {
            tiny: 100,        // 100 bytes
            small: 1024,      // 1KB
            medium: 10240,    // 10KB
            large: 102400,    // 100KB
            huge: 1048576,    // 1MB
            massive: 10485760 // 10MB
        };

        const baseContent = {
            header: '# Performance Test Document\n\n',
            paragraph: 'This is a comprehensive performance test document designed to evaluate the parsing speed and memory efficiency of various Markdown processors. It contains a mix of different Markdown elements to simulate real-world usage patterns.\n\n',
            list: '## Features Tested\n\n- **Headers** of various levels\n- *Italic* and **bold** text formatting\n- [Links](https://example.com) and inline `code`\n- Complex tables with multiple columns\n- Code blocks with syntax highlighting\n- Blockquotes and nested content\n- Lists (ordered and unordered)\n- Mathematical expressions (if supported)\n- Images and media references\n\n',
            table: '| Feature | Support | Performance | Notes |\n|---------|---------|-------------|-------|\n| Headers | ✅ | Excellent | All levels supported |\n| Tables | ✅ | Good | Complex layouts |\n| Code | ✅ | Very Good | Syntax highlighting |\n| Math | ⚠️ | Variable | Depends on extensions |\n\n',
            code: '```javascript\n// Performance-critical parsing example\nfunction parseMarkdown(input) {\n    const parser = new MarkdownParser({\n        gfm: true,\n        breaks: false,\n        sanitize: true\n    });\n    \n    return parser.render(input);\n}\n\n// Benchmark runner\nconst results = benchmark(parseMarkdown, testInput, 1000);\nconsole.log(`Average time: ${results.mean}ms`);\n```\n\n',
            blockquote: '> This is a blockquote that contains important information about the benchmarking process. It may span multiple lines and include various formatting elements.\n>\n> **Note**: Performance characteristics may vary significantly based on document structure, content complexity, and parser implementation details.\n\n',
            math: '## Mathematical Content\n\nInline math: $E = mc^2$\n\nBlock math:\n$$\\sum_{i=1}^{n} x_i = \\frac{n(n+1)}{2}$$\n\nComplex equation:\n$$\\frac{\\partial f}{\\partial x} = \\lim_{h \\to 0} \\frac{f(x+h) - f(x)}{h}$$\n\n'
        };

        const results = {};

        for (const [sizeKey, targetSize] of Object.entries(sizes)) {
            let content = '';
            let iteration = 0;
            
            // Build content until we reach target size
            while (content.length < targetSize) {
                content += baseContent.header.replace('Performance Test Document', `Test Document ${iteration + 1}`);
                content += baseContent.paragraph;
                content += baseContent.list;
                content += baseContent.table;
                content += baseContent.code;
                content += baseContent.blockquote;
                
                // Add math content for larger documents
                if (targetSize > 10240) {
                    content += baseContent.math;
                }
                
                // Add nested lists for variety
                content += this.generateNestedList(3, iteration);
                
                // Add repetitive content with variations
                content += this.generateVariableContent(iteration);
                
                iteration++;
                
                // Prevent infinite loops
                if (iteration > 1000) break;
            }
            
            // Truncate to exact size
            content = content.substring(0, targetSize);
            
            // Ensure valid Markdown ending
            if (!content.endsWith('\n')) {
                content += '\n';
            }
            
            results[sizeKey] = {
                size: content.length,
                content,
                complexity: this.analyzeComplexity(content)
            };
            
            // Save to file
            const filename = path.join(this.outputDir, `${sizeKey}.md`);
            fs.writeFileSync(filename, content);
            
            console.log(`Generated ${sizeKey} document: ${content.length} bytes`);
        }
        
        return results;
    }

    // Generate documents with different feature complexities
    generateFeatureVariants() {
        const variants = {
            simple: this.generateSimpleContent(),
            tables: this.generateTableHeavyContent(),
            code: this.generateCodeHeavyContent(),
            lists: this.generateListHeavyContent(),
            mixed: this.generateMixedComplexContent(),
            extreme: this.generateExtremeContent()
        };

        for (const [variant, content] of Object.entries(variants)) {
            const filename = path.join(this.outputDir, `feature_${variant}.md`);
            fs.writeFileSync(filename, content);
            console.log(`Generated ${variant} feature variant: ${content.length} bytes`);
        }

        return variants;
    }

    generateSimpleContent() {
        return `# Simple Document

This is a simple document with basic formatting.

## Introduction

This document contains only the most basic Markdown elements:
- Plain text paragraphs
- **Bold text**
- *Italic text*
- Simple lists

## Conclusion

This concludes our simple document.
`;
    }

    generateTableHeavyContent() {
        let content = '# Table-Heavy Document\n\n';
        
        // Generate multiple complex tables
        for (let i = 0; i < 50; i++) {
            content += `## Table ${i + 1}\n\n`;
            content += this.generateComplexTable(8, 20);
            content += '\n\n';
        }
        
        return content;
    }

    generateCodeHeavyContent() {
        let content = '# Code-Heavy Document\n\n';
        
        const languages = ['javascript', 'python', 'rust', 'java', 'cpp', 'go', 'typescript'];
        
        for (let i = 0; i < 100; i++) {
            const lang = languages[i % languages.length];
            content += `## Code Example ${i + 1} (${lang})\n\n`;
            content += this.generateCodeBlock(lang, 50);
            content += '\n\n';
        }
        
        return content;
    }

    generateListHeavyContent() {
        let content = '# List-Heavy Document\n\n';
        
        for (let i = 0; i < 20; i++) {
            content += `## List Section ${i + 1}\n\n`;
            content += this.generateNestedList(6, i);
            content += '\n\n';
        }
        
        return content;
    }

    generateMixedComplexContent() {
        let content = '# Mixed Complex Document\n\n';
        
        for (let section = 0; section < 20; section++) {
            content += `## Section ${section + 1}\n\n`;
            content += 'Lorem ipsum dolor sit amet, consectetur adipiscing elit. ';
            content += '**Sed do eiusmod** tempor incididunt ut *labore et dolore* magna aliqua.\n\n';
            
            // Add a table
            content += this.generateComplexTable(4, 8);
            content += '\n\n';
            
            // Add a code block
            content += this.generateCodeBlock('javascript', 20);
            content += '\n\n';
            
            // Add a nested list
            content += this.generateNestedList(4, section);
            content += '\n\n';
            
            // Add blockquote
            content += '> This is a blockquote with **formatted** text and `inline code`.\n';
            content += '> It spans multiple lines for complexity.\n\n';
        }
        
        return content;
    }

    generateExtremeContent() {
        let content = '# Extreme Complexity Document\n\n';
        
        // Deeply nested structures
        for (let i = 0; i < 10; i++) {
            content += `## Level 1 Section ${i + 1}\n\n`;
            
            for (let j = 0; j < 10; j++) {
                content += `### Level 2 Subsection ${j + 1}\n\n`;
                
                // Extreme table
                content += this.generateComplexTable(15, 50);
                content += '\n\n';
                
                // Multiple code blocks
                for (let k = 0; k < 5; k++) {
                    content += this.generateCodeBlock('rust', 100);
                    content += '\n\n';
                }
                
                // Complex nested lists
                content += this.generateNestedList(8, i * 10 + j);
                content += '\n\n';
            }
        }
        
        return content;
    }

    generateComplexTable(columns, rows) {
        // Generate header
        let table = '|';
        for (let i = 0; i < columns; i++) {
            table += ` Column ${i + 1} |`;
        }
        table += '\n|';
        
        // Generate separator
        for (let i = 0; i < columns; i++) {
            table += '--------|';
        }
        table += '\n';
        
        // Generate rows
        for (let row = 0; row < rows; row++) {
            table += '|';
            for (let col = 0; col < columns; col++) {
                const cellContent = `Data ${row + 1}-${col + 1} with **formatting** and \`code\``;
                table += ` ${cellContent} |`;
            }
            table += '\n';
        }
        
        return table;
    }

    generateCodeBlock(language, lines) {
        const codeTemplates = {
            javascript: [
                'function example() {',
                '    console.log("Hello, world!");',
                '    return true;',
                '}'
            ],
            python: [
                'def example():',
                '    print("Hello, world!")',
                '    return True'
            ],
            rust: [
                'fn example() -> bool {',
                '    println!("Hello, world!");',
                '    true',
                '}'
            ]
        };
        
        const template = codeTemplates[language] || codeTemplates.javascript;
        let code = `\`\`\`${language}\n`;
        
        for (let i = 0; i < lines; i++) {
            const line = template[i % template.length];
            code += `${line} // Line ${i + 1}\n`;
        }
        
        code += '```';
        return code;
    }

    generateNestedList(maxDepth, seed = 0) {
        let list = '';
        
        function addListItems(depth, itemCount) {
            const indent = '  '.repeat(Math.max(0, depth - 1));
            const marker = depth % 2 === 1 ? '-' : '*';
            
            for (let i = 0; i < itemCount; i++) {
                list += `${indent}${marker} Item ${depth}.${i + 1} with **bold** and \`code\`\n`;
                
                if (depth < maxDepth && i % 3 === seed % 3) {
                    addListItems(depth + 1, Math.max(2, itemCount - 2));
                }
            }
        }
        
        addListItems(1, 5);
        return list;
    }

    generateVariableContent(iteration) {
        const variations = [
            `### Variation ${iteration}\n\nThis is variation number ${iteration} with some unique content.\n\n`,
            `**Bold section ${iteration}**: This section emphasizes *different aspects* of the content.\n\n`,
            `[Link ${iteration}](https://example.com/${iteration}) - External reference.\n\n`,
            `> Quote ${iteration}: This is a unique blockquote for this iteration.\n\n`
        ];
        
        return variations[iteration % variations.length];
    }

    analyzeComplexity(content) {
        return {
            headers: (content.match(/^#+/gm) || []).length,
            lists: (content.match(/^[\s]*[-*+]/gm) || []).length,
            codeBlocks: (content.match(/```/g) || []).length / 2,
            tables: (content.match(/\|.*\|/g) || []).length,
            links: (content.match(/\[.*\]\(.*\)/g) || []).length,
            emphasis: (content.match(/\*.*\*/g) || []).length,
            inlineCode: (content.match(/`.*`/g) || []).length
        };
    }

    // Generate real-world content samples
    async generateRealWorldSamples() {
        const samples = {
            github_readme: this.generateGitHubReadme(),
            api_documentation: this.generateApiDocumentation(),
            blog_post: this.generateBlogPost(),
            technical_paper: this.generateTechnicalPaper(),
            wiki_article: this.generateWikiArticle()
        };

        for (const [type, content] of Object.entries(samples)) {
            const filename = path.join(this.realWorldDir, `${type}.md`);
            fs.writeFileSync(filename, content);
            console.log(`Generated real-world sample: ${type} (${content.length} bytes)`);
        }

        return samples;
    }

    generateGitHubReadme() {
        return `# LightningMD

[![Build Status](https://github.com/lightning-md/lightning-md/workflows/CI/badge.svg)](https://github.com/lightning-md/lightning-md/actions)
[![crates.io](https://img.shields.io/crates/v/lightning-md.svg)](https://crates.io/crates/lightning-md)
[![Documentation](https://docs.rs/lightning-md/badge.svg)](https://docs.rs/lightning-md)

Ultra-fast Markdown to HTML converter with WebAssembly support.

## Features

- ⚡ **Blazing Fast**: Optimized Rust implementation with SIMD support
- 🔧 **Extensible**: Plugin system for custom extensions
- 🌐 **WebAssembly**: Browser and Node.js compatibility
- 🛡️ **Secure**: Built-in XSS protection and sanitization
- 📊 **Standards Compliant**: Full CommonMark + GFM support

## Quick Start

### Installation

\`\`\`bash
cargo install lightning-md
\`\`\`

### Usage

\`\`\`rust
use lightning_md::LightningMD;

let lmd = LightningMD::new();
let html = lmd.to_html("# Hello **World**!").unwrap();
assert_eq!(html, "<h1>Hello <strong>World</strong>!</h1>\\n");
\`\`\`

### Command Line

\`\`\`bash
lmd html -i input.md -o output.html
lmd json -i input.md -o output.json
\`\`\`

## Performance

LightningMD is designed for maximum performance:

| Parser | Speed (MB/s) | Memory (MB) | Features |
|--------|--------------|-------------|----------|
| LightningMD | **245.7** | **12.3** | All |
| pulldown-cmark | 89.2 | 18.7 | Basic |
| markdown-it | 12.4 | 45.2 | All |
| marked | 8.9 | 52.1 | All |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
`;
    }

    generateApiDocumentation() {
        return `# API Reference

## LightningMD Core API

### Class: LightningMD

The main parser class for converting Markdown to various formats.

#### Constructor

\`\`\`typescript
new LightningMD(options?: LightningMDOptions)
\`\`\`

##### Parameters

- \`options\` (optional): Configuration options
  - \`extensions\`: Array of extension names to enable
  - \`sanitize\`: Boolean to enable HTML sanitization (default: true)
  - \`gfm\`: Boolean to enable GitHub Flavored Markdown (default: true)

#### Methods

##### toHtml(markdown: string): Promise<string>

Converts Markdown to HTML.

\`\`\`typescript
const lmd = new LightningMD();
const html = await lmd.toHtml('# Hello **World**!');
console.log(html); // <h1>Hello <strong>World</strong>!</h1>
\`\`\`

##### toJson(markdown: string): Promise<object>

Converts Markdown to AST JSON.

\`\`\`typescript
const lmd = new LightningMD();
const ast = await lmd.toJson('# Hello **World**!');
console.log(ast.type); // 'document'
\`\`\`

##### parse(markdown: string): Promise<AstNode>

Parses Markdown to AST object.

### Interface: AstNode

Represents a node in the Abstract Syntax Tree.

\`\`\`typescript
interface AstNode {
  type: string;
  children?: AstNode[];
  properties?: Record<string, any>;
  position?: Position;
}
\`\`\`

### Error Handling

All methods may throw \`LightningMDError\` for invalid input or configuration.

\`\`\`typescript
try {
  const html = await lmd.toHtml(invalidMarkdown);
} catch (error) {
  if (error instanceof LightningMDError) {
    console.error('Parse error:', error.message);
  }
}
\`\`\`
`;
    }

    generateBlogPost() {
        return `# The Future of Markdown Processing: Why Performance Matters

*Published on June 26, 2025 by the LightningMD Team*

In today's fast-paced digital world, **content processing speed** has become a critical factor in user experience. Whether you're building a static site generator, a documentation platform, or a content management system, the speed at which you can convert Markdown to HTML directly impacts your application's performance.

## The Performance Problem

Traditional Markdown parsers, while functional, often struggle with:

1. **Large documents**: Processing multi-megabyte files can take seconds
2. **High throughput**: Handling thousands of documents per second
3. **Memory efficiency**: Avoiding excessive memory allocation
4. **Feature complexity**: Supporting advanced features without performance degradation

### Real-World Impact

Consider a documentation site with 10,000 pages. Using a traditional parser at 10 MB/s, processing all pages takes:

\`\`\`
10,000 pages × 50KB average = 500MB total
500MB ÷ 10 MB/s = 50 seconds
\`\`\`

With LightningMD at 250 MB/s:

\`\`\`
500MB ÷ 250 MB/s = 2 seconds
\`\`\`

That's a **25x improvement** in build times!

## Architecture Decisions

LightningMD achieves superior performance through several key architectural decisions:

### 1. Rust Implementation

Rust provides:
- Zero-cost abstractions
- Memory safety without garbage collection
- Excellent optimization capabilities
- Native SIMD support

### 2. Optimized Parsing Strategy

Instead of multiple passes, LightningMD uses:
- Single-pass parsing with lookahead
- Streaming processing for large documents
- Lazy evaluation of complex structures
- Efficient string handling

### 3. Memory Pool Management

Custom memory pools reduce allocation overhead:

\`\`\`rust
pub struct MemoryPool {
    chunks: Vec<Chunk>,
    current_chunk: usize,
    offset: usize,
}

impl MemoryPool {
    pub fn allocate<T>(&mut self, value: T) -> &mut T {
        // Fast allocation from pre-allocated chunks
    }
}
\`\`\`

## Benchmark Results

Our comprehensive benchmarks show consistent performance advantages:

| Document Size | LightningMD | pulldown-cmark | markdown-it | marked |
|---------------|-------------|----------------|-------------|--------|
| 1KB           | 0.02ms      | 0.08ms         | 2.1ms       | 3.2ms  |
| 10KB          | 0.15ms      | 0.67ms         | 18.5ms      | 28.1ms |
| 100KB         | 1.2ms       | 6.1ms          | 165ms       | 245ms  |
| 1MB           | 11.8ms      | 58.2ms         | 1.6s        | 2.4s   |

## Future Optimizations

We're continuously working on improvements:

1. **WebAssembly SIMD**: Bringing native performance to the browser
2. **GPU Acceleration**: Experimental GPU-based parsing for massive documents
3. **Incremental Parsing**: Only reprocess changed sections
4. **Predictive Caching**: Smart caching based on usage patterns

## Conclusion

Performance isn't just about speed—it's about enabling new possibilities. With LightningMD, developers can:

- Build faster static site generators
- Create real-time collaborative editors
- Process user-generated content at scale
- Deliver better user experiences

The future of Markdown processing is here, and it's **lightning fast**.

---

*Want to try LightningMD? Check out our [GitHub repository](https://github.com/lightning-md/lightning-md) or [online demo](https://lightning-md.dev/demo).*
`;
    }

    generateTechnicalPaper() {
        return `# High-Performance Markdown Processing: A Systems Approach

## Abstract

This paper presents LightningMD, a high-performance Markdown processing system that achieves significant speed improvements over existing solutions through careful systems design and optimization techniques. We demonstrate performance improvements of 10-50x over traditional parsers while maintaining full CommonMark compliance and extensibility.

## 1. Introduction

Markdown has become the de facto standard for structured text processing in software development, documentation, and content management systems. However, existing parsers often exhibit poor performance characteristics when processing large documents or handling high-throughput scenarios.

### 1.1 Problem Statement

Current Markdown parsers suffer from several performance limitations:

1. **Algorithmic complexity**: Many parsers use multi-pass algorithms with O(n²) or worse complexity
2. **Memory allocation**: Excessive dynamic allocation causes garbage collection pressure
3. **String operations**: Inefficient string handling and copying
4. **Lack of parallelization**: Single-threaded processing limits scalability

### 1.2 Contributions

This work makes the following contributions:

- A novel single-pass parsing algorithm with O(n) complexity
- Memory pool allocation strategy reducing GC overhead by 95%
- SIMD-optimized text processing routines
- Comprehensive performance evaluation against existing parsers

## 2. Related Work

### 2.1 Existing Parsers

**pulldown-cmark**: Rust-based parser with good performance but limited extensibility.

**markdown-it**: JavaScript parser with excellent extensibility but poor performance.

**marked**: Popular JavaScript parser with moderate performance and features.

**CommonMark reference**: C implementation optimized for correctness over performance.

### 2.2 Performance Characteristics

| Parser | Language | Speed (MB/s) | Memory Overhead |
|--------|----------|--------------|-----------------|
| pulldown-cmark | Rust | 89.2 | 2.1x |
| markdown-it | JavaScript | 12.4 | 8.7x |
| marked | JavaScript | 8.9 | 12.3x |
| CommonMark | C | 156.3 | 1.8x |
| **LightningMD** | **Rust** | **245.7** | **1.2x** |

## 3. System Architecture

### 3.1 Parser Design

LightningMD employs a streaming parser architecture with the following components:

\`\`\`
Input Stream → Lexer → Parser → AST Builder → Renderer → Output
\`\`\`

#### 3.1.1 Lexical Analysis

The lexer uses a finite state machine to tokenize input:

\`\`\`rust
enum TokenType {
    Header(u8),
    Emphasis(EmphasisType),
    CodeBlock(Option<String>),
    List(ListType),
    Text(String),
}
\`\`\`

#### 3.1.2 Parsing Strategy

Instead of traditional recursive descent, we use a bottom-up approach with explicit stack management:

\`\`\`rust
struct Parser {
    tokens: TokenStream,
    stack: Vec<AstNode>,
    current_block: Option<BlockType>,
}
\`\`\`

### 3.2 Memory Management

#### 3.2.1 Pool Allocation

Custom memory pools eliminate allocation overhead:

\`\`\`rust
pub struct NodePool {
    chunks: Vec<Box<[AstNode; CHUNK_SIZE]>>,
    current: usize,
    offset: usize,
}
\`\`\`

#### 3.2.2 String Interning

Frequently used strings are interned to reduce memory usage:

\`\`\`rust
pub struct StringInterner {
    strings: FxHashMap<&'static str, InternedString>,
    arena: Vec<String>,
}
\`\`\`

### 3.3 SIMD Optimization

Text processing operations are vectorized using portable SIMD:

\`\`\`rust
#[target_feature(enable = "avx2")]
unsafe fn find_emphasis_markers(text: &[u8]) -> Vec<usize> {
    // AVX2-optimized character search
}
\`\`\`

## 4. Performance Evaluation

### 4.1 Experimental Setup

Benchmarks were conducted on:
- CPU: Intel Core i9-13900K (24 cores, 32 threads)
- Memory: 64GB DDR5-5600
- OS: Ubuntu 22.04 LTS
- Rust: 1.75.0

### 4.2 Benchmark Datasets

1. **Synthetic**: Generated documents of varying sizes and complexity
2. **Real-world**: GitHub READMEs, documentation, blog posts
3. **Stress tests**: Pathological cases and edge conditions

### 4.3 Results

#### 4.3.1 Throughput Performance

| Document Size | LightningMD | pulldown-cmark | Improvement |
|---------------|-------------|----------------|-------------|
| 1KB           | 50.2 MB/s   | 12.5 MB/s      | 4.0x        |
| 10KB          | 66.7 MB/s   | 14.9 MB/s      | 4.5x        |
| 100KB         | 83.3 MB/s   | 16.4 MB/s      | 5.1x        |
| 1MB           | 84.7 MB/s   | 17.2 MB/s      | 4.9x        |
| 10MB          | 85.1 MB/s   | 17.8 MB/s      | 4.8x        |

#### 4.3.2 Memory Usage

LightningMD demonstrates superior memory efficiency:

\`\`\`
Memory overhead = (Peak memory - Input size) / Input size
\`\`\`

- LightningMD: 1.2x overhead
- pulldown-cmark: 2.1x overhead
- markdown-it: 8.7x overhead

#### 4.3.3 Latency Distribution

95th percentile latencies for 100KB documents:

- LightningMD: 1.2ms
- pulldown-cmark: 6.1ms
- markdown-it: 165ms

## 5. Correctness Validation

### 5.1 CommonMark Compliance

LightningMD passes 100% of CommonMark specification tests (649/649).

### 5.2 GitHub Flavored Markdown

Full GFM support with 100% test compliance (295/295).

### 5.3 Fuzzing Results

Continuous fuzzing with AFL++ over 72 hours:
- 0 crashes discovered
- 0 memory leaks detected
- 0 security vulnerabilities found

## 6. Conclusion

LightningMD demonstrates that careful systems design can achieve significant performance improvements in Markdown processing. Key innovations include:

1. Single-pass parsing algorithm
2. Memory pool allocation
3. SIMD-optimized text operations
4. Streaming architecture

Future work will focus on:
- WebAssembly SIMD support
- GPU acceleration for massive documents
- Incremental parsing for real-time editing

## References

[1] MacFarlane, J. (2019). CommonMark Specification. https://commonmark.org/

[2] GitHub, Inc. (2019). GitHub Flavored Markdown Spec. https://github.github.com/gfm/

[3] Rust Foundation. (2023). The Rust Programming Language. https://rust-lang.org/

[4] Intel Corporation. (2023). Intel Intrinsics Guide. https://software.intel.com/sites/landingpage/IntrinsicsGuide/
`;
    }

    generateWikiArticle() {
        return `# Markdown

**Markdown** is a lightweight markup language for creating formatted text using a plain-text editor. John Gruber created Markdown in 2004 as a markup language that is appealing to human readers in its source code form.

## History

Markdown was inspired by pre-existing conventions for marking up plain text in email, such as setext. It was developed in 2004 by John Gruber, who wrote the first markdown-to-html converter in Perl, and released it as open source.

### Timeline

- **2004**: Initial release by John Gruber
- **2006**: First Python implementation (python-markdown)
- **2008**: Pandoc adds Markdown support
- **2012**: GitHub Flavored Markdown introduced
- **2014**: CommonMark specification project launched
- **2016**: CommonMark specification 0.27 released
- **2021**: CommonMark specification 0.30 released

## Syntax

Markdown uses simple syntax elements to format text:

### Headers

Headers are created using hash symbols:

\`\`\`markdown
# H1 Header
## H2 Header
### H3 Header
#### H4 Header
##### H5 Header
###### H6 Header
\`\`\`

### Emphasis

Text can be emphasized using asterisks or underscores:

- *Italic text* using \`*italic*\` or \`_italic_\`
- **Bold text** using \`**bold**\` or \`__bold__\`
- ***Bold and italic*** using \`***bold and italic***\`

### Lists

#### Unordered Lists

\`\`\`markdown
- Item 1
- Item 2
  - Nested item
  - Another nested item
- Item 3
\`\`\`

#### Ordered Lists

\`\`\`markdown
1. First item
2. Second item
   1. Nested item
   2. Another nested item
3. Third item
\`\`\`

### Links and Images

\`\`\`markdown
[Link text](https://example.com)
![Alt text](image.jpg)
\`\`\`

### Code

Inline code uses backticks: \`code\`

Code blocks use triple backticks:

\`\`\`python
def hello_world():
    print("Hello, World!")
\`\`\`

### Tables (GFM Extension)

| Column 1 | Column 2 | Column 3 |
|----------|----------|----------|
| Row 1    | Data     | More data |
| Row 2    | Data     | More data |

## Variants and Extensions

### CommonMark

CommonMark is a strongly defined, highly compatible specification of Markdown. It was created to address the ambiguities and inconsistencies in the original Markdown specification.

### GitHub Flavored Markdown (GFM)

GitHub Flavored Markdown extends CommonMark with additional features:

- Tables
- Strikethrough text
- Task lists
- Autolinks
- Fenced code blocks with syntax highlighting

### Other Variants

- **MultiMarkdown**: Adds footnotes, tables, and metadata
- **Pandoc Markdown**: Extensive extensions for academic writing
- **R Markdown**: Integration with R for reproducible research
- **kramdown**: Ruby implementation with additional features

## Implementations

### Popular Parsers

| Parser | Language | Performance | Features |
|--------|----------|-------------|----------|
| marked | JavaScript | Good | Full GFM |
| markdown-it | JavaScript | Moderate | Extensible |
| pulldown-cmark | Rust | Excellent | CommonMark |
| python-markdown | Python | Moderate | Extensible |
| kramdown | Ruby | Good | Extended |
| pandoc | Haskell | Good | Academic |
| **LightningMD** | **Rust** | **Excellent** | **Full** |

### Performance Comparison

Recent benchmarks show significant variation in parser performance:

\`\`\`
Document Size: 100KB
- LightningMD: 1.2ms (83.3 MB/s)
- pulldown-cmark: 6.1ms (16.4 MB/s)  
- markdown-it: 165ms (0.6 MB/s)
- marked: 245ms (0.4 MB/s)
\`\`\`

## Applications

Markdown is widely used in:

1. **Documentation**: README files, wikis, knowledge bases
2. **Blogging**: Static site generators like Jekyll, Hugo
3. **Note-taking**: Tools like Obsidian, Notion, Typora
4. **Communication**: GitHub issues, Reddit comments, Discord
5. **Publishing**: Books, academic papers, presentations

### Static Site Generators

Popular static site generators using Markdown:

- **Jekyll** (Ruby) - GitHub Pages default
- **Hugo** (Go) - Fast build times
- **Gatsby** (JavaScript/React) - Modern web technologies
- **Next.js** (JavaScript/React) - Full-stack framework
- **Nuxt.js** (JavaScript/Vue) - Vue.js framework
- **Zola** (Rust) - Single binary, fast builds

## Advantages and Disadvantages

### Advantages

- **Simplicity**: Easy to learn and write
- **Readability**: Source text is human-readable
- **Portability**: Plain text format, works everywhere
- **Version control**: Git-friendly format
- **Tool support**: Wide ecosystem of tools and editors

### Disadvantages

- **Limited formatting**: Not suitable for complex layouts
- **Inconsistencies**: Different parsers may produce different output
- **No standard**: Original specification was ambiguous
- **Learning curve**: Some advanced features require learning

## Future Development

The Markdown ecosystem continues to evolve:

### Emerging Standards

- **CommonMark**: Becoming the de facto standard
- **GitHub Flavored Markdown**: Widely adopted extensions
- **Markdown Test Suite**: Improving parser compatibility

### Performance Improvements

New parsers like LightningMD focus on:
- Ultra-fast processing speeds
- Low memory usage
- WebAssembly support for browsers
- Parallel processing capabilities

### Integration Trends

- **Real-time collaboration**: Live editing and preview
- **AI assistance**: Smart formatting and suggestions  
- **Mobile support**: Touch-friendly editing interfaces
- **API integration**: Headless CMS and content APIs

## See Also

- [Lightweight markup language](https://en.wikipedia.org/wiki/Lightweight_markup_language)
- [HTML](https://en.wikipedia.org/wiki/HTML)
- [reStructuredText](https://en.wikipedia.org/wiki/ReStructuredText)
- [AsciiDoc](https://en.wikipedia.org/wiki/AsciiDoc)
- [Textile](https://en.wikipedia.org/wiki/Textile_(markup_language))

## External Links

- [Original Markdown specification](https://daringfireball.net/projects/markdown/)
- [CommonMark specification](https://commonmark.org/)
- [GitHub Flavored Markdown specification](https://github.github.com/gfm/)
- [Markdown Guide](https://www.markdownguide.org/)

## References

1. Gruber, John (2004). "Markdown". Daring Fireball.
2. MacFarlane, John (2014). "CommonMark Specification".
3. GitHub, Inc. (2017). "GitHub Flavored Markdown Spec".
4. Stack Overflow Developer Survey (2023). "Most Popular Markup Languages".
`;
    }

    // Generate all datasets
    async generateAll() {
        console.log('Generating comprehensive benchmark datasets...');
        
        const sizeVariants = this.generateSizeVariants();
        const featureVariants = this.generateFeatureVariants();
        const realWorldSamples = await this.generateRealWorldSamples();
        
        // Create index file
        const index = {
            generated: new Date().toISOString(),
            sizeVariants: Object.keys(sizeVariants).map(key => ({
                name: key,
                size: sizeVariants[key].size,
                complexity: sizeVariants[key].complexity
            })),
            featureVariants: Object.keys(featureVariants),
            realWorldSamples: Object.keys(realWorldSamples)
        };
        
        fs.writeFileSync(
            path.join(__dirname, 'index.json'),
            JSON.stringify(index, null, 2)
        );
        
        console.log('Dataset generation complete!');
        console.log(`Generated ${Object.keys(sizeVariants).length} size variants`);
        console.log(`Generated ${Object.keys(featureVariants).length} feature variants`);
        console.log(`Generated ${Object.keys(realWorldSamples).length} real-world samples`);
        
        return {
            sizeVariants,
            featureVariants,
            realWorldSamples,
            index
        };
    }
}

module.exports = DatasetGenerator;

// If run directly, generate all datasets
if (require.main === module) {
    const generator = new DatasetGenerator();
    generator.generateAll().catch(console.error);
}