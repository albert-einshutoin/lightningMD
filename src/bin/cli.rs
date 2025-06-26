use clap::{Parser, Subcommand};
use lightning_md::{LightningMD, HtmlRenderer, JsonRenderer, Renderer, AstNode, SandboxConfig, SecurityReport, DocumentAnalyzer, AnalysisOptions, HeadingNode, ParserOptions, HtmlToMarkdownConverter, ConversionOptions, CustomRenderer, OutputFormat, OutputFormatConfig, TemplateConfig as CustomTemplateConfig, PredefinedTemplates, RenderingResult, MdxParser, MdxOptions, JsxRuntime, ComponentNaming, MdxRenderer, MdxRenderOptions, SIMDTextProcessor, SIMDPerformanceStats, SIMDType, BufferPool, MemoryEfficiencyReport, MemoryPerformanceMetrics};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Parser)]
#[command(name = "lmd")]
#[command(about = "LightningMD - Ultra-fast Markdown to HTML converter")]
#[command(version = "0.1.0")]
#[command(long_about = r#"
LightningMD - Ultra-fast Markdown to HTML converter

A high-performance Markdown processor with advanced features:
• Multiple output formats (HTML, JSON AST)  
• Security sandboxing and XSS protection
• GitHub Flavored Markdown (GFM) support
• Document analysis and insights
• Batch processing and watch mode
• Custom templates and theming
• Configuration file support

Examples:
  lmd html -i input.md -o output.html     Convert single file
  lmd batch -i docs/ -o site/             Batch convert directory
  lmd watch -i src/ -o dist/              Watch for changes
  lmd analyze -i document.md              Analyze document
  lmd config --init                       Create config file
  lmd template -i doc.md -o page.html -t theme.html

