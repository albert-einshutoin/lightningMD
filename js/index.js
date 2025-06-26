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

// Re-export WASM classes for direct use
export const { WasmLightningMD, WasmHtmlRenderer } = wasm;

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

// Security modes and presets
export const SecurityModes = {
  STRICT: 'strict',
  SAFE: 'safe', 
  TRUSTED: 'trusted',
  UNSAFE: 'unsafe'
};

export const Presets = {
  BLOG: {
    html: true,
    security_mode: SecurityModes.SAFE,
    autolink: true,
    emoji: true,
    linkify: true,
    highlight: true,
    tables: true,
    footnotes: true,
    strikethrough: true,
    tasklists: true,
    smart_punctuation: true
  },
  
  DOCS: {
    html: false,
    security_mode: SecurityModes.STRICT,
    math: true,
    tables: true,
    footnotes: true,
    strikethrough: true,
    tasklists: true,
    smart_punctuation: true
  },
  
  GITHUB: {
    html: false,
    autolink: true,
    emoji: true,
    mentions: true,
    issue_references: true,
    linkify: true,
    tables: true,
    footnotes: true,
    strikethrough: true,
    tasklists: true,
    smart_punctuation: true
  }
};

// Compatibility helpers for migration from other parsers
export class MarkedCompatibility {
  static async parse(markdown, options = {}) {
    const lmdOptions = {
      html: options.html || false,
      security_mode: options.sanitize === false ? SecurityModes.UNSAFE : SecurityModes.SAFE,
      tables: options.gfm !== false,
      strikethrough: options.gfm !== false,
      autolink: options.gfm !== false,
      breaks: options.breaks || false
    };
    
    await initLightningMD();
    const lmd = wasm.WasmLightningMD.withOptions(lmdOptions);
    return lmd.toHtml(markdown);
  }
}

// Performance monitoring utility
export class PerformanceMonitor {
  static async benchmark(markdown, iterations = 100) {
    await initLightningMD();
    const lmd = new wasm.WasmLightningMD();
    
    const start = performance.now();
    for (let i = 0; i < iterations; i++) {
      lmd.toHtml(markdown);
    }
    const end = performance.now();
    
    const totalTime = end - start;
    const avgTime = totalTime / iterations;
    const throughput = (markdown.length * iterations) / totalTime * 1000; // chars/sec
    
    return {
      totalTime: totalTime.toFixed(2),
      averageTime: avgTime.toFixed(2),
      throughput: Math.round(throughput),
      iterations
    };
  }
}

// Re-export the WASM module for advanced usage
export { wasm };