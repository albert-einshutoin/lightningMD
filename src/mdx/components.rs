//! Component registry and definitions for MDX
//!
//! This module manages React component definitions and provides
//! rendering capabilities for JSX components within MDX documents.

use crate::{LMDResult, LMDError};
use super::{MdxOptions, jsx::JsxElement};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// Registry for React components
pub struct ComponentRegistry {
    /// Registered components
    components: HashMap<String, ComponentDefinition>,
    
    /// Global component props
    global_props: HashMap<String, String>,
    
    /// Component aliases
    aliases: HashMap<String, String>,
}

/// Component definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentDefinition {
    /// Component name
    pub name: String,
    
    /// Component type
    pub component_type: ComponentType,
    
    /// Expected props
    pub props: HashMap<String, PropDefinition>,
    
    /// Required props
    pub required_props: Vec<String>,
    
    /// Component description
    pub description: Option<String>,
    
    /// Component examples
    pub examples: Vec<String>,
    
    /// Custom renderer function name
    pub renderer: Option<String>,
    
    /// Component metadata
    pub metadata: ComponentMetadata,
}

/// Type of component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComponentType {
    /// React functional component
    Functional,
    
    /// React class component
    Class,
    
    /// HTML element wrapper
    HtmlElement,
    
    /// Custom component with special rendering
    Custom,
    
    /// Third-party component
    ThirdParty,
}

/// Prop definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropDefinition {
    /// Prop name
    pub name: String,
    
    /// Prop type
    pub prop_type: PropType,
    
    /// Default value
    pub default_value: Option<String>,
    
    /// Description
    pub description: Option<String>,
    
    /// Whether prop is required
    pub required: bool,
    
    /// Validation rules
    pub validation: Vec<ValidationRule>,
}

/// Prop type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropType {
    /// String
    String,
    
    /// Number
    Number,
    
    /// Boolean
    Boolean,
    
    /// Array
    Array(Box<PropType>),
    
    /// Object
    Object(HashMap<String, PropType>),
    
    /// Function
    Function,
    
    /// React element
    Element,
    
    /// React node (element, string, number, etc.)
    Node,
    
    /// Union type
    Union(Vec<PropType>),
    
    /// Custom type
    Custom(String),
}

/// Validation rule for props
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRule {
    /// Rule type
    pub rule_type: ValidationType,
    
    /// Rule parameters
    pub parameters: HashMap<String, String>,
    
    /// Error message
    pub error_message: Option<String>,
}

/// Type of validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationType {
    /// Minimum length
    MinLength,
    
    /// Maximum length
    MaxLength,
    
    /// Pattern matching (regex)
    Pattern,
    
    /// Value range
    Range,
    
    /// Allowed values
    Enum,
    
    /// Custom validation function
    Custom,
}

/// Component metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentMetadata {
    /// Component version
    pub version: Option<String>,
    
    /// Author
    pub author: Option<String>,
    
    /// Tags/categories
    pub tags: Vec<String>,
    
    /// Documentation URL
    pub docs_url: Option<String>,
    
    /// Source URL
    pub source_url: Option<String>,
    
    /// License
    pub license: Option<String>,
    
    /// Dependencies
    pub dependencies: Vec<String>,
}

/// Component rendering context
#[derive(Debug, Clone)]
pub struct RenderingContext {
    /// Global props available to all components
    pub global_props: HashMap<String, String>,
    
    /// Parent component name
    pub parent_component: Option<String>,
    
    /// Rendering depth
    pub depth: usize,
    
    /// Development mode
    pub development_mode: bool,
    
    /// Component instances created
    pub component_instances: usize,
}

impl ComponentRegistry {
    /// Create new component registry
    pub fn new() -> Self {
        let mut registry = Self {
            components: HashMap::new(),
            global_props: HashMap::new(),
            aliases: HashMap::new(),
        };
        
        // Register built-in components
        registry.register_builtin_components();
        
        registry
    }
    
    /// Register a component
    pub fn register(&mut self, name: String, definition: ComponentDefinition) {
        self.components.insert(name, definition);
    }
    
    /// Get component definition
    pub fn get(&self, name: &str) -> Option<&ComponentDefinition> {
        // Check aliases first
        let actual_name = self.aliases.get(name).unwrap_or(&name.to_string());
        self.components.get(actual_name)
    }
    
    /// Register component alias
    pub fn register_alias(&mut self, alias: String, target: String) {
        self.aliases.insert(alias, target);
    }
    