For more information: https://github.com/user/lightningmd
"#)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert Markdown to HTML
    Html {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output HTML file (use - for stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Don't escape HTML entities
        #[arg(long)]
        no_escape: bool,
    },
    /// Convert Markdown to JSON AST
    Json {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output JSON file (use - for stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Pretty-print JSON output
        #[arg(long)]
        pretty: bool,
    },
    /// Parse Markdown and show AST (for debugging)
    Parse {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
    },
    /// Extract specific content from Markdown
    Extract {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// What to extract (headings, links, code-blocks, images)
        #[arg(short = 't', long, default_value = "headings")]
        extract_type: String,
        
        /// Optional filter (e.g., heading level, code language)
        #[arg(short, long)]
        filter: Option<String>,
        
        /// Output format (text, json)
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Show document statistics
    Stats {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output format (json, text)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    /// Benchmark conversion performance
    Bench {
        /// Input Markdown file
        #[arg(short, long)]
        input: PathBuf,
        
        /// Number of iterations
        #[arg(short = 'n', long, default_value = "100")]
        iterations: usize,
        
        /// Output format to benchmark (html or json)
        #[arg(short, long, default_value = "html")]
        format: String,
        
        /// Include SIMD performance comparison
        #[arg(long)]
        simd_comparison: bool,
        
        /// Force fallback implementation (disable SIMD)
        #[arg(long)]
        no_simd: bool,
        
        /// Show detailed performance stats
        #[arg(long)]
        detailed_stats: bool,
        
        /// Include memory efficiency analysis
        #[arg(long)]
        memory_analysis: bool,
    },
    /// Convert with maximum security (sandboxed mode)
    Secure {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output HTML file (use - for stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Allowed domains (comma-separated)
        #[arg(long, value_delimiter = ',')]
        allowed_domains: Vec<String>,
        
        /// Allowed protocols (comma-separated)
        #[arg(long, value_delimiter = ',', default_values = ["https"])]
        allowed_protocols: Vec<String>,
        
        /// Block patterns (comma-separated regex patterns)
        #[arg(long, value_delimiter = ',')]
        block_patterns: Vec<String>,
        
        /// Maximum nesting depth
        #[arg(long, default_value = "5")]
        max_depth: usize,
        
        /// Generate security report
        #[arg(long)]
        security_report: bool,
        
        /// Strip all HTML
        #[arg(long)]
        strip_html: bool,
    },
    /// Comprehensive document analysis
    Analyze {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output format (json, text)
        #[arg(short, long, default_value = "text")]
        format: String,
        
        /// Include metrics analysis
        #[arg(long, default_value = "true")]
        metrics: bool,
        
        /// Include structure analysis
        #[arg(long, default_value = "true")]
        structure: bool,
        
        /// Include content extraction
        #[arg(long, default_value = "true")]
        content: bool,
        
        /// Include insights generation
        #[arg(long, default_value = "true")]
        insights: bool,
        
        /// Generate anchor links for headings
        #[arg(long, default_value = "true")]
        generate_anchors: bool,
        
        /// Estimate reading time
        #[arg(long, default_value = "true")]
        reading_time: bool,
        
        /// Analyze accessibility
        #[arg(long, default_value = "true")]
        accessibility: bool,
    },
    /// Batch process multiple files
    Batch {
        /// Input directory or glob pattern
        #[arg(short, long)]
        input: String,
        
        /// Output directory
        #[arg(short, long)]
        output: PathBuf,
        
        /// File extension for output files
        #[arg(short, long, default_value = "html")]
        extension: String,
        
        /// Preserve directory structure
        #[arg(long)]
        preserve_structure: bool,
        
        /// Overwrite existing files
        #[arg(long)]
        force: bool,
        
        /// Show detailed progress
        #[arg(long)]
        verbose: bool,
        
        /// Configuration preset (blog, docs, github)
        #[arg(long)]
        preset: Option<String>,
        
        /// Maximum parallel jobs
        #[arg(long, default_value = "4")]
        jobs: usize,
    },
    /// Watch files for changes and auto-convert
    Watch {
        /// Input directory to watch
        #[arg(short, long)]
        input: PathBuf,
        
        /// Output directory
        #[arg(short, long)]
        output: PathBuf,
        
        /// File extension for output files
        #[arg(short, long, default_value = "html")]
        extension: String,
        
        /// Configuration preset (blog, docs, github)
        #[arg(long)]
        preset: Option<String>,
        
        /// Ignore patterns (comma-separated)
        #[arg(long, value_delimiter = ',')]
        ignore: Vec<String>,
        
        /// Process existing files on startup
        #[arg(long)]
        initial_build: bool,
    },
    /// Generate or validate configuration file
    Config {
        /// Initialize configuration file
        #[arg(long)]
        init: bool,
        
        /// Validate configuration file
        #[arg(long)]
        validate: bool,
        
        /// Configuration file path
        #[arg(short, long, default_value = "lightningmd.toml")]
        file: PathBuf,
        
        /// Show current configuration
        #[arg(long)]
        show: bool,
    },
    /// Generate HTML with custom template
    Template {
        /// Input Markdown file
        #[arg(short, long)]
        input: PathBuf,
        
        /// Output HTML file
        #[arg(short, long)]
        output: PathBuf,
        
        /// HTML template file
        #[arg(short, long)]
        template: PathBuf,
        
        /// Template variables (key=value pairs)
        #[arg(long, value_delimiter = ',')]
        vars: Vec<String>,
        
        /// Configuration preset
        #[arg(long)]
        preset: Option<String>,
    },
    /// Convert HTML back to Markdown
    HtmlToMd {
        /// Input HTML file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output Markdown file (use - for stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Preserve formatting where possible
        #[arg(long)]
        preserve_formatting: bool,
        
        /// Convert tables to Markdown
        #[arg(long, default_value = "true")]
        convert_tables: bool,
        
        /// Maximum line length for wrapping
        #[arg(long)]
        max_line_length: Option<usize>,
        
        /// Preserve HTML blocks that can't be converted
        #[arg(long)]
        preserve_html: bool,
    },
    /// Editor integration and bidirectional conversion testing
    Editor {
        /// Input Markdown file
        #[arg(short, long)]
        input: PathBuf,
        
        /// Test HTML content file
        #[arg(long)]
        html_input: Option<PathBuf>,
        
        /// Show conversion accuracy
        #[arg(long)]
        test_accuracy: bool,
        
        /// Show diff between original and roundtrip
        #[arg(long)]
        show_diff: bool,
        
        /// Output format (markdown, html, both)
        #[arg(short, long, default_value = "both")]
        format: String,
    },
    /// Custom format rendering with templates
    Render {
        /// Input Markdown file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output file (use - for stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Output format (html, pdf, epub, latex, docx, text, xml)
        #[arg(short, long, default_value = "html")]
        format: String,
        
        /// Template file or predefined template (blog, docs, latex)
        #[arg(short, long)]
        template: Option<String>,
        
        /// Template variables (key=value format)
        #[arg(long, value_parser = parse_template_var)]
        var: Vec<(String, String)>,
        
        /// Enable syntax highlighting
        #[arg(long)]
        syntax_highlight: bool,
        
        /// Enable math rendering
        #[arg(long)]
        math: bool,
        
        /// Enable diagram rendering
        #[arg(long)]
        diagrams: bool,
        
        /// Generate table of contents
        #[arg(long)]
        toc: bool,
        
        /// Process footnotes
        #[arg(long)]
        footnotes: bool,
        
        /// Include CSS file
        #[arg(long)]
        css: Option<PathBuf>,
        
        /// Include JavaScript file
        #[arg(long)]
        js: Option<PathBuf>,
        
        /// Minify output
        #[arg(long)]
        minify: bool,
        
        /// Pretty print output
        #[arg(long)]
        pretty: bool,
        
        /// Output directory for additional files
        #[arg(long)]
        assets_dir: Option<PathBuf>,
    },
    /// MDX processing with React component support
    Mdx {
        /// Input MDX file (use - for stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
        
        /// Output file (use - for stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Output format (js, ts, react, html, json)
        #[arg(short, long, default_value = "js")]
        format: String,
        
        /// JSX runtime (react, preact, vue, solid)
        #[arg(long, default_value = "react")]
        runtime: String,
        
        /// Generate TypeScript output
        #[arg(long)]
        typescript: bool,
        
        /// Include import statements
        #[arg(long, default_value = "true")]
        include_imports: bool,
        
        /// Include export statements
        #[arg(long, default_value = "true")]
        include_exports: bool,
        
        /// Pretty print output
        #[arg(long)]
        pretty: bool,
        
        /// Development mode (includes extra debugging)
        #[arg(long)]
        development: bool,
        
        /// Component wrapper (none, fragment, div, custom)
        #[arg(long, default_value = "fragment")]
        wrapper: String,
        
        /// Strict JSX validation
        #[arg(long)]
        strict: bool,
        
        /// Show MDX analysis
        #[arg(long)]
        analyze: bool,
    },
}

/// Configuration file structure
#[derive(Serialize, Deserialize, Debug, Clone)]
struct LightningConfig {
    /// Parser options
    pub parser: ParserOptions,
    
    /// Output settings
    pub output: OutputConfig,
    
    /// Template settings
    pub template: Option<TemplateConfig>,
    
    /// Watch mode settings
    pub watch: Option<WatchConfig>,
    
    /// Batch processing settings
    pub batch: Option<BatchConfig>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct OutputConfig {
    /// Default output extension
    pub extension: String,
    
    /// Preserve directory structure
    pub preserve_structure: bool,
    
    /// Overwrite existing files
    pub force: bool,
    
    /// HTML template path
    pub template_path: Option<PathBuf>,
    
    /// Template variables
    pub template_vars: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct TemplateConfig {
    /// Default template file
    pub default_template: PathBuf,
    
    /// Template variables
    pub variables: HashMap<String, String>,
    
    /// Include CSS in template
    pub include_css: bool,
    
    /// Include JavaScript in template
    pub include_js: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct WatchConfig {
    /// Ignore patterns
    pub ignore_patterns: Vec<String>,
    
    /// Process existing files on startup
    pub initial_build: bool,
    
    /// Debounce delay in milliseconds
    pub debounce_ms: u64,
    
    /// Enable live reload
    pub live_reload: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct BatchConfig {
    /// Maximum parallel jobs
    pub max_jobs: usize,
    
    /// Show progress
    pub show_progress: bool,
    
    /// Continue on error
    pub continue_on_error: bool,
    
    /// Input patterns
    pub input_patterns: Vec<String>,
    
    /// Exclude patterns
    pub exclude_patterns: Vec<String>,
}

/// Batch processing result
#[derive(Debug)]
struct BatchResult {
    pub processed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub total_time: std::time::Duration,
    pub errors: Vec<(PathBuf, String)>,
}

#[derive(Serialize, Debug)]
struct DocumentStats {
    char_count: usize,
    word_count: usize,
    line_count: usize,
    paragraph_count: usize,
    heading_count: usize,
    h1_count: usize,
    h2_count: usize,
    h3_count: usize,
    h4_count: usize,
    h5_count: usize,
    h6_count: usize,
    link_count: usize,
    image_count: usize,
    code_block_count: usize,
    list_count: usize,
    table_count: usize,
    reading_time_minutes: usize,
}

fn collect_stats(ast: &AstNode, markdown: &str) -> DocumentStats {
    let mut stats = DocumentStats {
        char_count: markdown.chars().count(),
        word_count: markdown.split_whitespace().count(),
        line_count: markdown.lines().count(),
        paragraph_count: 0,
        heading_count: 0,
        h1_count: 0,
        h2_count: 0,
        h3_count: 0,
        h4_count: 0,
        h5_count: 0,
        h6_count: 0,
        link_count: 0,
        image_count: 0,
        code_block_count: 0,
        list_count: 0,
        table_count: 0,
        reading_time_minutes: 0,
    };
    
    traverse_ast(&mut stats, ast);
    
    // Estimate reading time (average 200 words per minute)
    stats.reading_time_minutes = (stats.word_count + 199) / 200;
    
    stats
}

fn extract_content(ast: &AstNode, extract_type: &str, filter: Option<&str>) -> Vec<String> {
    let mut results = Vec::new();
    extract_from_node(&mut results, ast, extract_type, filter);
    results
}

fn extract_from_node(results: &mut Vec<String>, node: &AstNode, extract_type: &str, filter: Option<&str>) {
    match (extract_type, node) {
        ("headings", AstNode::Heading { level, children, .. }) => {
            if let Some(filter_level) = filter {
                if let Ok(target_level) = filter_level.parse::<u8>() {
                    if *level != target_level {
                        return;
                    }
                }
            }
            let text = extract_text_from_children(children);
            results.push(format!("{} {}", "#".repeat(*level as usize), text));
        }
        ("links", AstNode::Link { url, title, children }) => {
            let text = extract_text_from_children(children);
            if let Some(title) = title {
                results.push(format!("[{}]({} \"{}\")", text, url, title));
            } else {
                results.push(format!("[{}]({})", text, url));
            }
        }
        ("images", AstNode::Image { url, alt, title }) => {
            if let Some(title) = title {
                results.push(format!("![{}]({} \"{}\")", alt, url, title));
            } else {
                results.push(format!("![{}]({})", alt, url));
            }
        }
        ("code-blocks", AstNode::CodeBlock { language, content }) => {
            if let Some(filter_lang) = filter {
                if let Some(lang) = language {
                    if lang != filter_lang {
                        return;
                    }
                } else if !filter_lang.is_empty() {
                    return;
                }
            }
            if let Some(lang) = language {
                results.push(format!("```{}\n{}\n```", lang, content));
            } else {
                results.push(format!("```\n{}\n```", content));
            }
        }
        _ => {}
    }
    
    // Recursively search children
    match node {
        AstNode::Document { children } |
        AstNode::Heading { children, .. } |
        AstNode::Paragraph { children } |
        AstNode::Strong { children } |
        AstNode::Emphasis { children } |
        AstNode::Link { children, .. } |
        AstNode::List { children, .. } |
        AstNode::ListItem { children } |
        AstNode::BlockQuote { children } |
        AstNode::Table { children, .. } |
        AstNode::TableHead { children } |
        AstNode::TableRow { children } |
        AstNode::TableCell { children } => {
            for child in children {
                extract_from_node(results, child, extract_type, filter);
            }
        }
        _ => {}
    }
}

fn extract_text_from_children(children: &[AstNode]) -> String {
    let mut text = String::new();
    for child in children {
        match child {
            AstNode::Text { content } => text.push_str(content),
            AstNode::Code { content } => text.push_str(content),
            AstNode::Strong { children } | AstNode::Emphasis { children } => {
                text.push_str(&extract_text_from_children(children));
            }
            _ => {}
        }
    }
    text
}

fn traverse_ast(stats: &mut DocumentStats, node: &AstNode) {
    match node {
        AstNode::Document { children } => {
            for child in children {
                traverse_ast(stats, child);
            }
        }
        AstNode::Heading { level, children, .. } => {
            stats.heading_count += 1;
            match level {
                1 => stats.h1_count += 1,
                2 => stats.h2_count += 1,
                3 => stats.h3_count += 1,
                4 => stats.h4_count += 1,
                5 => stats.h5_count += 1,
                6 => stats.h6_count += 1,
                _ => {}
            }
            for child in children {
                traverse_ast(stats, child);
            }
        }
        AstNode::Paragraph { children } => {
            stats.paragraph_count += 1;
            for child in children {
                traverse_ast(stats, child);
            }
        }
        AstNode::Link { children, .. } => {
            stats.link_count += 1;
            for child in children {
                traverse_ast(stats, child);
            }
        }
        AstNode::Image { .. } => {
            stats.image_count += 1;
        }
        AstNode::CodeBlock { .. } => {
            stats.code_block_count += 1;
        }
        AstNode::List { children, .. } => {
            stats.list_count += 1;
            for child in children {
                traverse_ast(stats, child);
            }
        }
        AstNode::Table { children, .. } => {
            stats.table_count += 1;
            for child in children {
                traverse_ast(stats, child);
            }
        }
        // Recursively traverse other node types with children
        AstNode::Strong { children } | AstNode::Emphasis { children } |
        AstNode::ListItem { children } | AstNode::BlockQuote { children } |
        AstNode::TableHead { children } | AstNode::TableRow { children } |
        AstNode::TableCell { children } => {
            for child in children {
                traverse_ast(stats, child);
            }
        }
        // Leaf nodes - no traversal needed
        _ => {}
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Html { input, output, no_escape } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            
            // Use streaming renderer for better performance
            let html = if no_escape {
                // For no-escape mode, use AST-based rendering with custom renderer
                let ast = lmd.parse(&markdown)?;
                let renderer = HtmlRenderer::new().with_html_escaping(false);
                renderer.render(&ast)?
            } else {
                // Use fast streaming renderer
                lmd.to_html(&markdown)?
            };
            
            write_output(output.as_deref(), &html)?;
        }
        
        Commands::Json { input, output, pretty } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            
            let renderer = JsonRenderer::new().with_pretty_printing(pretty);
            let json = renderer.render(&ast)?;
            
            write_output(output.as_deref(), &json)?;
        }
        
        Commands::Extract { input, extract_type, filter, format } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            
            let extracted = extract_content(&ast, &extract_type, filter.as_deref());
            
            match format.as_str() {
                "json" => {
                    let json = serde_json::to_string_pretty(&extracted)?;
                    println!("{}", json);
                }
                _ => {
                    for item in extracted {
                        println!("{}", item);
                    }
                }
            }
        }
        
        Commands::Parse { input } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            
            println!("{:#?}", ast);
        }
        
        Commands::Stats { input, format } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            
            // Collect statistics
            let stats = collect_stats(&ast, &markdown);
            
            match format.as_str() {
                "json" => {
                    let json = serde_json::to_string_pretty(&stats)?;
                    println!("{}", json);
                }
                "text" | _ => {
                    println!("📊 Document Statistics");
                    println!("─────────────────────");
                    println!("Characters: {}", stats.char_count);
                    println!("Words: {}", stats.word_count);
                    println!("Lines: {}", stats.line_count);
                    println!("Paragraphs: {}", stats.paragraph_count);
                    println!("Headings: {}", stats.heading_count);
                    println!("  H1: {}, H2: {}, H3: {}, H4: {}, H5: {}, H6: {}", 
                        stats.h1_count, stats.h2_count, stats.h3_count, 
                        stats.h4_count, stats.h5_count, stats.h6_count);
                    println!("Links: {}", stats.link_count);
                    println!("Images: {}", stats.image_count);
                    println!("Code blocks: {}", stats.code_block_count);
                    println!("Lists: {}", stats.list_count);
                    println!("Tables: {}", stats.table_count);
                    println!("Estimated reading time: {} min", stats.reading_time_minutes);
                }
            }
        }
        
        Commands::Bench { input, iterations, format, simd_comparison, no_simd, detailed_stats, memory_analysis } => {
            let markdown = fs::read_to_string(&input)?;
            
            println!("🚀 LightningMD Performance Benchmark");
            println!("=====================================");
            println!("Input file: {}", input.display());
            println!("Input size: {} bytes ({:.2} KB)", markdown.len(), markdown.len() as f64 / 1024.0);
            println!("Iterations: {}", iterations);
            println!("Format: {}", format);
            
            if simd_comparison {
                println!("\n🔬 SIMD vs Fallback Comparison");
                println!("-------------------------------");
                
                // SIMD版ベンチマーク
                let simd_renderer = HtmlRenderer::new().with_simd(true);
                let fallback_renderer = HtmlRenderer::new().with_simd(false);
                
                println!("\n⚡ SIMD-optimized benchmark:");
                let simd_stats = run_benchmark_with_renderer(&markdown, &simd_renderer, *iterations, &format, true)?;
                
                println!("\n🐌 Fallback benchmark:");
                let fallback_stats = run_benchmark_with_renderer(&markdown, &fallback_renderer, *iterations, &format, false)?;
                
                // 比較結果
                let speedup = simd_stats.throughput / fallback_stats.throughput;
                println!("\n📊 Performance Comparison:");
                println!("  SIMD speedup: {:.2}x faster", speedup);
                println!("  Performance gain: {:.1}%", (speedup - 1.0) * 100.0);
                
                if detailed_stats {
                    println!("\n📈 Detailed Statistics:");
                    print_detailed_simd_stats(&simd_stats, &fallback_stats);
                }
            } else {
                // 通常のベンチマーク
                let use_simd = !no_simd;
                let lmd = LightningMD::new();
                
                println!("\n⏱️  Running benchmark...");
                if *no_simd {
                    println!("  (SIMD disabled - using fallback implementation)");
                }
                
                let start = std::time::Instant::now();
                
                match format.as_str() {
                    "html" => {
                        let renderer = if use_simd {
                            HtmlRenderer::new().with_simd(true)
                        } else {
                            HtmlRenderer::new().with_simd(false)
                        };
                        
                        for _ in 0..*iterations {
                            let ast = lmd.parse(&markdown)?;
                            let _result = renderer.render(&ast)?;
                        }
                    }
                    "json" => {
                        for _ in 0..*iterations {
                            let _result = lmd.to_json(&markdown)?;
                        }
                    }
                    "simd" => {
                        // 純粋なSIMDテキスト処理ベンチマーク
                        let processor = if use_simd {
                            SIMDTextProcessor::new()
                        } else {
                            SIMDTextProcessor::with_fallback()
                        };
                        
                        for _ in 0..*iterations {
                            let _result = processor.escape_html(&markdown);
                        }
                    }
                    _ => {
                        eprintln!("Error: Invalid format '{}'. Use 'html', 'json', or 'simd'", format);
                        std::process::exit(1);
                    }
                }
                
                let duration = start.elapsed();
                let stats = BenchmarkStats::calculate(&markdown, *iterations, duration, use_simd);
                
                print_benchmark_results(&stats);
                
                if detailed_stats {
                    print_detailed_stats(&stats);
                }
                
                if *memory_analysis {
                    println!("\n🧠 Memory Efficiency Analysis:");
                    let memory_report = lmd.generate_memory_efficiency_report();
                    println!("{}", memory_report.format_report());
                }
            }
        }
        
        Commands::Secure { 
            input, 
            output, 
            allowed_domains, 
            allowed_protocols, 
            block_patterns, 
            max_depth, 
            security_report, 
            strip_html 
        } => {
            let markdown = read_input(input.as_deref())?;
            
            // Create custom sandbox configuration
            let mut sandbox_config = SandboxConfig::strict();
            
            // Override with command line options
            if !allowed_domains.is_empty() {
                sandbox_config.allowed_domains = allowed_domains.into_iter().collect();
            }
            
            if !allowed_protocols.is_empty() {
                sandbox_config.allowed_protocols = allowed_protocols.into_iter().collect();
            }
            
            if !block_patterns.is_empty() {
                sandbox_config.blocked_patterns = block_patterns;
            }
            
            sandbox_config.max_nesting_depth = max_depth;
            sandbox_config.strip_html = strip_html;
            
            // Create LightningMD instance
            let lmd = LightningMD::new();
            
            // Process with sandbox
            let (html, report) = lmd.to_html_with_sandbox(&markdown, sandbox_config)?;
            
            // Output HTML
            write_output(output.as_deref(), &html)?;
            
            // Show security report if requested
            if security_report {
                eprintln!("\n🔒 Security Report");
                eprintln!("━━━━━━━━━━━━━━━━━");
                eprintln!("Total violations: {}", report.total_violations);
                
                if !report.violations_by_type.is_empty() {
                    eprintln!("\nViolations by type:");
                    for (violation_type, count) in &report.violations_by_type {
                        eprintln!("  {}: {}", violation_type, count);
                    }
                }
                
                if !report.blocked_urls.is_empty() {
                    eprintln!("\nBlocked URLs:");
                    for url in &report.blocked_urls {
                        eprintln!("  - {}", url);
                    }
                }
                
                if !report.blocked_patterns.is_empty() {
                    eprintln!("\nBlocked patterns:");
                    for pattern in &report.blocked_patterns {
                        eprintln!("  - {}", pattern);
                    }
                }
                
                if !report.recommendations.is_empty() {
                    eprintln!("\nRecommendations:");
                    for rec in &report.recommendations {
                        eprintln!("  • {}", rec);
                    }
                }
                
                if report.total_violations == 0 {
                    eprintln!("✅ No security violations detected!");
                } else {
                    eprintln!("\n⚠️  {} security issue(s) found and blocked", report.total_violations);
                }
            }
        }
        
        Commands::Analyze { 
            input, 
            format, 
            metrics, 
            structure, 
            content, 
            insights, 
            generate_anchors, 
            reading_time, 
            accessibility 
        } => {
            let markdown = read_input(input.as_deref())?;
            
            // Create analysis options
            let options = AnalysisOptions {
                include_metrics: metrics,
                include_structure: structure,
                include_content: content,
                include_insights: insights,
                generate_anchors,
                estimate_reading_time: reading_time,
                analyze_accessibility: accessibility,
            };
            
            // Create analyzer and perform analysis
            let analyzer = DocumentAnalyzer::with_options(options);
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            let analysis = analyzer.analyze(&ast, &markdown)?;
            
            match format.as_str() {
                "json" => {
                    let json = serde_json::to_string_pretty(&analysis)?;
                    println!("{}", json);
                }
                "text" | _ => {
                    println!("📊 Document Analysis Report");
                    println!("═══════════════════════════");
                    
                    if options.include_metrics {
                        println!("\n📈 Metrics:");
                        println!("  Characters: {}", analysis.metrics.char_count);
                        println!("  Words: {}", analysis.metrics.word_count);
                        println!("  Lines: {}", analysis.metrics.line_count);
                        println!("  Paragraphs: {}", analysis.metrics.paragraph_count);
                        println!("  Headings: {}", analysis.metrics.heading_count);
                        println!("  Links: {}", analysis.metrics.link_count);
                        println!("  Images: {}", analysis.metrics.image_count);
                        println!("  Code blocks: {}", analysis.metrics.code_block_count);
                        println!("  Lists: {}", analysis.metrics.list_count);
                        println!("  Tables: {}", analysis.metrics.table_count);
                        println!("  Reading time: {} min", analysis.metrics.reading_time_minutes);
                        println!("  Complexity score: {:.1}/10", analysis.metrics.complexity_score);
                    }
                    
                    if options.include_structure {
                        println!("\n🏗️ Structure:");
                        println!("  Max heading depth: {}", analysis.structure.max_heading_depth);
                        println!("  Sections: {}", analysis.structure.sections.len());
                        println!("  TOC entries: {}", analysis.structure.table_of_contents.len());
                        
                        if !analysis.structure.heading_hierarchy.is_empty() {
                            println!("  Heading hierarchy:");
                            print_heading_hierarchy(&analysis.structure.heading_hierarchy, 4);
                        }
                    }
                    
                    if options.include_content {
                        println!("\n📋 Content Summary:");
                        println!("  Headings: {}", analysis.content.headings.len());
                        println!("  Links: {}", analysis.content.links.len());
                        println!("  Images: {}", analysis.content.images.len());
                        println!("  Code blocks: {}", analysis.content.code_blocks.len());
                        println!("  Tables: {}", analysis.content.tables.len());
                        println!("  Quotes: {}", analysis.content.quotes.len());
                        println!("  Lists: {}", analysis.content.lists.len());
                    }
                    
                    if options.include_insights {
                        println!("\n🔍 Insights:");
                        
                        if !analysis.insights.language_distribution.is_empty() {
                            println!("  Code languages:");
                            for (lang, count) in &analysis.insights.language_distribution {
                                println!("    {}: {} block(s)", lang, count);
                            }
                        }
                        
                        if !analysis.insights.link_domains.is_empty() {
                            println!("  Link domains:");
                            for (domain, count) in &analysis.insights.link_domains {
                                println!("    {}: {} link(s)", domain, count);
                            }
                        }
                        
                        println!("  Writing style:");
                        println!("    Avg sentence length: {:.1} words", analysis.insights.writing_style.avg_sentence_length);
                        println!("    Avg paragraph length: {:.1} words", analysis.insights.writing_style.avg_paragraph_length);
                        
                        println!("  Content balance:");
                        println!("    Text: {:.1}%", analysis.insights.writing_style.content_balance.text_percentage);
                        println!("    Code: {:.1}%", analysis.insights.writing_style.content_balance.code_percentage);
                        println!("    Media: {:.1}%", analysis.insights.writing_style.content_balance.media_percentage);
                        println!("    Lists: {:.1}%", analysis.insights.writing_style.content_balance.list_percentage);
                        
                        if options.analyze_accessibility {
                            println!("  Accessibility score: {:.1}/10", analysis.insights.accessibility_score);
                            
                            if !analysis.insights.seo_recommendations.is_empty() {
                                println!("  SEO recommendations:");
                                for rec in &analysis.insights.seo_recommendations {
                                    println!("    • {}", rec);
                                }
                            }
                        }
                    }
                }
            }
        }
        
        Commands::Batch { 
            input, 
            output, 
            extension, 
            preserve_structure, 
            force, 
            verbose, 
            preset, 
            jobs 
        } => {
            let start_time = std::time::Instant::now();
            
            println!("🚀 Starting batch processing...");
            println!("Input pattern: {}", input);
            println!("Output directory: {}", output.display());
            println!("Extension: .{}", extension);
            println!("Jobs: {}", jobs);
            
            let lmd = match preset.as_deref() {
                Some("blog") => LightningMD::blog(),
                Some("docs") => LightningMD::docs(),
                Some("github") => LightningMD::github(),
                _ => LightningMD::new(),
            };
            
            let result = process_batch(
                &input,
                &output,
                &extension,
                preserve_structure,
                force,
                verbose,
                jobs,
                &lmd,
            )?;
            
            let total_time = start_time.elapsed();
            
            println!("\n📊 Batch Processing Results:");
            println!("══════════════════════════");
            println!("✅ Processed: {} files", result.processed);
            println!("❌ Failed: {} files", result.failed);
            println!("⏭️  Skipped: {} files", result.skipped);
            println!("⏱️  Total time: {:.2}s", total_time.as_secs_f64());
            
            if result.processed > 0 {
                let avg_time = total_time.as_millis() / result.processed as u128;
                println!("📈 Average time per file: {}ms", avg_time);
            }
            
            if !result.errors.is_empty() && verbose {
                println!("\n❌ Errors:");
                for (file, error) in &result.errors {
                    println!("  {}: {}", file.display(), error);
                }
            }
            
            if result.failed > 0 {
                std::process::exit(1);
            }
        }
        
        Commands::Watch { 
            input, 
            output, 
            extension, 
            preset, 
            ignore, 
            initial_build 
        } => {
            println!("👀 Starting watch mode...");
            println!("Watching: {}", input.display());
            println!("Output: {}", output.display());
            println!("Extension: .{}", extension);
            
            let lmd = match preset.as_deref() {
                Some("blog") => LightningMD::blog(),
                Some("docs") => LightningMD::docs(),
                Some("github") => LightningMD::github(),
                _ => LightningMD::new(),
            };
            
            if initial_build {
                println!("🔄 Processing existing files...");
                let batch_result = process_batch(
                    &format!("{}/**/*.md", input.display()),
                    &output,
                    &extension,
                    true,
                    true,
                    false,
                    4,
                    &lmd,
                )?;
                println!("✅ Initial build complete: {} files processed", batch_result.processed);
            }
            
            start_watch_mode(&input, &output, &extension, &lmd, &ignore)?;
        }
        
        Commands::Config { init, validate, file, show } => {
            if init {
                create_default_config(&file)?;
                println!("✅ Configuration file created: {}", file.display());
            } else if validate {
                validate_config(&file)?;
                println!("✅ Configuration file is valid");
            } else if show {
                show_config(&file)?;
            } else {
                println!("Use --init, --validate, or --show with the config command");
            }
        }
        
        Commands::Template { 
            input, 
            output, 
            template, 
            vars, 
            preset 
        } => {
            let markdown = fs::read_to_string(&input)?;
            let template_content = fs::read_to_string(&template)?;
            
            let lmd = match preset.as_deref() {
                Some("blog") => LightningMD::blog(),
                Some("docs") => LightningMD::docs(),
                Some("github") => LightningMD::github(),
                _ => LightningMD::new(),
            };
            
            // Parse template variables
            let mut template_vars = HashMap::new();
            for var in vars {
                if let Some((key, value)) = var.split_once('=') {
                    template_vars.insert(key.to_string(), value.to_string());
                }
            }
            
            let html_content = lmd.to_html(&markdown)?;
            let final_html = apply_template(&template_content, &html_content, &template_vars, &input)?;
            
            fs::write(&output, final_html)?;
            println!("✅ Template applied and saved to: {}", output.display());
        }
        
        Commands::HtmlToMd { 
            input, 
            output, 
            preserve_formatting, 
            convert_tables, 
            max_line_length, 
            preserve_html 
        } => {
            let html = read_input(input.as_deref())?;
            
            // Create conversion options
            let options = ConversionOptions {
                preserve_formatting,
                convert_tables,
                convert_links: true,
                convert_images: true,
                preserve_html_blocks: preserve_html,
                max_line_length,
                list_indent: "  ".to_string(),
                detect_code_language: true,
                preserve_attributes: false,
            };
            
            // Convert HTML to Markdown
            let converter = HtmlToMarkdownConverter::with_options(options);
            let markdown = converter.convert(&html)?;
            
            // Write output
            write_output(output.as_deref(), &markdown)?;
            
            println!("✅ HTML converted to Markdown successfully");
        }
        
        Commands::Editor { 
            input, 
            html_input, 
            test_accuracy, 
            show_diff, 
            format 
        } => {
            let original_markdown = fs::read_to_string(&input)?;
            let lmd = LightningMD::new();
            
            println!("🔧 Editor Integration Test");
            println!("═══════════════════════");
            
            // Test Markdown -> HTML conversion
            let generated_html = lmd.to_html(&original_markdown)?;
            
            if format == "html" || format == "both" {
                println!("\n📝 Generated HTML:");
                println!("{}", generated_html);
            }
            
            // Test HTML -> Markdown conversion (roundtrip)
            let converter = HtmlToMarkdownConverter::new();
            let roundtrip_markdown = converter.convert(&generated_html)?;
            
            if format == "markdown" || format == "both" {
                println!("\n🔄 Roundtrip Markdown:");
                println!("{}", roundtrip_markdown);
            }
            
            if test_accuracy {
                let accuracy = calculate_conversion_accuracy(&original_markdown, &roundtrip_markdown);
                println!("\n📊 Conversion Accuracy: {:.1}%", accuracy * 100.0);
                
                let word_preservation = calculate_word_preservation(&original_markdown, &roundtrip_markdown);
                println!("📝 Word Preservation: {:.1}%", word_preservation * 100.0);
                
                let structure_preservation = calculate_structure_preservation(&original_markdown, &roundtrip_markdown);
                println!("🏗️ Structure Preservation: {:.1}%", structure_preservation * 100.0);
            }
            
            if show_diff {
                println!("\n🔍 Differences:");
                show_content_diff(&original_markdown, &roundtrip_markdown);
            }
            
            // Test with external HTML if provided
            if let Some(html_file) = html_input {
                let external_html = fs::read_to_string(&html_file)?;
                let converted_markdown = converter.convert(&external_html)?;
                
                println!("\n🌐 External HTML Conversion:");
                println!("{}", converted_markdown);
                
                // Test bidirectional conversion
                let reconverted_html = lmd.to_html(&converted_markdown)?;
                
                println!("\n🔄 Bidirectional Test:");
                println!("Original HTML length: {} chars", external_html.len());
                println!("Converted Markdown length: {} chars", converted_markdown.len());
                println!("Reconverted HTML length: {} chars", reconverted_html.len());
                
                let bidirectional_accuracy = calculate_html_similarity(&external_html, &reconverted_html);
                println!("Bidirectional Accuracy: {:.1}%", bidirectional_accuracy * 100.0);
            }
        }
        
        Commands::Render {
            input,
            output,
            format,
            template,
            var,
            syntax_highlight,
            math,
            diagrams,
            toc,
            footnotes,
            css,
            js,
            minify,
            pretty,
            assets_dir,
        } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            
            println!("🎨 Custom Rendering");
            println!("═══════════════════");
            println!("Format: {}", format);
            if let Some(ref t) = template {
                println!("Template: {}", t);
            }
            println!("Features: {}",
                [
                    if syntax_highlight { Some("syntax") } else { None },
                    if math { Some("math") } else { None },
                    if diagrams { Some("diagrams") } else { None },
                    if toc { Some("toc") } else { None },
                    if footnotes { Some("footnotes") } else { None },
                ]
                .iter()
                .filter_map(|&x| x)
                .collect::<Vec<_>>()
                .join(", ")
            );
            
            // Create output format configuration
            let output_format = match format.as_str() {
                "html" => OutputFormat::Html,
                "pdf" => OutputFormat::Pdf,
                "epub" => OutputFormat::Epub,
                "latex" => OutputFormat::Latex,
                "docx" => OutputFormat::Docx,
                "text" => OutputFormat::Text,
                "xml" => OutputFormat::Xml,
                custom => OutputFormat::Custom(custom.to_string()),
            };
            
            // Create format configuration
            let mut format_config = match template.as_deref() {
                Some("blog") => PredefinedTemplates::blog(),
                Some("docs") => PredefinedTemplates::documentation(),
                Some("latex") => PredefinedTemplates::latex(),
                Some(template_file) => {
                    // Load custom template from file
                    let template_content = fs::read_to_string(template_file)?;
                    OutputFormatConfig {
                        format: output_format,
                        options: std::collections::HashMap::new(),
                        templates: CustomTemplateConfig {
                            document_template: template_content,
                            element_templates: std::collections::HashMap::new(),
                            partials: std::collections::HashMap::new(),
                            syntax: lightning_md::renderer::custom::TemplateSyntax::Handlebars,
                        },
                        assets: lightning_md::renderer::custom::AssetConfig {
                            base_path: "./assets".to_string(),
                            processing: lightning_md::renderer::custom::AssetProcessing::default(),
                            image_optimization: lightning_md::renderer::custom::ImageOptimization::default(),
                            bundling: lightning_md::renderer::custom::BundlingConfig::default(),
                        },
                        post_processing: lightning_md::renderer::custom::PostProcessingConfig {
                            minify,
                            validate: false,
                            pretty_print: pretty,
                            custom_processors: Vec::new(),
                        },
                    }
                }
                None => {
                    // Use default format configuration
                    OutputFormatConfig {
                        format: output_format,
                        options: std::collections::HashMap::new(),
                        templates: CustomTemplateConfig {
                            document_template: "<!DOCTYPE html>\n<html>\n<head>\n<title>{{title}}</title>\n</head>\n<body>\n{{{content}}}\n</body>\n</html>".to_string(),
                            element_templates: std::collections::HashMap::new(),
                            partials: std::collections::HashMap::new(),
                            syntax: lightning_md::renderer::custom::TemplateSyntax::Handlebars,
                        },
                        assets: lightning_md::renderer::custom::AssetConfig {
                            base_path: "./assets".to_string(),
                            processing: lightning_md::renderer::custom::AssetProcessing::default(),
                            image_optimization: lightning_md::renderer::custom::ImageOptimization::default(),
                            bundling: lightning_md::renderer::custom::BundlingConfig::default(),
                        },
                        post_processing: lightning_md::renderer::custom::PostProcessingConfig {
                            minify,
                            validate: false,
                            pretty_print: pretty,
                            custom_processors: Vec::new(),
                        },
                    }
                }
            };
            
            // Update post-processing settings
            format_config.post_processing.minify = minify;
            format_config.post_processing.pretty_print = pretty;
            
            // Create custom renderer
            let mut renderer = CustomRenderer::new(format_config);
            
            // Set template variables from command line
            for (key, value) in var {
                renderer = renderer.set_global(key, lightning_md::renderer::custom::TemplateValue::String(value));
            }
            
            // Set default variables
            renderer = renderer.set_global("title".to_string(), 
                lightning_md::renderer::custom::TemplateValue::String(
                    input.as_ref()
                        .and_then(|p| p.file_stem())
                        .and_then(|s| s.to_str())
                        .unwrap_or("Document")
                        .to_string()
                )
            );
            
            renderer = renderer.set_global("generated_at".to_string(),
                lightning_md::renderer::custom::TemplateValue::String(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs()
                        .to_string()
                )
            );
            
            // Add plugins based on enabled features
            if syntax_highlight {
                renderer = renderer.add_plugin(Box::new(lightning_md::renderer::plugins::SyntaxHighlightPlugin::new()));
            }
            
            if math {
                renderer = renderer.add_plugin(Box::new(lightning_md::renderer::plugins::MathRenderingPlugin::new()));
            }
            
            if diagrams {
                renderer = renderer.add_plugin(Box::new(lightning_md::renderer::plugins::DiagramRenderingPlugin::new()));
            }
            
            if toc {
                renderer = renderer.add_plugin(Box::new(lightning_md::renderer::plugins::TocGenerationPlugin::new()));
            }
            
            if footnotes {
                renderer = renderer.add_plugin(Box::new(lightning_md::renderer::plugins::FootnoteProcessingPlugin::new()));
            }
            
            // Load templates
            renderer.load_templates()?;
            
            // Render document
            println!("\n🔄 Rendering...");
            let result = renderer.render_with_format(&ast)?;
            
            // Write primary output
            write_output(output.as_deref(), &result.content)?;
            
            // Write additional files
            if let Some(assets_dir) = assets_dir {
                fs::create_dir_all(&assets_dir)?;
                
                for (filename, content) in result.additional_files {
                    let file_path = assets_dir.join(filename);
                    fs::write(file_path, content)?;
                }
                
                println!("📁 Additional files written to: {}", assets_dir.display());
            }
            
            // Show rendering statistics
            println!("\n📊 Rendering Statistics:");
            println!("Content length: {} chars", result.content.len());
            println!("Additional files: {}", result.additional_files.len());
            println!("Assets: {}", result.assets.len());
            println!("Warnings: {}", result.warnings.len());
            
            if !result.warnings.is_empty() {
                println!("\n⚠️  Warnings:");
                for warning in &result.warnings {
                    println!("  • {}", warning);
                }
            }
            
            // Show metadata if available
            if !result.metadata.is_empty() {
                println!("\n📋 Extracted Metadata:");
                for (key, value) in &result.metadata {
                    println!("  {}: {}", key, format_template_value(value));
                }
            }
            
            println!("\n✅ Rendering complete!");
        }
        
        Commands::Mdx {
            input,
            output,
            format,
            runtime,
            typescript,
            include_imports,
            include_exports,
            pretty,
            development,
            wrapper,
            strict,
            analyze,
        } => {
            let mdx_content = read_input(input.as_deref())?;
            
            println!("🚀 MDX Processing");
            println!("════════════════");
            println!("Format: {}", format);
            println!("Runtime: {}", runtime);
            println!("TypeScript: {}", typescript);
            println!("Development: {}", development);
            
            // Create MDX options
            let jsx_runtime = match runtime.as_str() {
                "react" => JsxRuntime::ReactAutomatic,
                "preact" => JsxRuntime::Preact,
                "vue" => JsxRuntime::Vue,
                "solid" => JsxRuntime::Solid,
                custom => JsxRuntime::Custom(custom.to_string()),
            };
            
            let mdx_options = MdxOptions {
                jsx_expressions: true,
                imports_exports: include_imports || include_exports,
                prop_spreading: true,
                strict_jsx: strict,
                component_naming: ComponentNaming::PascalCase,
                fragment_wrapper: "React.Fragment".to_string(),
                development_mode: development,
                jsx_runtime,
                jsx_pragma: None,
                jsx_fragment: None,
            };
            
            // Parse MDX document
            println!("\n📝 Parsing MDX...");
            let mdx_parser = MdxParser::with_options(mdx_options.clone());
            let mdx_document = mdx_parser.parse(&mdx_content)?;
            
            if analyze {
                println!("\n📊 MDX Analysis:");
                println!("─────────────────");
                println!("Imports: {}", mdx_document.imports.len());
                println!("Exports: {}", mdx_document.exports.len());
                println!("Components: {}", mdx_document.component_usage.len());
                println!("JSX Expressions: {}", mdx_document.mdx_metadata.jsx_expressions);
                println!("Interactive Elements: {}", mdx_document.mdx_metadata.interactive_elements.len());
                println!("Complexity Score: {:.1}", mdx_document.mdx_metadata.complexity_score);
                
                if !mdx_document.frontmatter.is_empty() {
                    println!("\n📋 Frontmatter:");
                    for (key, value) in &mdx_document.frontmatter {
                        println!("  {}: {}", key, format_frontmatter_value(value));
                    }
                }
                
                if !mdx_document.component_usage.is_empty() {
                    println!("\n🧩 Component Usage:");
                    for (component, count) in &mdx_document.component_usage {
                        println!("  {}: {} times", component, count);
                    }
                }
                
                if !mdx_document.imports.is_empty() {
                    println!("\n📥 Imports:");
                    for import in &mdx_document.imports {
                        println!("  {} from '{}'", 
                            import.default_import.as_deref()
                                .or(import.namespace_import.as_deref())
                                .unwrap_or("{ ... }"), 
                            import.source
                        );
                    }
                }
                
                if !mdx_document.exports.is_empty() {
                    println!("\n📤 Exports:");
                    for export in &mdx_document.exports {
                        match &export.export_type {
                            lightning_md::mdx::ExportType::Default => println!("  default export"),
                            lightning_md::mdx::ExportType::Named => {
                                if export.named_exports.is_empty() {
                                    println!("  {}", export.name.as_deref().unwrap_or("unknown"));
                                } else {
                                    let names: Vec<String> = export.named_exports.iter()
                                        .map(|e| e.name.clone())
                                        .collect();
                                    println!("  {{ {} }}", names.join(", "));
                                }
                            }
                            lightning_md::mdx::ExportType::ReExport => println!("  re-export"),
                        }
                    }
                }
            }
            
            // Create render options
            let output_format = match format.as_str() {
                "js" => lightning_md::mdx::renderer::OutputFormat::JavaScript,
                "ts" => lightning_md::mdx::renderer::OutputFormat::TypeScript,
                "react" => lightning_md::mdx::renderer::OutputFormat::ReactComponent,
                "html" => lightning_md::mdx::renderer::OutputFormat::StaticHtml,
                "json" => lightning_md::mdx::renderer::OutputFormat::Json,
                _ => lightning_md::mdx::renderer::OutputFormat::JavaScript,
            };
            
            let component_wrapper = match wrapper.as_str() {
                "none" => lightning_md::mdx::renderer::ComponentWrapper::None,
                "fragment" => lightning_md::mdx::renderer::ComponentWrapper::Fragment,
                "div" => lightning_md::mdx::renderer::ComponentWrapper::Div,
                custom => lightning_md::mdx::renderer::ComponentWrapper::Custom(custom.to_string()),
            };
            
            let render_options = MdxRenderOptions {
                runtime: jsx_runtime,
                include_imports,
                include_exports,
                typescript: typescript || format == "ts",
                pretty_print: pretty,
                source_maps: development,
                development,
                output_format,
                component_wrapper,
            };
            
            // Render MDX
            println!("\n🔄 Rendering MDX...");
            let mdx_renderer = MdxRenderer::with_options(render_options);
            let render_result = mdx_renderer.render_mdx(&mdx_document)?;
            
            // Write output
            write_output(output.as_deref(), &render_result.code)?;
            
            // Show statistics
            println!("\n📊 Render Statistics:");
            println!("Lines of Code: {}", render_result.metadata.lines_of_code);
            println!("Components: {}", render_result.metadata.component_count);
            println!("JSX Elements: {}", render_result.metadata.jsx_elements);
            println!("Interactive Elements: {}", render_result.metadata.interactive_elements);
            println!("Render Time: {}ms", render_result.metadata.render_time_ms);
            
            if !render_result.components.is_empty() {
                println!("\n🧩 Components Used:");
                for component in &render_result.components {
                    println!("  • {}", component);
                }
            }
            
            if development && !render_result.imports.is_empty() {
                println!("\n📥 Generated Imports:");
                for import in &render_result.imports {
                    println!("  {}", import);
                }
            }
            
            println!("\n✅ MDX processing complete!");
        }
    }

    Ok(())
}

fn read_input(input: Option<&std::path::Path>) -> Result<String, Box<dyn std::error::Error>> {
    match input {
        Some(path) if path.to_str() == Some("-") => {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer)?;
            Ok(buffer)
        }
        Some(path) => {
            Ok(fs::read_to_string(path)?)
        }
        None => {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer)?;
            Ok(buffer)
        }
    }
}

