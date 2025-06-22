use clap::{Parser, Subcommand};
use lightning_md::{LightningMD, HtmlRenderer, JsonRenderer, Renderer, AstNode};
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use serde::Serialize;

#[derive(Parser)]
#[command(name = "lmd")]
#[command(about = "LightningMD - Ultra-fast Markdown to HTML converter")]
#[command(version = "0.1.0")]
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
    },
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
        
        Commands::Bench { input, iterations, format } => {
            let markdown = fs::read_to_string(&input)?;
            let lmd = LightningMD::new();
            
            println!("Benchmarking {} iterations of {} conversion...", iterations, format);
            println!("Input file: {}", input.display());
            println!("Input size: {} bytes", markdown.len());
            
            let start = std::time::Instant::now();
            
            match format.as_str() {
                "html" => {
                    for _ in 0..iterations {
                        let _result = lmd.to_html(&markdown)?;
                    }
                }
                "json" => {
                    for _ in 0..iterations {
                        let _result = lmd.to_json(&markdown)?;
                    }
                }
                _ => {
                    eprintln!("Error: Invalid format '{}'. Use 'html' or 'json'", format);
                    std::process::exit(1);
                }
            }
            
            let duration = start.elapsed();
            let avg_time = duration / iterations as u32;
            let throughput = (markdown.len() as f64 * iterations as f64) / duration.as_secs_f64() / 1024.0 / 1024.0;
            
            println!();
            println!("Results:");
            println!("  Total time: {:?}", duration);
            println!("  Average time per iteration: {:?}", avg_time);
            println!("  Throughput: {:.2} MB/s", throughput);
            println!("  Rate: {:.0} iterations/second", iterations as f64 / duration.as_secs_f64());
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