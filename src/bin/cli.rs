use clap::{Parser, Subcommand};
use lightning_md::{LightningMD, HtmlRenderer, JsonRenderer, Renderer};
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Html { input, output, no_escape } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            
            let renderer = HtmlRenderer::new().with_html_escaping(!no_escape);
            let html = renderer.render(&ast)?;
            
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
        
        Commands::Parse { input } => {
            let markdown = read_input(input.as_deref())?;
            let lmd = LightningMD::new();
            let ast = lmd.parse(&markdown)?;
            
            println!("{:#?}", ast);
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

fn read_input(input: Option<&PathBuf>) -> Result<String, Box<dyn std::error::Error>> {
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

fn write_output(output: Option<&PathBuf>, content: &str) -> Result<(), Box<dyn std::error::Error>> {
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