import init, * as wasm from './lightning_md.js';

let wasmInitialized = false;

/**
 * Initialize the WASM module. Must be called before using any other functions.
 * @returns {Promise<void>}
 */
export async function initLightningMD() {
  if (!wasmInitialized) {
    await init();
    wasmInitialized = true;
  }
}

/**
 * Convert Markdown to HTML
 * @param {string} markdown - The Markdown text to convert
 * @returns {Promise<string>} The HTML output
 */
export async function markdownToHtml(markdown) {
  await initLightningMD();
  return wasm.markdownToHtml(markdown);
}

/**
 * Convert Markdown to JSON AST
 * @param {string} markdown - The Markdown text to convert
 * @returns {Promise<string>} The JSON AST output
 */
export async function markdownToJson(markdown) {
  await initLightningMD();
  return wasm.markdownToJson(markdown);
}

/**
 * Get the version of LightningMD
 * @returns {Promise<string>} The version string
 */
export async function getVersion() {
  await initLightningMD();
  return wasm.getVersion();
}

/**
 * LightningMD class for advanced usage
 */
export class LightningMD {
  constructor() {
    this._instance = null;
  }

  /**
   * Initialize the instance. Must be called before using other methods.
   * @returns {Promise<void>}
   */
  async init() {
    await initLightningMD();
    this._instance = new wasm.WasmLightningMD();
  }

  /**
   * Convert Markdown to HTML
   * @param {string} markdown - The Markdown text to convert
   * @returns {string} The HTML output
   */
  toHtml(markdown) {
    if (!this._instance) {
      throw new Error('LightningMD instance not initialized. Call init() first.');
    }
    return this._instance.toHtml(markdown);
  }

  /**
   * Convert Markdown to JSON AST
   * @param {string} markdown - The Markdown text to convert
   * @returns {string} The JSON AST output
   */
  toJson(markdown) {
    if (!this._instance) {
      throw new Error('LightningMD instance not initialized. Call init() first.');
    }
    return this._instance.toJson(markdown);
  }

  /**
   * Parse Markdown and return pretty-printed JSON AST
   * @param {string} markdown - The Markdown text to parse
   * @returns {string} The pretty-printed JSON AST
   */
  parse(markdown) {
    if (!this._instance) {
      throw new Error('LightningMD instance not initialized. Call init() first.');
    }
    return this._instance.parse(markdown);
  }
}

/**
 * HTML Renderer class for advanced HTML rendering options
 */
export class HtmlRenderer {
  constructor(options = {}) {
    this._instance = null;
    this._options = options;
  }

  /**
   * Initialize the renderer. Must be called before using other methods.
   * @returns {Promise<void>}
   */
  async init() {
    await initLightningMD();
    if (this._options.escapeHtml === false) {
      this._instance = wasm.WasmHtmlRenderer.withoutEscaping();
    } else {
      this._instance = new wasm.WasmHtmlRenderer();
    }
  }

  /**
   * Render AST JSON to HTML
   * @param {string} astJson - The JSON AST string
   * @returns {string} The HTML output
   */
  renderFromJson(astJson) {
    if (!this._instance) {
      throw new Error('HtmlRenderer instance not initialized. Call init() first.');
    }
    return this._instance.renderFromJson(astJson);
  }
}

// Re-export the WASM module for advanced usage
export { wasm };