fn write_output(output: Option<&std::path::Path>, content: &str) -> Result<(), Box<dyn std::error::Error>> {
    match output {
        Some(path) if path.to_str() == Some("-") => {
            print!("{}", content);
            io::stdout().flush()?;
        }
        Some(path) => {
            fs::write(path, content)?;
        }
        None => {
            print!("{}", content);
            io::stdout().flush()?;
        }
    }
    Ok(())
}

fn print_heading_hierarchy(nodes: &[HeadingNode], indent: usize) {
    for node in nodes {
        println!("{}{} {}", " ".repeat(indent), "#".repeat(node.heading.level as usize), node.heading.text);
        if !node.children.is_empty() {
            print_heading_hierarchy(&node.children, indent + 2);
        }
    }
}

/// Process multiple files in batch
fn process_batch(
    input_pattern: &str,
    output_dir: &Path,
    extension: &str,
    preserve_structure: bool,
    force: bool,
    verbose: bool,
    _max_jobs: usize,
    lmd: &LightningMD,
) -> Result<BatchResult, Box<dyn std::error::Error>> {
    let mut result = BatchResult {
        processed: 0,
        failed: 0,
        skipped: 0,
        total_time: std::time::Duration::new(0, 0),
        errors: Vec::new(),
    };
    
    // Create output directory if it doesn't exist
    fs::create_dir_all(output_dir)?;
    
    // Find all matching files
    let files = find_markdown_files(input_pattern)?;
    
    if verbose {
        println!("Found {} markdown files to process", files.len());
    }
    
    for input_file in files {
        if verbose {
            println!("Processing: {}", input_file.display());
        }
        
        let start_time = std::time::Instant::now();
        
        match process_single_file(&input_file, output_dir, extension, preserve_structure, force, lmd) {
            Ok(output_file) => {
                result.processed += 1;
                if verbose {
                    let duration = start_time.elapsed();
                    println!("  ✅ -> {} ({:.2}ms)", output_file.display(), duration.as_millis());
                }
            }
            Err(e) => {
                result.failed += 1;
                result.errors.push((input_file.clone(), e.to_string()));
                if verbose {
                    println!("  ❌ Error: {}", e);
                }
            }
        }
    }
    
    Ok(result)
}

