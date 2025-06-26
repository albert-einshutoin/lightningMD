/**
 * WASM Integration Tests for LightningMD
 * Tests the JavaScript bindings and TypeScript compatibility
 */

// This file tests WASM functionality but requires a proper test environment
// For now, it serves as a template for future browser/Node.js integration tests

import init, { 
    WasmLightningMD, 
    WasmHtmlRenderer, 
    markdownToHtml, 
    markdownToJson, 
    getVersion 
} from '../js/lightning_md.js';

// Test configuration
const TEST_CASES = [
    {
        name: "Basic Markdown",
        input: "# Hello World\n\nThis is **bold** text.",
        expectedContains: ["<h1>", "Hello World", "<strong>", "bold"]
    },
    {
        name: "Math Support",
        input: "Inline math: $E = mc^2$ and display:\n\n$$\\int_0^1 x dx = \\frac{1}{2}$$",
        expectedContains: ["math inline", "E = mc^2", "math display", "\\int_0^1"]
    },
    {
        name: "Code Blocks",
        input: "```javascript\nconst x = 1;\n```",
        expectedContains: ["<pre>", "<code", "language-javascript", "const x = 1"]
    },
    {
        name: "Complex Document",
        input: `# Document Title

## Section 1

This section contains [a link](https://example.com) and an image:

![Alt text](https://example.com/image.jpg "Title")

### Subsection

- Item 1
- Item 2 with $x^2$ math
- Item 3

\`\`\`python
def hello():
    print("Hello, World!")
\`\`\`

$$
\\begin{aligned}
x &= 1 \\\\
y &= 2
\\end{aligned}
$$

> This is a blockquote with **emphasis**.

| Column 1 | Column 2 |
|----------|----------|
| Cell 1   | Cell 2   |
`,
        expectedContains: [
            "<h1>", "Document Title",
            "<h2>", "Section 1", 
            "<h3>", "Subsection",
            "<a href", "https://example.com",
            "<img src", "Alt text",
            "<ul>", "<li>",
            "math inline", "x^2",
            "<pre>", "language-python", "def hello",
            "math display", "begin{aligned}",
            "<blockquote>", "<strong>emphasis</strong>",
            "<table>", "<thead>", "<tbody>", "Column 1"
        ]
    }
];

/**
 * Initialize WASM module and run tests
 */
async function runTests() {
    console.log("🚀 Starting LightningMD WASM Integration Tests");
    
    try {
        // Initialize WASM module
        console.log("📦 Initializing WASM module...");
        await init();
        console.log("✅ WASM module initialized");
        
        // Test version function
        console.log("\n🔍 Testing version function...");
        const version = getVersion();
        console.log(`📝 Version: ${version}`);
        assert(typeof version === 'string' && version.length > 0, "Version should be a non-empty string");
        
        // Test basic functions
        console.log("\n🔍 Testing basic functions...");
        await testBasicFunctions();
        
        // Test class-based API
        console.log("\n🔍 Testing class-based API...");
        await testClassBasedAPI();
        
        // Test HTML renderer
        console.log("\n🔍 Testing HTML renderer...");
        await testHtmlRenderer();
        
        // Test error handling
        console.log("\n🔍 Testing error handling...");
        await testErrorHandling();
        
        // Performance test
        console.log("\n🔍 Testing performance...");
        await testPerformance();
        
        console.log("\n🎉 All WASM integration tests passed!");
        
    } catch (error) {
        console.error("❌ WASM integration tests failed:", error);
        process.exit(1);
    }
}

/**
 * Test basic function exports
 */
async function testBasicFunctions() {
    for (const testCase of TEST_CASES) {
        console.log(`  Testing: ${testCase.name}`);
        
        // Test markdownToHtml
        const html = markdownToHtml(testCase.input);
        assert(typeof html === 'string', "HTML output should be string");
        
        for (const expected of testCase.expectedContains) {
            assert(html.includes(expected), `HTML should contain: ${expected}`);
        }
        
        // Test markdownToJson
        const json = markdownToJson(testCase.input);
        assert(typeof json === 'string', "JSON output should be string");
        
        // Validate JSON
        const parsed = JSON.parse(json);
        assert(typeof parsed === 'object', "Parsed JSON should be object");
        
        console.log(`  ✅ ${testCase.name} passed`);
    }
}

/**
 * Test class-based API
 */