    /// Set global prop
    pub fn set_global_prop(&mut self, key: String, value: String) {
        self.global_props.insert(key, value);
    }
    
    /// List all registered components
    pub fn list_components(&self) -> Vec<&ComponentDefinition> {
        self.components.values().collect()
    }
    
    /// Register built-in components
    fn register_builtin_components(&mut self) {
        // Register common HTML elements as components
        for element in &["div", "span", "p", "h1", "h2", "h3", "h4", "h5", "h6", 
                        "img", "a", "button", "input", "textarea", "select", "option",
                        "ul", "ol", "li", "table", "tr", "td", "th", "thead", "tbody",
                        "section", "article", "aside", "header", "footer", "nav", "main"] {
            let definition = ComponentDefinition {
                name: element.to_string(),
                component_type: ComponentType::HtmlElement,
                props: self.create_html_props(),
                required_props: Vec::new(),
                description: Some(format!("Standard HTML {} element", element)),
                examples: Vec::new(),
                renderer: None,
                metadata: ComponentMetadata::default(),
            };
            self.register(element.to_string(), definition);
        }
        
        // Register MDX-specific components
        self.register_mdx_components();
    }
    
    /// Register MDX-specific components
    fn register_mdx_components(&mut self) {
        // CodeBlock component
        let code_block = ComponentDefinition {
            name: "CodeBlock".to_string(),
            component_type: ComponentType::Custom,
            props: {
                let mut props = HashMap::new();
                props.insert("language".to_string(), PropDefinition {
                    name: "language".to_string(),
                    prop_type: PropType::String,
                    default_value: None,
                    description: Some("Programming language for syntax highlighting".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props.insert("filename".to_string(), PropDefinition {
                    name: "filename".to_string(),
                    prop_type: PropType::String,
                    default_value: None,
                    description: Some("Optional filename to display".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props.insert("lineNumbers".to_string(), PropDefinition {
                    name: "lineNumbers".to_string(),
                    prop_type: PropType::Boolean,
                    default_value: Some("false".to_string()),
                    description: Some("Show line numbers".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props
            },
            required_props: Vec::new(),
            description: Some("Enhanced code block with syntax highlighting".to_string()),
            examples: vec![
                r#"<CodeBlock language="rust">fn main() { println!("Hello!"); }</CodeBlock>"#.to_string(),
                r#"<CodeBlock language="javascript" filename="app.js" lineNumbers>console.log("Hello");</CodeBlock>"#.to_string(),
            ],
            renderer: Some("render_code_block".to_string()),
            metadata: ComponentMetadata::default(),
        };
        self.register("CodeBlock".to_string(), code_block);
        
        // Alert component
        let alert = ComponentDefinition {
            name: "Alert".to_string(),
            component_type: ComponentType::Custom,
            props: {
                let mut props = HashMap::new();
                props.insert("type".to_string(), PropDefinition {
                    name: "type".to_string(),
                    prop_type: PropType::Union(vec![
                        PropType::Custom("info".to_string()),
                        PropType::Custom("warning".to_string()),
                        PropType::Custom("error".to_string()),
                        PropType::Custom("success".to_string()),
                    ]),
                    default_value: Some("info".to_string()),
                    description: Some("Alert type".to_string()),
                    required: false,
                    validation: vec![ValidationRule {
                        rule_type: ValidationType::Enum,
                        parameters: {
                            let mut params = HashMap::new();
                            params.insert("values".to_string(), "info,warning,error,success".to_string());
                            params
                        },
                        error_message: Some("Alert type must be one of: info, warning, error, success".to_string()),
                    }],
                });
                props.insert("title".to_string(), PropDefinition {
                    name: "title".to_string(),
                    prop_type: PropType::String,
                    default_value: None,
                    description: Some("Alert title".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props
            },
            required_props: Vec::new(),
            description: Some("Alert box for important messages".to_string()),
            examples: vec![
                r#"<Alert type="info" title="Information">This is an info message</Alert>"#.to_string(),
                r#"<Alert type="warning">This is a warning</Alert>"#.to_string(),
            ],
            renderer: Some("render_alert".to_string()),
            metadata: ComponentMetadata::default(),
        };
        self.register("Alert".to_string(), alert);
        
        // Tabs component
        let tabs = ComponentDefinition {
            name: "Tabs".to_string(),
            component_type: ComponentType::Custom,
            props: {
                let mut props = HashMap::new();
                props.insert("defaultTab".to_string(), PropDefinition {
                    name: "defaultTab".to_string(),
                    prop_type: PropType::String,
                    default_value: None,
                    description: Some("Default active tab".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props
            },
            required_props: Vec::new(),
            description: Some("Tabbed content container".to_string()),
            examples: vec![
                r#"<Tabs><Tab label="First">Content 1</Tab><Tab label="Second">Content 2</Tab></Tabs>"#.to_string(),
            ],
            renderer: Some("render_tabs".to_string()),
            metadata: ComponentMetadata::default(),
        };
        self.register("Tabs".to_string(), tabs);
        
        // Chart component
        let chart = ComponentDefinition {
            name: "Chart".to_string(),
            component_type: ComponentType::Custom,
            props: {
                let mut props = HashMap::new();
                props.insert("type".to_string(), PropDefinition {
                    name: "type".to_string(),
                    prop_type: PropType::Union(vec![
                        PropType::Custom("line".to_string()),
                        PropType::Custom("bar".to_string()),
                        PropType::Custom("pie".to_string()),
                        PropType::Custom("scatter".to_string()),
                    ]),
                    default_value: Some("line".to_string()),
                    description: Some("Chart type".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props.insert("data".to_string(), PropDefinition {
                    name: "data".to_string(),
                    prop_type: PropType::Object(HashMap::new()),
                    default_value: None,
                    description: Some("Chart data".to_string()),
                    required: true,
                    validation: Vec::new(),
                });
                props.insert("width".to_string(), PropDefinition {
                    name: "width".to_string(),
                    prop_type: PropType::Number,
                    default_value: Some("400".to_string()),
                    description: Some("Chart width".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props.insert("height".to_string(), PropDefinition {
                    name: "height".to_string(),
                    prop_type: PropType::Number,
                    default_value: Some("300".to_string()),
                    description: Some("Chart height".to_string()),
                    required: false,
                    validation: Vec::new(),
                });
                props
            },
            required_props: vec!["data".to_string()],
            description: Some("Interactive chart component".to_string()),
            examples: vec![
                r#"<Chart type="line" data={{x: [1,2,3], y: [1,4,2]}} />"#.to_string(),
            ],
            renderer: Some("render_chart".to_string()),
            metadata: ComponentMetadata::default(),
        };
        self.register("Chart".to_string(), chart);
    }
    
    /// Create standard HTML props
    fn create_html_props(&self) -> HashMap<String, PropDefinition> {
        let mut props = HashMap::new();
        
        // Common HTML attributes
        let common_attrs = vec![
            ("id", "Element ID"),
            ("className", "CSS class names"),
            ("style", "Inline styles"),
            ("title", "Element title"),
            ("role", "ARIA role"),
            ("aria-label", "ARIA label"),
            ("data-testid", "Test ID"),
        ];
        
        for (name, desc) in common_attrs {
            props.insert(name.to_string(), PropDefinition {
                name: name.to_string(),
                prop_type: PropType::String,
                default_value: None,
                description: Some(desc.to_string()),
                required: false,
                validation: Vec::new(),
            });
        }
        
        // Event handlers
        let events = vec![
            "onClick", "onMouseOver", "onMouseOut", "onFocus", "onBlur",
            "onChange", "onSubmit", "onLoad", "onError",
        ];
        
        for event in events {
            props.insert(event.to_string(), PropDefinition {
                name: event.to_string(),
                prop_type: PropType::Function,
                default_value: None,
                description: Some(format!("{} event handler", event)),
                required: false,
                validation: Vec::new(),
            });
        }
        
        props
    }
}

impl ComponentDefinition {
    /// Render component with given JSX element
    pub fn render(&self, jsx_element: &JsxElement, _options: &MdxOptions) -> LMDResult<String> {
        // Validate props
        self.validate_props(jsx_element)?;
        
        // Use custom renderer if available
        if let Some(renderer_name) = &self.renderer {
            return self.render_with_custom_renderer(jsx_element, renderer_name);
        }
        
        // Default rendering based on component type
        match self.component_type {
            ComponentType::HtmlElement => Ok(jsx_element.to_html()),
            ComponentType::Custom => self.render_custom_component(jsx_element),
            _ => Ok(jsx_element.to_html()),
        }
    }
    
    /// Validate component props
    fn validate_props(&self, jsx_element: &JsxElement) -> LMDResult<()> {
        // Check required props
        for required_prop in &self.required_props {
            if !jsx_element.props.contains_key(required_prop) {
                return Err(LMDError::ParseError(format!(
                    "Component '{}' missing required prop '{}'",
                    self.name, required_prop
                )));
            }
        }
        
        // Validate prop types and rules
        for (prop_name, prop_value) in &jsx_element.props {
            if let Some(prop_def) = self.props.get(prop_name) {
                self.validate_prop_value(prop_name, prop_value, prop_def)?;
            }
        }
        
        Ok(())
    }
    
    /// Validate individual prop value
    fn validate_prop_value(
        &self, 
        prop_name: &str, 
        _prop_value: &super::jsx::JsxProp, 
        prop_def: &PropDefinition
    ) -> LMDResult<()> {
        // Apply validation rules
        for rule in &prop_def.validation {
            match rule.rule_type {
                ValidationType::Enum => {
                    // Would validate enum values
                }
                ValidationType::Pattern => {
                    // Would validate regex pattern
                }
                ValidationType::Range => {
                    // Would validate numeric range
                }
                ValidationType::MinLength => {
                    // Would validate minimum length
                }
                ValidationType::MaxLength => {
                    // Would validate maximum length
                }
                ValidationType::Custom => {
                    // Would run custom validation
                }
            }
        }
        
        Ok(())
    }
    
    /// Render with custom renderer
    fn render_with_custom_renderer(&self, jsx_element: &JsxElement, renderer_name: &str) -> LMDResult<String> {
        match renderer_name {
            "render_code_block" => self.render_code_block(jsx_element),
            "render_alert" => self.render_alert(jsx_element),
            "render_tabs" => self.render_tabs(jsx_element),
            "render_chart" => self.render_chart(jsx_element),
            _ => Err(LMDError::ParseError(format!("Unknown renderer: {}", renderer_name))),
        }
    }
    
    /// Render custom component
    fn render_custom_component(&self, jsx_element: &JsxElement) -> LMDResult<String> {
        // Generate a React component placeholder
        let mut html = format!("<div data-component=\"{}\"", self.name);
        
        // Add props as data attributes
        for (key, value) in &jsx_element.props {
            html.push_str(&format!(" data-prop-{}=\"{}\"", key, 
                match value {
                    super::jsx::JsxProp::String(s) => s.clone(),
                    super::jsx::JsxProp::Boolean(b) => b.to_string(),
                    super::jsx::JsxProp::Expression(expr) => format!("{{{}}}", expr.code),
                    super::jsx::JsxProp::Spread(_) => "...".to_string(),
                }
            ));
        }
        
        html.push('>');
        
        // Add children
        for child in &jsx_element.children {
            html.push_str(&child.to_html());
        }
        
        html.push_str("</div>");
        
        Ok(html)
    }
    
    /// Render CodeBlock component
    fn render_code_block(&self, jsx_element: &JsxElement) -> LMDResult<String> {
        let language = jsx_element.props.get("language")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "text".to_string());
        
        let filename = jsx_element.props.get("filename")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => Some(s.clone()),
                _ => None,
            });
        
        let line_numbers = jsx_element.props.get("lineNumbers")
            .and_then(|p| match p {
                super::jsx::JsxProp::Boolean(b) => Some(*b),
                _ => None,
            })
            .unwrap_or(false);
        
        let code_content = jsx_element.children.iter()
            .map(|child| match child {
                super::jsx::JsxNode::Text(text) => text.clone(),
                _ => child.to_html(),
            })
            .collect::<Vec<_>>()
            .join("");
        
        let mut html = String::new();
        
        if let Some(fname) = filename {
            html.push_str(&format!("<div class=\"code-filename\">{}</div>", fname));
        }
        
        html.push_str(&format!(
            "<pre class=\"code-block language-{}\"><code>",
            language
        ));
        
        if line_numbers {
            for (i, line) in code_content.lines().enumerate() {
                html.push_str(&format!("<span class=\"line-number\">{:3}</span> {}\n", i + 1, html_escape(line)));
            }
        } else {
            html.push_str(&html_escape(&code_content));
        }
        
        html.push_str("</code></pre>");
        
        Ok(html)
    }
    
    /// Render Alert component
    fn render_alert(&self, jsx_element: &JsxElement) -> LMDResult<String> {
        let alert_type = jsx_element.props.get("type")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "info".to_string());
        
        let title = jsx_element.props.get("title")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => Some(s.clone()),
                _ => None,
            });
        
        let content = jsx_element.children.iter()
            .map(|child| child.to_html())
            .collect::<Vec<_>>()
            .join("");
        
        let icon = match alert_type.as_str() {
            "info" => "ℹ️",
            "warning" => "⚠️",
            "error" => "❌",
            "success" => "✅",
            _ => "📝",
        };
        
        let mut html = format!("<div class=\"alert alert-{}\"", alert_type);
        html.push_str(" role=\"alert\">");
        html.push_str(&format!("<div class=\"alert-icon\">{}</div>", icon));
        html.push_str("<div class=\"alert-content\">");
        
        if let Some(title_text) = title {
            html.push_str(&format!("<div class=\"alert-title\">{}</div>", html_escape(&title_text)));
        }
        
        html.push_str(&format!("<div class=\"alert-body\">{}</div>", content));
        html.push_str("</div></div>");
        
        Ok(html)
    }
    
    /// Render Tabs component
    fn render_tabs(&self, jsx_element: &JsxElement) -> LMDResult<String> {
        let default_tab = jsx_element.props.get("defaultTab")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => Some(s.clone()),
                _ => None,
            });
        
        let mut html = String::new();
        html.push_str("<div class=\"tabs-container\">");
        html.push_str("<div class=\"tabs-nav\">");
        
        // Extract tab labels and content
        let mut tabs = Vec::new();
        for child in &jsx_element.children {
            if let super::jsx::JsxNode::Element(element) = child {
                if element.tag_name == "Tab" {
                    let label = element.props.get("label")
                        .and_then(|p| match p {
                            super::jsx::JsxProp::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_else(|| format!("Tab {}", tabs.len() + 1));
                    
                    let content = element.children.iter()
                        .map(|child| child.to_html())
                        .collect::<Vec<_>>()
                        .join("");
                    
                    tabs.push((label, content));
                }
            }
        }
        
        // Render tab navigation
        for (i, (label, _)) in tabs.iter().enumerate() {
            let active = if let Some(ref default) = default_tab {
                label == default
            } else {
                i == 0
            };
            
            html.push_str(&format!(
                "<button class=\"tab-button{}\" data-tab=\"{}\">{}​</button>",
                if active { " active" } else { "" },
                i,
                html_escape(label)
            ));
        }
        
        html.push_str("</div>");
        html.push_str("<div class=\"tabs-content\">");
        
        // Render tab content
        for (i, (_, content)) in tabs.iter().enumerate() {
            let active = if let Some(ref default) = default_tab {
                &tabs[i].0 == default
            } else {
                i == 0
            };
            
            html.push_str(&format!(
                "<div class=\"tab-panel{}\" data-tab=\"{}\">{}​</div>",
                if active { " active" } else { "" },
                i,
                content
            ));
        }
        
        html.push_str("</div></div>");
        
        Ok(html)
    }
    
    /// Render Chart component
    fn render_chart(&self, jsx_element: &JsxElement) -> LMDResult<String> {
        let chart_type = jsx_element.props.get("type")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "line".to_string());
        
        let width = jsx_element.props.get("width")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => s.parse().ok(),
                super::jsx::JsxProp::Expression(expr) => expr.code.parse().ok(),
                _ => None,
            })
            .unwrap_or(400);
        
        let height = jsx_element.props.get("height")
            .and_then(|p| match p {
                super::jsx::JsxProp::String(s) => s.parse().ok(),
                super::jsx::JsxProp::Expression(expr) => expr.code.parse().ok(),
                _ => None,
            })
            .unwrap_or(300);
        
        // Generate chart placeholder with data attributes for JavaScript processing
        Ok(format!(
            "<div class=\"chart-container\" data-chart-type=\"{}\" data-width=\"{}\" data-height=\"{}\" style=\"width: {}px; height: {}px; border: 1px solid #ddd; display: flex; align-items: center; justify-content: center; background: #f9f9f9;\">
                <div>📊 {} Chart ({} × {})</div>
            </div>",
            chart_type, width, height, width, height, chart_type, width, height
        ))
    }
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for ComponentMetadata {
    fn default() -> Self {
        Self {
            version: None,
            author: None,
            tags: Vec::new(),
            docs_url: None,
            source_url: None,
            license: None,
            dependencies: Vec::new(),
        }
    }
}

impl Default for RenderingContext {
    fn default() -> Self {
        Self {
            global_props: HashMap::new(),
            parent_component: None,
            depth: 0,
            development_mode: false,
            component_instances: 0,
        }
    }
}

/// HTML escape utility
fn html_escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            _ => c.to_string(),
        })
        .collect()
}