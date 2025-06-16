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

#[cfg(feature = "wasm")]
pub mod wasm;

pub use ast::{AstNode, NodeType};
pub use error::{LMDError, LMDResult};
pub use parser::Parser;
pub use renderer::{HtmlRenderer, JsonRenderer, Renderer};

/// Main entry point for Markdown processing
pub struct LightningMD {
    parser: Parser,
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
        }
    }

    /// Parse Markdown text into AST
    pub fn parse(&self, markdown: &str) -> LMDResult<AstNode> {
        self.parser.parse(markdown)
    }

    /// Convert Markdown to HTML
    pub fn to_html(&self, markdown: &str) -> LMDResult<String> {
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