/// Find markdown files matching the pattern
fn find_markdown_files(pattern: &str) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut files = Vec::new();
    
    // Simple implementation - in a real scenario, you'd use a proper glob library
    let path = Path::new(pattern);
    
    if path.is_file() && path.extension().map_or(false, |ext| ext == "md") {
        files.push(path.to_path_buf());
    } else if path.is_dir() {
        walk_directory(path, &mut files)?;
    } else {
        // Try to interpret as a glob pattern
        if pattern.contains("**") || pattern.contains("*") {
            // Simple glob implementation
            let base_dir = pattern.split("**").next().unwrap_or(".");
            let base_path = Path::new(base_dir);
            if base_path.is_dir() {
                walk_directory(base_path, &mut files)?;
            }
        }
    }
    
    Ok(files)
}

/// Recursively walk directory to find markdown files
fn walk_directory(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_dir() {
                walk_directory(&path, files)?;
            } else if path.extension().map_or(false, |ext| ext == "md") {
                files.push(path);
            }
        }
    }
    Ok(())
}

/// Process a single file
fn process_single_file(
    input_file: &Path,
    output_dir: &Path,
    extension: &str,
    preserve_structure: bool,
    force: bool,
    lmd: &LightningMD,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let markdown = fs::read_to_string(input_file)?;
    
    // Determine output file path
    let output_file = if preserve_structure {
        // Preserve directory structure
        let relative_path = input_file.strip_prefix(".")
            .unwrap_or(input_file)
            .with_extension(extension);
        output_dir.join(relative_path)
    } else {
        // Flatten to output directory
        let filename = input_file.file_stem()
            .ok_or("Invalid filename")?
            .to_string_lossy();
        output_dir.join(format!("{}.{}", filename, extension))
    };
    
    // Create parent directory if needed
    if let Some(parent) = output_file.parent() {
        fs::create_dir_all(parent)?;
    }
    
    // Check if we should skip existing files
    if output_file.exists() && !force {
        // Check if input is newer than output
        let input_modified = input_file.metadata()?.modified()?;
        let output_modified = output_file.metadata()?.modified()?;
        
        if input_modified <= output_modified {
            return Ok(output_file); // Skip, output is up to date
        }
    }
    
    // Convert markdown to HTML
    let html = lmd.to_html(&markdown)?;
    
    // Write output file
    fs::write(&output_file, html)?;
    
    Ok(output_file)
}

