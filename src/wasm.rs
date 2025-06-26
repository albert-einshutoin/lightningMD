#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use crate::{LightningMD, HtmlRenderer, JsonRenderer, Renderer, ParserOptions, SecurityMode, SandboxConfig, SecurityReport, DocumentAnalyzer, AnalysisOptions, HtmlToMarkdownConverter, ConversionOptions, WysiwygEditor, CustomRenderer, OutputFormatConfig, PredefinedTemplates, MdxParser, MdxOptions, MdxRenderer, MdxRenderOptions};

#[cfg(feature = "wasm")]
#[wasm_bindgen(start)]
pub fn init() {
    // Set panic hook for better error messages in browser console
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmLightningMD {
    inner: LightningMD,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmLightningMD {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WasmLightningMD {
        WasmLightningMD {
            inner: LightningMD::new(),
        }
    }
    
    /// Create instance with custom options from JavaScript object
    #[wasm_bindgen(js_name = "withOptions")]
    pub fn with_options(options: JsValue) -> Result<WasmLightningMD, JsValue> {
        let options: ParserOptions = serde_wasm_bindgen::from_value(options)
            .map_err(|e| JsValue::from_str(&format!("Invalid options: {}", e)))?;
        
        Ok(WasmLightningMD {
            inner: LightningMD::with_options(options),
        })
    }
    
    /// Create blog preset instance
    #[wasm_bindgen(js_name = "blog")]
    pub fn blog() -> WasmLightningMD {
        WasmLightningMD {
            inner: LightningMD::blog(),
        }
    }
    
    /// Create documentation preset instance
    #[wasm_bindgen(js_name = "docs")]
    pub fn docs() -> WasmLightningMD {
        WasmLightningMD {
            inner: LightningMD::docs(),
        }
    }
    
    /// Create GitHub preset instance
    #[wasm_bindgen(js_name = "github")]
    pub fn github() -> WasmLightningMD {
        WasmLightningMD {
            inner: LightningMD::github(),
        }
    }
    
    /// Update options
    #[wasm_bindgen(js_name = "setOptions")]
    pub fn set_options(&mut self, options: JsValue) -> Result<(), JsValue> {
        let options: ParserOptions = serde_wasm_bindgen::from_value(options)
            .map_err(|e| JsValue::from_str(&format!("Invalid options: {}", e)))?;
        
        self.inner.set_options(options);
        Ok(())
    }
    
    /// Get current options as JavaScript object
    #[wasm_bindgen(js_name = "getOptions")]
    pub fn get_options(&self) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(self.inner.options())
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
    
    /// Convert Markdown to HTML with security analysis
    #[wasm_bindgen(js_name = "toHtmlSecure")]
    pub fn to_html_secure(&self, markdown: &str) -> Result<JsValue, JsValue> {
        let (html, report) = self.inner
            .to_html_secure(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let result = serde_json::json!({
            "html": html,
            "securityReport": report
        });
        
        serde_wasm_bindgen::to_value(&result)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
    
    /// Convert with custom sandbox configuration
    #[wasm_bindgen(js_name = "toHtmlWithSandbox")]
    pub fn to_html_with_sandbox(&self, markdown: &str, sandbox_config: JsValue) -> Result<JsValue, JsValue> {
        let config: SandboxConfig = serde_wasm_bindgen::from_value(sandbox_config)
            .map_err(|e| JsValue::from_str(&format!("Invalid sandbox config: {}", e)))?;
        
        let (html, report) = self.inner
            .to_html_with_sandbox(markdown, config)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let result = serde_json::json!({
            "html": html,
            "securityReport": report
        });
        
        serde_wasm_bindgen::to_value(&result)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }

    /// Convert Markdown to HTML
    #[wasm_bindgen(js_name = "toHtml")]
    pub fn to_html(&self, markdown: &str) -> Result<String, JsValue> {
        self.inner
            .to_html(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Convert Markdown to JSON AST
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self, markdown: &str) -> Result<String, JsValue> {
        self.inner
            .to_json(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Parse Markdown and return pretty-printed JSON AST
    #[wasm_bindgen(js_name = "parse")]
    pub fn parse(&self, markdown: &str) -> Result<String, JsValue> {
        let ast = self.inner
            .parse(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let renderer = JsonRenderer::new().with_pretty_printing(true);
        renderer
            .render(&ast)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
    
    /// Perform comprehensive document analysis
    #[wasm_bindgen(js_name = "analyzeDocument")]
    pub fn analyze_document(&self, markdown: &str) -> Result<JsValue, JsValue> {
        let analysis = self.inner
            .analyze_document(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        serde_wasm_bindgen::to_value(&analysis)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
    
    /// Perform document analysis with custom options
    #[wasm_bindgen(js_name = "analyzeDocumentWithOptions")]
    pub fn analyze_document_with_options(&self, markdown: &str, options: JsValue) -> Result<JsValue, JsValue> {
        let analysis_options: AnalysisOptions = serde_wasm_bindgen::from_value(options)
            .map_err(|e| JsValue::from_str(&format!("Invalid analysis options: {}", e)))?;
        
        let analysis = self.inner
            .analyze_document_with_options(markdown, analysis_options)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        serde_wasm_bindgen::to_value(&analysis)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
    
    /// Convert HTML back to Markdown
    #[wasm_bindgen(js_name = "htmlToMarkdown")]
    pub fn html_to_markdown(&self, html: &str) -> Result<String, JsValue> {
        self.inner
            .html_to_markdown(html)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
    
    /// Convert HTML to Markdown with custom options
    #[wasm_bindgen(js_name = "htmlToMarkdownWithOptions")]
    pub fn html_to_markdown_with_options(&self, html: &str, options: JsValue) -> Result<String, JsValue> {
        let conversion_options: ConversionOptions = serde_wasm_bindgen::from_value(options)
            .map_err(|e| JsValue::from_str(&format!("Invalid conversion options: {}", e)))?;
        
        self.inner
            .html_to_markdown_with_options(html, conversion_options)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
    
    /// Create a new editing session
    #[wasm_bindgen(js_name = "createEditingSession")]
    pub fn create_editing_session(&self, markdown: &str) -> Result<JsValue, JsValue> {
        let session = self.inner
            .create_editing_session(markdown.to_string())
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        serde_wasm_bindgen::to_value(&session)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
    
    /// Render with custom format configuration
    #[wasm_bindgen(js_name = "renderCustom")]
    pub fn render_custom(&self, markdown: &str, format_config: JsValue) -> Result<JsValue, JsValue> {
        let config: OutputFormatConfig = serde_wasm_bindgen::from_value(format_config)
            .map_err(|e| JsValue::from_str(&format!("Invalid format config: {}", e)))?;
        
        let ast = self.inner
            .parse(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let mut renderer = CustomRenderer::new(config);
        renderer.load_templates()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let result = renderer.render_with_format(&ast)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        serde_wasm_bindgen::to_value(&result)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
    
    /// Render with predefined blog template
    #[wasm_bindgen(js_name = "renderBlog")]
    pub fn render_blog(&self, markdown: &str, template_vars: JsValue) -> Result<String, JsValue> {
        let vars: std::collections::HashMap<String, crate::renderer::custom::TemplateValue> = 
            serde_wasm_bindgen::from_value(template_vars)
                .map_err(|e| JsValue::from_str(&format!("Invalid template variables: {}", e)))?;
        
        let ast = self.inner
            .parse(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let config = PredefinedTemplates::blog();
        let mut renderer = CustomRenderer::new(config);
        
        // Set template variables
        for (key, value) in vars {
            renderer = renderer.set_global(key, value);
        }
        
        renderer.load_templates()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let result = renderer.render_with_format(&ast)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        Ok(result.content)
    }
    
    /// Render with predefined documentation template
    #[wasm_bindgen(js_name = "renderDocs")]
    pub fn render_docs(&self, markdown: &str, template_vars: JsValue) -> Result<String, JsValue> {
        let vars: std::collections::HashMap<String, crate::renderer::custom::TemplateValue> = 
            serde_wasm_bindgen::from_value(template_vars)
                .map_err(|e| JsValue::from_str(&format!("Invalid template variables: {}", e)))?;
        
        let ast = self.inner
            .parse(markdown)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let config = PredefinedTemplates::documentation();
        let mut renderer = CustomRenderer::new(config);
        
        // Set template variables
        for (key, value) in vars {
            renderer = renderer.set_global(key, value);
        }
        
        renderer.load_templates()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        let result = renderer.render_with_format(&ast)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        Ok(result.content)
    }
    
    /// Parse MDX content
    #[wasm_bindgen(js_name = "parseMdx")]
    pub fn parse_mdx(&self, content: &str, options: JsValue) -> Result<JsValue, JsValue> {
        let mdx_options: MdxOptions = serde_wasm_bindgen::from_value(options)
            .map_err(|e| JsValue::from_str(&format!("Invalid MDX options: {}", e)))?;
        
        let mut parser = MdxParser::new();
        parser.set_options(mdx_options);
        
        let document = parser.parse(content)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        serde_wasm_bindgen::to_value(&document)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
    
    /// Render MDX to JavaScript/TypeScript
    #[wasm_bindgen(js_name = "renderMdx")]
    pub fn render_mdx(&self, content: &str, mdx_options: JsValue, render_options: JsValue) -> Result<JsValue, JsValue> {
        let mdx_opts: MdxOptions = serde_wasm_bindgen::from_value(mdx_options)
            .map_err(|e| JsValue::from_str(&format!("Invalid MDX options: {}", e)))?;
        
        let render_opts: MdxRenderOptions = serde_wasm_bindgen::from_value(render_options)
            .map_err(|e| JsValue::from_str(&format!("Invalid render options: {}", e)))?;
        
        // Parse MDX
        let mut parser = MdxParser::new();
        parser.set_options(mdx_opts);
        
        let document = parser.parse(content)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        // Render to code
        let renderer = MdxRenderer::with_options(render_opts);
        let result = renderer.render_mdx(&document)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        
        serde_wasm_bindgen::to_value(&result)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmHtmlRenderer {
    inner: HtmlRenderer,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmHtmlRenderer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WasmHtmlRenderer {
        WasmHtmlRenderer {
            inner: HtmlRenderer::new(),
        }
    }

    /// Create renderer with HTML escaping disabled
    #[wasm_bindgen(js_name = "withoutEscaping")]
    pub fn without_escaping() -> WasmHtmlRenderer {
        WasmHtmlRenderer {
            inner: HtmlRenderer::new().with_html_escaping(false),
        }
    }

    /// Render AST JSON string to HTML
    #[wasm_bindgen(js_name = "renderFromJson")]
    pub fn render_from_json(&self, ast_json: &str) -> Result<String, JsValue> {
        let ast: crate::ast::AstNode = serde_json::from_str(ast_json)
            .map_err(|e| JsValue::from_str(&format!("JSON parse error: {}", e)))?;
        
        self.inner
            .render(&ast)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

// Convenience functions for direct use without creating instances
#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = "markdownToHtml")]
pub fn markdown_to_html(markdown: &str) -> Result<String, JsValue> {
    let lmd = LightningMD::new();
    lmd.to_html(markdown)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = "markdownToJson")]
pub fn markdown_to_json(markdown: &str) -> Result<String, JsValue> {
    let lmd = LightningMD::new();
    lmd.to_json(markdown)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = "getVersion")]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = "mdxToReact")]
pub fn mdx_to_react(content: &str) -> Result<String, JsValue> {
    let mut parser = MdxParser::new();
    let document = parser.parse(content)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    
    let mut render_options = MdxRenderOptions::default();
    render_options.output_format = super::mdx::renderer::OutputFormat::ReactComponent;
    
    let renderer = MdxRenderer::with_options(render_options);
    let result = renderer.render_mdx(&document)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    
    Ok(result.code)
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = "mdxToTypeScript")]
pub fn mdx_to_typescript(content: &str) -> Result<String, JsValue> {
    let mut parser = MdxParser::new();
    let document = parser.parse(content)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    
    let mut render_options = MdxRenderOptions::default();
    render_options.output_format = super::mdx::renderer::OutputFormat::TypeScript;
    render_options.typescript = true;
    
    let renderer = MdxRenderer::with_options(render_options);
    let result = renderer.render_mdx(&document)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    
    Ok(result.code)
}