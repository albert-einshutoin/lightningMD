/**
 * TypeScript definitions for LightningMD JavaScript bindings
 */

/**
 * Initialize the WASM module. Must be called before using any other functions.
 */
export function initLightningMD(): Promise<void>;

/**
 * Convert Markdown to HTML
 * @param markdown - The Markdown text to convert
 * @returns The HTML output
 */
export function markdownToHtml(markdown: string): Promise<string>;

/**
 * Convert Markdown to JSON AST
 * @param markdown - The Markdown text to convert
 * @returns The JSON AST output
 */
export function markdownToJson(markdown: string): Promise<string>;

/**
 * Get the version of LightningMD
 * @returns The version string
 */
export function getVersion(): Promise<string>;

/**
 * LightningMD class for advanced usage
 */
export class LightningMD {
  /**
   * Initialize the instance. Must be called before using other methods.
   */
  init(): Promise<void>;

  /**
   * Convert Markdown to HTML
   * @param markdown - The Markdown text to convert
   * @returns The HTML output
   */
  toHtml(markdown: string): string;

  /**
   * Convert Markdown to JSON AST
   * @param markdown - The Markdown text to convert
   * @returns The JSON AST output
   */
  toJson(markdown: string): string;

  /**
   * Parse Markdown and return pretty-printed JSON AST
   * @param markdown - The Markdown text to parse
   * @returns The pretty-printed JSON AST
   */
  parse(markdown: string): string;
}

/**
 * Options for HTML renderer
 */
export interface HtmlRendererOptions {
  /**
   * Whether to escape HTML entities (default: true)
   */
  escapeHtml?: boolean;
}

/**
 * HTML Renderer class for advanced HTML rendering options
 */
export class HtmlRenderer {
  constructor(options?: HtmlRendererOptions);

  /**
   * Initialize the renderer. Must be called before using other methods.
   */
  init(): Promise<void>;

  /**
   * Render AST JSON to HTML
   * @param astJson - The JSON AST string
   * @returns The HTML output
   */
  renderFromJson(astJson: string): string;
}

/**
 * Re-exported WASM module for advanced usage
 */
export const wasm: any;