/// Start watch mode
fn start_watch_mode(
    input_dir: &Path,
    output_dir: &Path,
    extension: &str,
    lmd: &LightningMD,
    _ignore_patterns: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    println!("👀 Watching for changes... (Press Ctrl+C to stop)");
    
    // Simple polling implementation (in production, use a proper file watcher)
    let mut last_check = SystemTime::now();
    let mut file_timestamps: HashMap<PathBuf, SystemTime> = HashMap::new();
    
    // Initialize file timestamps
    let files = find_markdown_files(&format!("{}/**/*.md", input_dir.display()))?;
    for file in &files {
        if let Ok(metadata) = file.metadata() {
            if let Ok(modified) = metadata.modified() {
                file_timestamps.insert(file.clone(), modified);
            }
        }
    }
    
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1000));
        
        let current_time = SystemTime::now();
        let files = find_markdown_files(&format!("{}/**/*.md", input_dir.display()))?;
        
        for file in files {
            if let Ok(metadata) = file.metadata() {
                if let Ok(modified) = metadata.modified() {
                    let needs_update = file_timestamps
                        .get(&file)
                        .map_or(true, |&last_modified| modified > last_modified);
                    
                    if needs_update && modified > last_check {
                        println!("🔄 File changed: {}", file.display());
                        
                        match process_single_file(&file, output_dir, extension, true, true, lmd) {
                            Ok(output_file) => {
                                println!("  ✅ Updated: {}", output_file.display());
                            }
                            Err(e) => {
                                println!("  ❌ Error: {}", e);
                            }
                        }
                        
                        file_timestamps.insert(file, modified);
                    }
                }
            }
        }
        
        last_check = current_time;
    }
}

