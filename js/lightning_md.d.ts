/**
 * LightningMD WebAssembly TypeScript Definitions
 * Ultra-fast Markdown to HTML converter with WebAssembly support
 */

// Basic functions
export function init(): void;
export function markdownToHtml(markdown: string): string;
export function markdownToJson(markdown: string): string;
export function getVersion(): string;

// Parser Options Interface
export interface ParserOptions {
  html?: boolean;
  footnotes?: boolean;
  tables?: boolean;
  strikethrough?: boolean;
  autolink?: boolean;
  smart_punctuation?: boolean;
  escape_html?: boolean;
  security_mode?: "Strict" | "Safe" | "Trusted" | "Unsafe";
  mentions?: boolean;
  issue_references?: boolean;
  highlight?: boolean;
  emoji?: boolean;
  math?: boolean;
}

// Analysis Options
export interface AnalysisOptions {
  extract_headings?: boolean;
  extract_links?: boolean;
  extract_images?: boolean;
  extract_code_blocks?: boolean;
  calculate_reading_time?: boolean;
  analyze_structure?: boolean;
  generate_toc?: boolean;
  check_accessibility?: boolean;
}

// Document Analysis Result
export interface DocumentAnalysis {
  metrics: DocumentMetrics;
  structure: DocumentStructure;
  extracted_content: ExtractedContent;
  insights: DocumentInsights;
}

export interface DocumentMetrics {
  word_count: number;
  character_count: number;
  paragraph_count: number;
  heading_count: number;
  link_count: number;
  image_count: number;
  code_block_count: number;
  list_count: number;
  reading_time_minutes: number;
  complexity_score: number;
}

export interface DocumentStructure {
  headings: HeadingInfo[];
  table_of_contents: TocEntry[];
  sections: SectionInfo[];
  depth_analysis: DepthAnalysis;
}

export interface HeadingInfo {
  level: number;
  text: string;
  id: string;
  children: HeadingInfo[];
}

export interface TocEntry {
  title: string;
  level: number;
  anchor: string;
  children: TocEntry[];
}

export interface SectionInfo {
  title: string;
  content_preview: string;
  word_count: number;
  subsections: number;
}

export interface DepthAnalysis {
  max_heading_depth: number;
  avg_section_length: number;
  heading_distribution: number[];
}

export interface ExtractedContent {
  headings: string[];
  links: LinkInfo[];
  images: ImageInfo[];
  code_blocks: CodeBlockInfo[];
  text_content: string;
  keywords: string[];
}

export interface LinkInfo {
  url: string;
  text: string;
  title?: string;
  internal: boolean;
}

export interface ImageInfo {
  url: string;
  alt: string;
  title?: string;
}

export interface CodeBlockInfo {
  language?: string;
  content: string;
  line_count: number;
}

export interface DocumentInsights {
  readability_score: number;
  structure_quality: number;
  accessibility_issues: string[];
  recommendations: string[];
  seo_analysis: SeoAnalysis;
}

export interface SeoAnalysis {
  has_title: boolean;
  title_length?: number;
  has_meta_description: boolean;
  heading_structure_score: number;
  keyword_density: { [key: string]: number };
}

// Conversion Options
export interface ConversionOptions {
  preserve_whitespace?: boolean;
  convert_relative_urls?: boolean;
  base_url?: string;
  ignore_images?: boolean;
  ignore_links?: boolean;
  custom_rules?: { [key: string]: string };
}

// Security Report
export interface SecurityReport {
  total_violations: number;
  violations_by_type: { [key: string]: number };
  blocked_urls: string[];
  blocked_patterns: string[];
  recommendations: string[];
}

// MDX Options
export interface MdxOptions {
  jsx_runtime?: "react" | "preact" | "vue" | "solid";
  jsx_pragma?: string;
  jsx_fragment?: string;
  strict_jsx?: boolean;
  prop_spreading?: boolean;
  custom_components?: { [key: string]: string };
  preserve_jsx?: boolean;
}

