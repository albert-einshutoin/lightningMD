pub mod gfm;
pub mod syntax_highlight;

pub use gfm::{AutoLinkPlugin, EmojiPlugin, MentionPlugin};
pub use syntax_highlight::SyntaxHighlightPlugin;

use crate::{ast::AstNode, error::LMDResult, plugin::Plugin};

/// Plugin manager for GFM extensions
pub struct GfmPluginManager {
    autolink: Option<AutoLinkPlugin>,
    emoji: Option<EmojiPlugin>,
    mention: Option<MentionPlugin>,
    syntax_highlight: Option<SyntaxHighlightPlugin>,
}

impl Default for GfmPluginManager {
    fn default() -> Self {
        Self::new()
    }
}

impl GfmPluginManager {
    pub fn new() -> Self {
        Self {
            autolink: None,
            emoji: None,
            mention: None,
            syntax_highlight: None,
        }
    }
    
    pub fn with_autolink(mut self) -> Self {
        self.autolink = Some(AutoLinkPlugin::new());
        self
    }
    
    pub fn with_emoji(mut self) -> Self {
        self.emoji = Some(EmojiPlugin::new());
        self
    }
    
    pub fn with_mentions(mut self, base_url: Option<String>) -> Self {
        self.mention = Some(match base_url {
            Some(url) => MentionPlugin::new(url),
            None => MentionPlugin::default(),
        });
        self
    }
    
    pub fn with_syntax_highlight(mut self) -> Self {
        self.syntax_highlight = Some(SyntaxHighlightPlugin::new());
        self
    }
    
    pub fn process_ast(&self, ast: &mut AstNode) -> LMDResult<()> {
        // Process in order: autolink, emoji, mentions, syntax highlighting
        
        if let Some(ref autolink) = self.autolink {
            autolink.process(ast)?;
        }
        
        if let Some(ref emoji) = self.emoji {
            emoji.process(ast)?;
        }
        
        if let Some(ref mention) = self.mention {
            mention.process(ast)?;
        }
        
        if let Some(ref syntax_highlight) = self.syntax_highlight {
            syntax_highlight.process(ast)?;
        }
        
        Ok(())
    }
}