/// Create default configuration file
fn create_default_config(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let config_content = r#"# LightningMD Configuration File
# This file contains settings for the LightningMD CLI tool

[parser]
# Parser options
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
issue_references = false
math = false
highlight = true
linkify = true

[output]
# Output settings
extension = "html"
preserve_structure = true
force = false
template_path = "examples/template.html"

[template]
# Template configuration
default_template = "examples/template.html"
include_css = true
include_js = false

[watch]
# Watch mode settings
ignore_patterns = [
    "node_modules/**",
    ".git/**", 
    "target/**",
    "*.tmp"
]
initial_build = true
debounce_ms = 500
live_reload = false

[batch]
# Batch processing settings
max_jobs = 4
show_progress = true
continue_on_error = false
input_patterns = ["**/*.md"]
exclude_patterns = ["node_modules/**/*.md"]
"#;
    
    fs::write(config_path, config_content)?;
    
    Ok(())
}

/// Validate configuration file
fn validate_config(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string(config_path)?;
    
    // Simple validation - check if file has basic structure
    if content.contains("[parser]") && content.contains("[output]") {
        println!("Configuration file structure looks valid");
    } else {
        return Err("Invalid configuration file structure".into());
    }
    
    Ok(())
}

/// Show current configuration
fn show_config(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if config_path.exists() {
        let content = fs::read_to_string(config_path)?;
        
        println!("📋 Current Configuration:");
        println!("═══════════════════════");
        println!("{}", content);
    } else {
        println!("⚠️  Configuration file not found: {}", config_path.display());
        println!("Use 'lmd config --init' to create a default configuration");
    }
    
    Ok(())
}

