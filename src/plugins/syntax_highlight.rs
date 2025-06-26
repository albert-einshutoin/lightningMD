use crate::{ast::AstNode, error::LMDResult, plugin::Plugin};
use std::collections::HashMap;

/// Built-in syntax highlighting plugin
/// This is a lightweight implementation for basic syntax highlighting
/// For production use, consider integrating with syntect or tree-sitter
pub struct SyntaxHighlightPlugin {
    themes: HashMap<String, SyntaxTheme>,
    current_theme: String,
}

#[derive(Debug, Clone)]
pub struct SyntaxTheme {
    pub keyword: String,
    pub string: String,
    pub comment: String,
    pub number: String,
    pub operator: String,
    pub function: String,
    pub variable: String,
}

impl Default for SyntaxTheme {
    fn default() -> Self {
        Self::github_light()
    }
}

impl SyntaxTheme {
    pub fn github_light() -> Self {
        Self {
            keyword: "color: #d73a49; font-weight: bold;".to_string(),
            string: "color: #032f62;".to_string(),
            comment: "color: #6a737d; font-style: italic;".to_string(),
            number: "color: #005cc5;".to_string(),
            operator: "color: #d73a49;".to_string(),
            function: "color: #6f42c1;".to_string(),
            variable: "color: #24292e;".to_string(),
        }
    }
    
    pub fn github_dark() -> Self {
        Self {
            keyword: "color: #ff7b72; font-weight: bold;".to_string(),
            string: "color: #a5d6ff;".to_string(),
            comment: "color: #8b949e; font-style: italic;".to_string(),
            number: "color: #79c0ff;".to_string(),
            operator: "color: #ff7b72;".to_string(),
            function: "color: #d2a8ff;".to_string(),
            variable: "color: #e6edf3;".to_string(),
        }
    }
    
    pub fn vs_code_dark() -> Self {
        Self {
            keyword: "color: #569cd6; font-weight: bold;".to_string(),
            string: "color: #ce9178;".to_string(),
            comment: "color: #6a9955; font-style: italic;".to_string(),
            number: "color: #b5cea8;".to_string(),
            operator: "color: #d4d4d4;".to_string(),
            function: "color: #dcdcaa;".to_string(),
            variable: "color: #9cdcfe;".to_string(),
        }
    }
}

impl Default for SyntaxHighlightPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl SyntaxHighlightPlugin {
    pub fn new() -> Self {
        let mut themes = HashMap::new();
        themes.insert("github-light".to_string(), SyntaxTheme::github_light());
        themes.insert("github-dark".to_string(), SyntaxTheme::github_dark());
        themes.insert("vs-dark".to_string(), SyntaxTheme::vs_code_dark());
        
        Self {
            themes,
            current_theme: "github-light".to_string(),
        }
    }
    
    pub fn with_theme(mut self, theme_name: &str) -> Self {
        if self.themes.contains_key(theme_name) {
            self.current_theme = theme_name.to_string();
        }
        self
    }
    
    pub fn add_theme(mut self, name: String, theme: SyntaxTheme) -> Self {
        self.themes.insert(name, theme);
        self
    }
    
    fn highlight_code(&self, code: &str, language: &Option<String>) -> String {
        let theme = self.themes.get(&self.current_theme)
            .unwrap_or(&SyntaxTheme::default());
        
        match language.as_deref() {
            Some("javascript") | Some("js") => self.highlight_javascript(code, theme),
            Some("typescript") | Some("ts") => self.highlight_typescript(code, theme),
            Some("rust") | Some("rs") => self.highlight_rust(code, theme),
            Some("python") | Some("py") => self.highlight_python(code, theme),
            Some("html") => self.highlight_html(code, theme),
            Some("css") => self.highlight_css(code, theme),
            Some("json") => self.highlight_json(code, theme),
            _ => self.highlight_generic(code, theme),
        }
    }
    
    fn highlight_javascript(&self, code: &str, theme: &SyntaxTheme) -> String {
        let mut result = code.to_string();
        
        // JavaScript keywords
        let keywords = [
            "function", "const", "let", "var", "if", "else", "for", "while", 
            "return", "class", "extends", "import", "export", "from", "default",
            "async", "await", "try", "catch", "finally", "throw", "new", "this"
        ];
        
        for keyword in &keywords {
            let pattern = format!(r"\b{}\b", keyword);
            result = regex::Regex::new(&pattern).unwrap()
                .replace_all(&result, |_: &regex::Captures| {
                    format!("<span style=\"{}\">{}</span>", theme.keyword, keyword)
                })
                .to_string();
        }
        
        // Strings
        result = regex::Regex::new(r#""([^"\\]|\\.)*""#).unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.string, &caps[0])
            })
            .to_string();
        
