/**
 * JavaScript Markdown Parser Competitors
 * Standardized wrappers for consistent benchmarking
 */

const marked = require('marked');
const MarkdownIt = require('markdown-it');
const { remark } = require('remark');
const remarkHtml = require('remark-html');
const { micromark } = require('micromark');
const { gfm, gfmHtml } = require('micromark-extension-gfm');
const { combineExtensions } = require('micromark-util-combine-extensions');

// Configure markdown-it with common extensions
const markdownIt = new MarkdownIt({
    html: true,
    breaks: false,
    linkify: true,
    typographer: true
})
.use(require('markdown-it-table'))
.use(require('markdown-it-strikethrough-alt'))
.use(require('markdown-it-sub'))
.use(require('markdown-it-sup'));

// Configure remark processor
const remarkProcessor = remark().use(remarkHtml, { sanitize: false });

// Configure micromark with GFM
const micromarkOptions = combineExtensions([gfm()]);
const micromarkHtmlOptions = combineExtensions([gfmHtml()]);

class JavaScriptCompetitors {
    constructor() {
        this.parsers = {
            'marked': {
                name: 'marked.js',
                version: require('marked/package.json').version,
                parse: this.parseMarked.bind(this),
                warmup: this.warmupMarked.bind(this)
            },
            'markdown-it': {
                name: 'markdown-it',
                version: require('markdown-it/package.json').version,
                parse: this.parseMarkdownIt.bind(this),
                warmup: this.warmupMarkdownIt.bind(this)
            },
            'remark': {
                name: 'remark',
                version: require('remark/package.json').version,
                parse: this.parseRemark.bind(this),
                warmup: this.warmupRemark.bind(this)
            },
            'micromark': {
                name: 'micromark',
                version: require('micromark/package.json').version,
                parse: this.parseMicromark.bind(this),
                warmup: this.warmupMicromark.bind(this)
            }
        };
    }

    // Marked.js implementation
    parseMarked(markdown) {
        return marked.parse(markdown);
    }

    warmupMarked() {
        this.parseMarked('# Warmup\n\nThis is a **warmup** test.');
    }

    // markdown-it implementation
    parseMarkdownIt(markdown) {
        return markdownIt.render(markdown);
    }

    warmupMarkdownIt() {
        this.parseMarkdownIt('# Warmup\n\nThis is a **warmup** test.');
    }

    // Remark implementation
    async parseRemark(markdown) {
        const result = await remarkProcessor.process(markdown);
        return result.toString();
    }

    async warmupRemark() {
        await this.parseRemark('# Warmup\n\nThis is a **warmup** test.');
    }

    // Micromark implementation
    parseMicromark(markdown) {
        return micromark(markdown, {
            extensions: [micromarkOptions],
            htmlExtensions: [micromarkHtmlOptions]
        });
    }

    warmupMicromark() {
        this.parseMicromark('# Warmup\n\nThis is a **warmup** test.');
    }

    // Memory usage measurement
    measureMemory(parser, markdown) {
        const startMemory = process.memoryUsage();
        
        const result = this.parsers[parser].parse(markdown);
        
        const endMemory = process.memoryUsage();
        
        return {
            result,
            memory: {
                heapUsed: endMemory.heapUsed - startMemory.heapUsed,
                heapTotal: endMemory.heapTotal - startMemory.heapTotal,
                external: endMemory.external - startMemory.external,
                rss: endMemory.rss - startMemory.rss
            }
        };
    }

    // Benchmark runner
    async benchmark(parser, markdown, iterations = 1000) {
        const parserConfig = this.parsers[parser];
        if (!parserConfig) {
            throw new Error(`Unknown parser: ${parser}`);
        }

        // Warmup
        await parserConfig.warmup();
        
        const times = [];
        const memoryUsage = [];
        
        for (let i = 0; i < iterations; i++) {
            const start = process.hrtime.bigint();
            const memStart = process.memoryUsage();
            
            const result = await parserConfig.parse(markdown);
            
            const end = process.hrtime.bigint();
            const memEnd = process.memoryUsage();
            
            times.push(Number(end - start) / 1000000); // Convert to milliseconds
            memoryUsage.push({
                heapUsed: memEnd.heapUsed - memStart.heapUsed,
                heapTotal: memEnd.heapTotal - memStart.heapTotal
            });
        }
        
        // Calculate statistics
        times.sort((a, b) => a - b);
        const mean = times.reduce((a, b) => a + b) / times.length;
        const median = times[Math.floor(times.length / 2)];
        const min = times[0];
        const max = times[times.length - 1];
        const p95 = times[Math.floor(times.length * 0.95)];
        const p99 = times[Math.floor(times.length * 0.99)];
        
        const avgMemory = memoryUsage.reduce((acc, mem) => ({
            heapUsed: acc.heapUsed + mem.heapUsed,
            heapTotal: acc.heapTotal + mem.heapTotal
        }), { heapUsed: 0, heapTotal: 0 });
        
        avgMemory.heapUsed /= memoryUsage.length;
        avgMemory.heapTotal /= memoryUsage.length;
        
        return {
            parser: parserConfig.name,
            version: parserConfig.version,
            iterations,
            times: {
                mean,
                median,
                min,
                max,
                p95,
                p99,
                stddev: Math.sqrt(times.reduce((acc, time) => acc + Math.pow(time - mean, 2), 0) / times.length)
            },
            memory: avgMemory,
            throughput: {
                docsPerSecond: 1000 / mean,
                mbPerSecond: (markdown.length / 1024 / 1024) / (mean / 1000)
            }
        };
    }

    // Get all available parsers
    getAvailableParsers() {
        return Object.keys(this.parsers);
    }

    // Test parser correctness
    async testCorrectness() {
        const testCases = [
            '# Header\n\nThis is **bold** and *italic*.',
            '| Col1 | Col2 |\n|------|------|\n| A    | B    |',
            '```javascript\nconsole.log("hello");\n```',
            '> This is a blockquote\n> with multiple lines',
            '- Item 1\n- Item 2\n  - Nested item'
        ];

        const results = {};
        
        for (const [parser, config] of Object.entries(this.parsers)) {
            results[parser] = [];
            
            for (const testCase of testCases) {
                try {
                    const result = await config.parse(testCase);
                    results[parser].push({
                        input: testCase,
                        output: result,
                        success: true
                    });
                } catch (error) {
                    results[parser].push({
                        input: testCase,
                        error: error.message,
                        success: false
                    });
                }
            }
        }
        
        return results;
    }
}

module.exports = JavaScriptCompetitors;