// Main LightningMD class
export class WasmLightningMD {
  constructor();
  
  static withOptions(options: ParserOptions): WasmLightningMD;
  static blog(): WasmLightningMD;
  static docs(): WasmLightningMD;
  static github(): WasmLightningMD;
  
  toHtml(markdown: string): string;
  toJson(markdown: string): string;
  parse(markdown: string): string;
  
  setOptions(options: ParserOptions): void;
  getOptions(): ParserOptions;
  
  toHtmlSecure(markdown: string): { html: string; report: SecurityReport };
  toHtmlWithSandbox(markdown: string, config: any): { html: string; report: SecurityReport };
  
  analyzeDocument(markdown: string): DocumentAnalysis;
  analyzeDocumentWithOptions(markdown: string, options: AnalysisOptions): DocumentAnalysis;
  
  htmlToMarkdown(html: string): string;
  htmlToMarkdownWithOptions(html: string, options: ConversionOptions): string;
  
  createEditingSession(markdown: string): any;
  createWysiwygEditor(markdown: string): any;
  
  // Math support
  toHtmlWithMath(markdown: string): string;
  
  // MDX support
  parseMdx(mdx: string, options?: MdxOptions): string;
  renderMdxToHtml(mdx: string, options?: MdxOptions): string;
  
  // Memory management
  free(): void;
}

// HTML Renderer class
export class WasmHtmlRenderer {
  constructor();
  
  static withoutEscaping(): WasmHtmlRenderer;
  static withSimd(enabled: boolean): WasmHtmlRenderer;
  static withFallback(): WasmHtmlRenderer;
  
  renderFromJson(astJson: string): string;
  setHtmlEscaping(enabled: boolean): void;
  setSIMD(enabled: boolean): void;
  
  free(): void;
}

// Custom Renderer class
export class WasmCustomRenderer {
  constructor();
  
  static withFormat(format: OutputFormat): WasmCustomRenderer;
  
  render(ast: string, config?: OutputFormatConfig): string;
  addTemplate(name: string, template: string): void;
  loadPredefinedTemplate(template: PredefinedTemplate): void;
  
  free(): void;
}

// Output Format types
export type OutputFormat = "html" | "json" | "xml" | "yaml" | "latex" | "pdf" | "docx" | "epub";
export type PredefinedTemplate = "blog" | "academic" | "documentation" | "presentation" | "email" | "github";

// Error types
export class LightningMDError extends Error {
  constructor(message: string);
}

// Utility functions
export function validateMarkdown(markdown: string): { valid: boolean; errors: string[] };
export function getParserInfo(): { version: string; features: string[]; build_info: any };
export function benchmark(markdown: string, iterations?: number): { duration_ms: number; throughput_mb_s: number };

// WASM specific functions
export function wasmMemoryUsage(): { used: number; total: number };
export function initWithCustomMemory(pages: number): void;

// Plugin support (future)
export interface PluginConfig {
  name: string;
  enabled: boolean;
  options?: any;
}

// Math rendering support
export interface MathRenderOptions {
  inline_delimiter?: [string, string];
  display_delimiter?: [string, string];
  escape_html?: boolean;
  preserve_whitespace?: boolean;
}

// Performance monitoring
export interface PerformanceMetrics {
  parse_time_ms: number;
  render_time_ms: number;
  total_time_ms: number;
  memory_usage_bytes: number;
  throughput_mb_s: number;
}

export function enablePerformanceMonitoring(enabled: boolean): void;
export function getPerformanceMetrics(): PerformanceMetrics;

// Browser compatibility
export function isBrowserSupported(): boolean;
export function getRequiredFeatures(): string[];

declare global {
  interface Window {
    LightningMD?: typeof WasmLightningMD;
  }
}

export default function init(module?: WebAssembly.Module | Promise<WebAssembly.Module> | string | URL): Promise<any>;
export { init };