/// Apply template to HTML content
fn apply_template(
    template: &str,
    content: &str,
    vars: &HashMap<String, String>,
    input_file: &Path,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut result = template.to_string();
    
    // Replace content placeholder
    result = result.replace("{{content}}", content);
    
    // Replace common variables
    if let Some(file_name) = input_file.file_stem() {
        result = result.replace("{{title}}", &file_name.to_string_lossy());
    }
    
    if let Some(file_path) = input_file.to_str() {
        result = result.replace("{{file_path}}", file_path);
    }
    
    // Get current timestamp
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs();
    result = result.replace("{{timestamp}}", &now.to_string());
    
    // Replace custom variables
    for (key, value) in vars {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }
    
    Ok(result)
}

/// Calculate conversion accuracy between two markdown texts
fn calculate_conversion_accuracy(original: &str, converted: &str) -> f32 {
    if original.is_empty() && converted.is_empty() {
        return 1.0;
    }
    
    if original.is_empty() || converted.is_empty() {
        return 0.0;
    }
    
    // Simple character-based similarity
    let original_chars: Vec<char> = original.chars().collect();
    let converted_chars: Vec<char> = converted.chars().collect();
    
    let max_len = original_chars.len().max(converted_chars.len());
    let min_len = original_chars.len().min(converted_chars.len());
    
    let mut matches = 0;
    for i in 0..min_len {
        if original_chars[i] == converted_chars[i] {
            matches += 1;
        }
    }
    
    matches as f32 / max_len as f32
}

/// Calculate word preservation between texts
fn calculate_word_preservation(original: &str, converted: &str) -> f32 {
    let original_words: std::collections::HashSet<&str> = original.split_whitespace().collect();
    let converted_words: std::collections::HashSet<&str> = converted.split_whitespace().collect();
    
    if original_words.is_empty() {
        return if converted_words.is_empty() { 1.0 } else { 0.0 };
    }
    
    let intersection = original_words.intersection(&converted_words).count();
    intersection as f32 / original_words.len() as f32
}

/// Calculate structure preservation (simplified)
fn calculate_structure_preservation(original: &str, converted: &str) -> f32 {
    let original_lines: Vec<&str> = original.lines().collect();
    let converted_lines: Vec<&str> = converted.lines().collect();
    
    let original_headings = original_lines.iter().filter(|line| line.starts_with('#')).count();
    let converted_headings = converted_lines.iter().filter(|line| line.starts_with('#')).count();
    
    let original_lists = original_lines.iter().filter(|line| line.trim_start().starts_with('-') || line.trim_start().starts_with('*')).count();
    let converted_lists = converted_lines.iter().filter(|line| line.trim_start().starts_with('-') || line.trim_start().starts_with('*')).count();
    
    if original_headings == 0 && original_lists == 0 {
        return 1.0;
    }
    
    let heading_accuracy = if original_headings == 0 {
        1.0
    } else {
        (original_headings.min(converted_headings) as f32) / (original_headings as f32)
    };
    
    let list_accuracy = if original_lists == 0 {
        1.0
    } else {
        (original_lists.min(converted_lists) as f32) / (original_lists as f32)
    };
    
    (heading_accuracy + list_accuracy) / 2.0
}