        result = regex::Regex::new(r#"'([^'\\]|\\.)*'"#).unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.string, &caps[0])
            })
            .to_string();
        
        // Comments
        result = regex::Regex::new(r"//.*$").unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.comment, &caps[0])
            })
            .to_string();
        
        // Numbers
        result = regex::Regex::new(r"\b\d+(\.\d+)?\b").unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.number, &caps[0])
            })
            .to_string();
        
        result
    }
    
    fn highlight_rust(&self, code: &str, theme: &SyntaxTheme) -> String {
        let mut result = code.to_string();
        
        let keywords = [
            "fn", "let", "mut", "const", "static", "struct", "enum", "impl", "trait",
            "use", "pub", "mod", "crate", "self", "super", "if", "else", "match",
            "for", "while", "loop", "break", "continue", "return", "async", "await"
        ];
        
        for keyword in &keywords {
            let pattern = format!(r"\b{}\b", keyword);
            result = regex::Regex::new(&pattern).unwrap()
                .replace_all(&result, |_: &regex::Captures| {
                    format!("<span style=\"{}\">{}</span>", theme.keyword, keyword)
                })
                .to_string();
        }
        
        // Rust-specific patterns
        result = regex::Regex::new(r#""([^"\\]|\\.)*""#).unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.string, &caps[0])
            })
            .to_string();
        
        result = regex::Regex::new(r"//.*$").unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.comment, &caps[0])
            })
            .to_string();
        
        result
    }
    
    fn highlight_python(&self, code: &str, theme: &SyntaxTheme) -> String {
        let mut result = code.to_string();
        
        let keywords = [
            "def", "class", "if", "elif", "else", "for", "while", "try", "except",
            "finally", "with", "as", "import", "from", "return", "yield", "lambda",
            "and", "or", "not", "is", "in", "True", "False", "None"
        ];
        
        for keyword in &keywords {
            let pattern = format!(r"\b{}\b", keyword);
            result = regex::Regex::new(&pattern).unwrap()
                .replace_all(&result, |_: &regex::Captures| {
                    format!("<span style=\"{}\">{}</span>", theme.keyword, keyword)
                })
                .to_string();
        }
        
        // Python strings (including triple quotes)
        result = regex::Regex::new(r#""""[\s\S]*?""""#).unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.string, &caps[0])
            })
            .to_string();
        
        result = regex::Regex::new(r#""([^"\\]|\\.)*""#).unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.string, &caps[0])
            })
            .to_string();
        
        // Python comments
        result = regex::Regex::new(r"#.*$").unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.comment, &caps[0])
            })
            .to_string();
        
        result
    }
    
    fn highlight_typescript(&self, code: &str, theme: &SyntaxTheme) -> String {
        // TypeScript is very similar to JavaScript, with some additions
        let mut result = self.highlight_javascript(code, theme);
        
        let ts_keywords = ["interface", "type", "namespace", "declare", "readonly"];
        
        for keyword in &ts_keywords {
            let pattern = format!(r"\b{}\b", keyword);
            result = regex::Regex::new(&pattern).unwrap()
                .replace_all(&result, |_: &regex::Captures| {
                    format!("<span style=\"{}\">{}</span>", theme.keyword, keyword)
                })
                .to_string();
        }
        
        result
    }
    
    fn highlight_html(&self, code: &str, theme: &SyntaxTheme) -> String {
        let mut result = code.to_string();
        
        // HTML tags
        result = regex::Regex::new(r"</?[a-zA-Z][^>]*>").unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.keyword, &caps[0])
            })
            .to_string();
        
        result
    }
    
    fn highlight_css(&self, code: &str, theme: &SyntaxTheme) -> String {
        let mut result = code.to_string();
        
        // CSS properties
        result = regex::Regex::new(r"[a-zA-Z-]+(?=\s*:)").unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.keyword, &caps[0])
            })
            .to_string();
        
        result
    }
    
    fn highlight_json(&self, code: &str, theme: &SyntaxTheme) -> String {
        let mut result = code.to_string();
        
        // JSON strings
        result = regex::Regex::new(r#""([^"\\]|\\.)*""#).unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.string, &caps[0])
            })
            .to_string();
        
        // JSON numbers
        result = regex::Regex::new(r"\b\d+(\.\d+)?\b").unwrap()
            .replace_all(&result, |caps: &regex::Captures| {
                format!("<span style=\"{}\">{}</span>", theme.number, &caps[0])
            })
            .to_string();
        
        // JSON keywords
        let keywords = ["true", "false", "null"];
        for keyword in &keywords {
            let pattern = format!(r"\b{}\b", keyword);
            result = regex::Regex::new(&pattern).unwrap()
                .replace_all(&result, |_: &regex::Captures| {
                    format!("<span style=\"{}\">{}</span>", theme.keyword, keyword)
                })
                .to_string();
        }
        
        result
    }
    
    fn highlight_generic(&self, code: &str, _theme: &SyntaxTheme) -> String {
        // For unknown languages, just return the code as-is
        code.to_string()
    }
}

impl Plugin for SyntaxHighlightPlugin {
    fn name(&self) -> &str {
        "syntax-highlight"
    }
    
    fn process(&self, node: &mut AstNode) -> LMDResult<()> {
        match node {
            AstNode::CodeBlock { language, content } => {
                let highlighted = self.highlight_code(content, language);
                *content = highlighted;
            }
            _ => {
                // Recursively process children
                if let Some(children) = node.children_mut() {
                    for child in children {
                        self.process(child)?;
                    }
                }
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_javascript_highlighting() {
        let plugin = SyntaxHighlightPlugin::new();
        let code = r#"function hello() {
    const msg = "Hello, world!";
    return msg;
}"#;
        
        let highlighted = plugin.highlight_code(code, &Some("javascript".to_string()));
        assert!(highlighted.contains("<span"));
        assert!(highlighted.contains("function"));
    }

    #[test]
    fn test_rust_highlighting() {
        let plugin = SyntaxHighlightPlugin::new();
        let code = r#"fn main() {
    let msg = "Hello, world!";
    println!("{}", msg);
}"#;
        
        let highlighted = plugin.highlight_code(code, &Some("rust".to_string()));
        assert!(highlighted.contains("<span"));
        assert!(highlighted.contains("fn"));
    }

    #[test]
    fn test_unknown_language() {
        let plugin = SyntaxHighlightPlugin::new();
        let code = "some unknown code";
        
        let highlighted = plugin.highlight_code(code, &Some("unknown".to_string()));
        assert_eq!(highlighted, code); // Should return unchanged
    }
}