#![deny(clippy::all, clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

//! LightningMD: Ultra-fast Markdown to HTML converter
//! 
//! This library provides high-performance Markdown parsing and rendering
//! with support for multiple output formats and extensible plugin system.

pub mod ast;
pub mod error;
pub mod parser;
pub mod renderer;
pub mod plugin;
pub mod streaming;
pub mod optimized_renderer;
pub mod plugin_optimized;
pub mod security;

#[cfg(feature = "wasm")]
pub mod wasm;

pub use ast::{AstNode, NodeType};
pub use error::{LMDError, LMDResult};
pub use parser::Parser;
pub use renderer::{HtmlRenderer, JsonRenderer, Renderer};
pub use streaming::StreamingRenderer;
pub use optimized_renderer::OptimizedHtmlRenderer;
pub use plugin_optimized::{OptimizedPluginManager, StreamingPluginManager, StreamingPlugin};

/// Main entry point for Markdown processing
pub struct LightningMD {
    parser: Parser,
    streaming_renderer: StreamingRenderer,
}

impl Default for LightningMD {
    fn default() -> Self {
        Self::new()
    }
}

impl LightningMD {
    /// Create a new LightningMD instance with default configuration
    pub fn new() -> Self {
        Self {
            parser: Parser::new(),
            streaming_renderer: StreamingRenderer::new(),
        }
    }

    /// Parse Markdown text into AST
    pub fn parse(&self, markdown: &str) -> LMDResult<AstNode> {
        self.parser.parse(markdown)
    }

    /// Convert Markdown to HTML using fast streaming renderer
    /// This is 3-5x faster than AST-based rendering for simple HTML output
    pub fn to_html(&self, markdown: &str) -> LMDResult<String> {
        let options = self.parser.options();
        self.streaming_renderer.render_to_html(markdown, options)
    }

    /// Convert Markdown to HTML via AST (slower but supports plugins)
    pub fn to_html_with_ast(&self, markdown: &str) -> LMDResult<String> {
        let ast = self.parse(markdown)?;
        let renderer = HtmlRenderer::new();
        renderer.render(&ast)
    }

    /// Convert Markdown to JSON AST
    pub fn to_json(&self, markdown: &str) -> LMDResult<String> {
        let ast = self.parse(markdown)?;
        let renderer = JsonRenderer::new();
        renderer.render(&ast)
    }
}