/// Calculate HTML similarity (simplified)
fn calculate_html_similarity(html1: &str, html2: &str) -> f32 {
    // Remove whitespace and normalize for comparison
    let normalized1 = html1.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let normalized2 = html2.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    
    calculate_conversion_accuracy(&normalized1, &normalized2)
}

/// Show differences between two texts
fn show_content_diff(original: &str, converted: &str) {
    let original_lines: Vec<&str> = original.lines().collect();
    let converted_lines: Vec<&str> = converted.lines().collect();
    
    let max_lines = original_lines.len().max(converted_lines.len());
    
    for i in 0..max_lines {
        let orig_line = original_lines.get(i).unwrap_or(&"");
        let conv_line = converted_lines.get(i).unwrap_or(&"");
        
        if orig_line != conv_line {
            println!("Line {}: ", i + 1);
            println!("  - {}", orig_line);
            println!("  + {}", conv_line);
        }
    }
}

/// Parse template variable in key=value format
fn parse_template_var(s: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid template variable format: '{}'. Use key=value", s));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// Format template value for display
fn format_template_value(value: &lightning_md::renderer::custom::TemplateValue) -> String {
    match value {
        lightning_md::renderer::custom::TemplateValue::String(s) => s.clone(),
        lightning_md::renderer::custom::TemplateValue::Number(n) => n.to_string(),
        lightning_md::renderer::custom::TemplateValue::Boolean(b) => b.to_string(),
        lightning_md::renderer::custom::TemplateValue::Array(arr) => format!("[Array with {} items]", arr.len()),
        lightning_md::renderer::custom::TemplateValue::Object(obj) => format!("{{Object with {} keys}}", obj.len()),
        lightning_md::renderer::custom::TemplateValue::Null => "null".to_string(),
    }
}

/// Format frontmatter value for display
fn format_frontmatter_value(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Array(arr) => format!("[Array with {} items]", arr.len()),
        serde_json::Value::Object(obj) => format!("{{Object with {} keys}}", obj.len()),
        serde_json::Value::Null => "null".to_string(),
    }
}

// ベンチマーク関連の構造体と関数

/// ベンチマーク統計
#[derive(Debug, Clone)]
struct BenchmarkStats {
    input_size: usize,
    iterations: usize,
    total_time: std::time::Duration,
    avg_time: std::time::Duration,
    throughput: f64, // MB/s
    rate: f64,       // iterations/second
    use_simd: bool,
}

impl BenchmarkStats {
    fn calculate(input: &str, iterations: usize, duration: std::time::Duration, use_simd: bool) -> Self {
        let input_size = input.len();
        let avg_time = duration / iterations as u32;
        let throughput = (input_size as f64 * iterations as f64) / duration.as_secs_f64() / 1024.0 / 1024.0;
        let rate = iterations as f64 / duration.as_secs_f64();
        
        Self {
            input_size,
            iterations,
            total_time: duration,
            avg_time,
            throughput,
            rate,
            use_simd,
        }
    }
}

/// レンダラーでのベンチマーク実行
fn run_benchmark_with_renderer(
    markdown: &str,
    renderer: &HtmlRenderer,
    iterations: usize,
    format: &str,
    use_simd: bool,
) -> Result<BenchmarkStats, Box<dyn std::error::Error>> {
    let lmd = LightningMD::new();
    let start = std::time::Instant::now();
    
    match format {
        "html" => {
            for _ in 0..iterations {
                let ast = lmd.parse(markdown)?;
                let _result = renderer.render(&ast)?;
            }
        }
        "simd" => {
            let processor = if use_simd {
                SIMDTextProcessor::new()
            } else {
                SIMDTextProcessor::with_fallback()
            };
            
            for _ in 0..iterations {
                let _result = processor.escape_html(markdown);
            }
        }
        _ => {
            return Err("Unsupported format for renderer benchmark".into());
        }
    }
    
    let duration = start.elapsed();
    Ok(BenchmarkStats::calculate(markdown, iterations, duration, use_simd))
}

/// ベンチマーク結果の表示
fn print_benchmark_results(stats: &BenchmarkStats) {
    println!("\n📊 Benchmark Results:");
    println!("══════════════════");
    println!("  Implementation: {}", if stats.use_simd { "⚡ SIMD-optimized" } else { "🐌 Fallback" });
    println!("  Total time: {:?}", stats.total_time);
    println!("  Average time/iteration: {:?}", stats.avg_time);
    println!("  Throughput: {:.2} MB/s", stats.throughput);
    println!("  Processing rate: {:.0} iterations/second", stats.rate);
    
    // パフォーマンスレベルの評価
    let performance_level = match stats.throughput {
        t if t >= 100.0 => "🚀 Excellent",
        t if t >= 50.0 => "⚡ Very Good", 
        t if t >= 20.0 => "✅ Good",
        t if t >= 10.0 => "⚠️  Fair",
        _ => "🐌 Needs Improvement",
    };
    println!("  Performance level: {}", performance_level);
}

/// 詳細統計の表示
fn print_detailed_stats(stats: &BenchmarkStats) {
    println!("\n📈 Detailed Performance Analysis:");
    println!("═════════════════════════════════");
    println!("  Input characteristics:");
    println!("    Size: {} bytes ({:.2} KB)", stats.input_size, stats.input_size as f64 / 1024.0);
    println!("    Iterations: {}", stats.iterations);
    
    println!("  Timing breakdown:");
    println!("    Total processing time: {:?}", stats.total_time);
    println!("    Average per iteration: {:?}", stats.avg_time);
    println!("    Microseconds per byte: {:.2}", stats.avg_time.as_micros() as f64 / stats.input_size as f64);
    
    println!("  Performance metrics:");
    println!("    Throughput: {:.3} MB/s", stats.throughput);
    println!("    Processing rate: {:.1} iterations/second", stats.rate);
    println!("    Bytes per second: {:.0}", stats.throughput * 1024.0 * 1024.0);
    
    if stats.use_simd {
        println!("  SIMD optimization: ✅ Enabled");
        
        // CPU情報の検出
        #[cfg(target_arch = "x86_64")]
        {
            if is_x86_feature_detected!("avx2") {
                println!("    CPU features: AVX2 ✅");
            } else if is_x86_feature_detected!("sse2") {
                println!("    CPU features: SSE2 ✅ (AVX2 not available)");
            } else {
                println!("    CPU features: Basic (no SIMD acceleration)");
            }
        }
        
        #[cfg(target_arch = "aarch64")]
        {
            println!("    CPU features: NEON ✅");
        }
    } else {
        println!("  SIMD optimization: ❌ Disabled (using fallback)");
    }
}

/// SIMD vs Fallback の詳細比較
fn print_detailed_simd_stats(simd_stats: &BenchmarkStats, fallback_stats: &BenchmarkStats) {
    let speedup = simd_stats.throughput / fallback_stats.throughput;
    let time_improvement = (fallback_stats.avg_time.as_nanos() as f64 - simd_stats.avg_time.as_nanos() as f64) 
        / fallback_stats.avg_time.as_nanos() as f64 * 100.0;
    
    println!("  Performance comparison:");
    println!("    SIMD throughput: {:.2} MB/s", simd_stats.throughput);
    println!("    Fallback throughput: {:.2} MB/s", fallback_stats.throughput);
    println!("    Speed improvement: {:.2}x faster", speedup);
    println!("    Time reduction: {:.1}%", time_improvement);
    
    println!("  Processing time comparison:");
    println!("    SIMD average: {:?}", simd_stats.avg_time);
    println!("    Fallback average: {:?}", fallback_stats.avg_time);
    println!("    Time saved per iteration: {:?}", fallback_stats.avg_time - simd_stats.avg_time);
    
    println!("  Efficiency analysis:");
    if speedup >= 2.0 {
        println!("    🚀 Excellent SIMD optimization (>2x speedup)");
    } else if speedup >= 1.5 {
        println!("    ⚡ Good SIMD optimization (1.5-2x speedup)");
    } else if speedup >= 1.2 {
        println!("    ✅ Modest SIMD improvement (1.2-1.5x speedup)");
    } else if speedup >= 1.1 {
        println!("    ⚠️  Minimal SIMD benefit (1.1-1.2x speedup)");
    } else {
        println!("    ❌ No significant SIMD benefit (<1.1x speedup)");
    }
    
    // 推奨事項
    println!("  Recommendations:");
    if speedup < 1.5 {
        println!("    • Consider input size - SIMD benefits increase with larger texts");
        println!("    • Check if CPU supports modern SIMD instructions");
        println!("    • Profile with larger documents for better optimization");
    } else {
        println!("    • SIMD optimization is working well for this workload");
        println!("    • Consider enabling SIMD by default for similar tasks");
    }
}