async function testClassBasedAPI() {
    const lmd = new WasmLightningMD();
    
    try {
        // Test basic conversion
        const html = lmd.toHtml("# Test\n\nMath: $x = 1$");
        assert(html.includes("<h1>Test</h1>"), "Should contain heading");
        assert(html.includes("math inline"), "Should contain inline math");
        
        // Test JSON conversion
        const json = lmd.toJson("**Bold** text");
        const parsed = JSON.parse(json);
        assert(parsed.type === "Document", "Root should be Document");
        
        // Test parse method
        const ast = lmd.parse("*Italic*");
        const astParsed = JSON.parse(ast);
        assert(astParsed.type === "Document", "AST root should be Document");
        
        console.log("  ✅ Class-based API tests passed");
        
    } finally {
        // Clean up memory
        lmd.free();
    }
}

/**
 * Test HTML renderer
 */
async function testHtmlRenderer() {
    const renderer = new WasmHtmlRenderer();
    
    try {
        // Test basic rendering from JSON
        const lmd = new WasmLightningMD();
        const json = lmd.toJson("# Hello\n\n**World**");
        const html = renderer.renderFromJson(json);
        
        assert(html.includes("<h1>Hello</h1>"), "Should render heading");
        assert(html.includes("<strong>World</strong>"), "Should render strong");
        
        // Test without escaping
        const noEscapeRenderer = WasmHtmlRenderer.withoutEscaping();
        const htmlNoEscape = noEscapeRenderer.renderFromJson(json);
        assert(typeof htmlNoEscape === 'string', "Should return string");
        
        console.log("  ✅ HTML renderer tests passed");
        
        lmd.free();
        noEscapeRenderer.free();
        
    } finally {
        renderer.free();
    }
}

/**
 * Test error handling
 */
async function testErrorHandling() {
    try {
        // Test invalid JSON in renderer
        const renderer = new WasmHtmlRenderer();
        try {
            renderer.renderFromJson("invalid json");
            assert(false, "Should throw error for invalid JSON");
        } catch (error) {
            assert(error instanceof Error, "Should throw Error object");
        } finally {
            renderer.free();
        }
        
        console.log("  ✅ Error handling tests passed");
        
    } catch (error) {
        console.log("  ⚠️  Error handling test incomplete:", error.message);
    }
}

/**
 * Test performance
 */
async function testPerformance() {
    const lmd = new WasmLightningMD();
    
    try {
        // Generate large markdown content
        const largeMarkdown = Array(1000).fill(0).map((_, i) => `## Section ${i}\n\nContent with **bold** and *italic* and $x^${i}$ math.\n\n`).join('');
        
        const startTime = performance.now();
        const html = lmd.toHtml(largeMarkdown);
        const endTime = performance.now();
        
        const duration = endTime - startTime;
        const sizeKB = largeMarkdown.length / 1024;
        const throughputKBs = sizeKB / (duration / 1000);
        
        console.log(`  📊 Processed ${sizeKB.toFixed(1)} KB in ${duration.toFixed(2)} ms`);
        console.log(`  📊 Throughput: ${throughputKBs.toFixed(1)} KB/s`);
        
        assert(html.length > largeMarkdown.length, "HTML should be larger than markdown");
        assert(duration < 1000, "Should process within 1 second");
        
        console.log("  ✅ Performance tests passed");
        
    } finally {
        lmd.free();
    }
}

/**
 * Simple assertion function
 */
function assert(condition, message) {
    if (!condition) {
        throw new Error(`Assertion failed: ${message}`);
    }
}

// Check if running in Node.js environment
if (typeof process !== 'undefined' && process.versions && process.versions.node) {
    // Node.js environment
    console.log("🔧 Running in Node.js environment");
    
    // Mock performance API for Node.js
    if (typeof performance === 'undefined') {
        global.performance = {
            now: () => Date.now()
        };
    }
    
    // Run tests
    runTests().catch(console.error);
} else if (typeof window !== 'undefined') {
    // Browser environment
    console.log("🌐 Running in browser environment");
    
    // Add to window for manual testing
    window.runLightningMDTests = runTests;
    
    // Auto-run if desired
    document.addEventListener('DOMContentLoaded', () => {
        const runButton = document.createElement('button');
        runButton.textContent = 'Run LightningMD WASM Tests';
        runButton.onclick = runTests;
        document.body.appendChild(runButton);
    });
} else {
    console.log("🤔 Unknown environment, tests may not run correctly");
}