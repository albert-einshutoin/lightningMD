#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use crate::{LightningMD, HtmlRenderer, JsonRenderer, Renderer};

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