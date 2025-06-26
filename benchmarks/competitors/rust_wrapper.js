/**
 * Rust Markdown Parser Competitors Wrapper
 * Node.js wrapper for Rust-based parsers using child processes
 */

const { execSync, spawn } = require('child_process');
const fs = require('fs');
const path = require('path');
const os = require('os');

class RustCompetitors {
    constructor() {
        this.tempDir = os.tmpdir();
        this.parsers = {
            'pulldown-cmark': {
                name: 'pulldown-cmark',
                command: 'pulldown-cmark',
                args: [],
                available: this.checkAvailability('pulldown-cmark')
            },
            'comrak': {
                name: 'comrak',
                command: 'comrak',
                args: ['--gfm'],
                available: this.checkAvailability('comrak')
            },
            'lightningmd': {
                name: 'LightningMD',
                command: path.join(__dirname, '../../target/release/lmd'),
                args: ['html', '--input', '-', '--output', '-'],
                available: this.checkLightningMD()
            }
        };
    }

    checkAvailability(command) {
        try {
            execSync(`which ${command}`, { stdio: 'ignore' });
            return true;
        } catch {
            return false;
        }
    }

    checkLightningMD() {
        const binaryPath = path.join(__dirname, '../../target/release/lmd');
        return fs.existsSync(binaryPath);
    }

    async buildLightningMD() {
        try {
            console.log('Building LightningMD...');
            execSync('cargo build --release', { 
                cwd: path.join(__dirname, '../..'),
                stdio: 'inherit'
            });
            this.parsers.lightningmd.available = true;
            return true;
        } catch (error) {
            console.error('Failed to build LightningMD:', error.message);
            return false;
        }
    }

    async parseWithCommand(parser, markdown) {
        const config = this.parsers[parser];
        if (!config || !config.available) {
            throw new Error(`Parser ${parser} is not available`);
        }

        return new Promise((resolve, reject) => {
            const child = spawn(config.command, config.args, {
                stdio: ['pipe', 'pipe', 'pipe']
            });

            let stdout = '';
            let stderr = '';

            child.stdout.on('data', (data) => {
                stdout += data.toString();
            });

            child.stderr.on('data', (data) => {
                stderr += data.toString();
            });

            child.on('close', (code) => {
                if (code === 0) {
                    resolve(stdout);
                } else {
                    reject(new Error(`Parser failed with code ${code}: ${stderr}`));
                }
            });

            child.on('error', (error) => {
                reject(error);
            });

            // Send markdown to stdin
            child.stdin.write(markdown);
            child.stdin.end();
        });
    }

    async benchmark(parser, markdown, iterations = 100) {
        const config = this.parsers[parser];
        if (!config || !config.available) {
            throw new Error(`Parser ${parser} is not available`);
        }

        const times = [];
        const memoryUsage = [];

        // Warmup
        try {
            await this.parseWithCommand(parser, '# Warmup\n\nThis is a **warmup** test.');
        } catch (error) {
            console.warn(`Warmup failed for ${parser}:`, error.message);
        }

        for (let i = 0; i < iterations; i++) {
            const start = process.hrtime.bigint();
            const memStart = process.memoryUsage();

            try {
                await this.parseWithCommand(parser, markdown);
                
                const end = process.hrtime.bigint();
                const memEnd = process.memoryUsage();
                
                times.push(Number(end - start) / 1000000); // Convert to milliseconds
                memoryUsage.push({
                    heapUsed: memEnd.heapUsed - memStart.heapUsed,
                    rss: memEnd.rss - memStart.rss
                });
            } catch (error) {
                console.warn(`Iteration ${i} failed for ${parser}:`, error.message);
                // Skip this iteration
                continue;
            }
        }

        if (times.length === 0) {
            throw new Error(`All iterations failed for ${parser}`);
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
            rss: acc.rss + mem.rss
        }), { heapUsed: 0, rss: 0 });

        avgMemory.heapUsed /= memoryUsage.length;
        avgMemory.rss /= memoryUsage.length;

        return {
            parser: config.name,
            iterations: times.length,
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

    // Enhanced LightningMD-specific benchmarking
    async benchmarkLightningMD(markdown, options = {}) {
        if (!this.parsers.lightningmd.available) {
            await this.buildLightningMD();
        }

        const {
            iterations = 1000,
            formats = ['html', 'json'],
            parallel = [1, 2, 4, 8],
            features = ['default', 'simd']
        } = options;

        const results = {};

        for (const format of formats) {
            results[format] = {};
            
            for (const threads of parallel) {
                results[format][`${threads}_threads`] = {};
                
                for (const feature of features) {
                    const binaryPath = path.join(__dirname, '../../target/release/lmd');
                    const args = [
                        format,
                        '--input', '-',
                        '--output', '-',
                        '--threads', threads.toString()
                    ];

                    if (feature === 'simd') {
                        // Add SIMD flags if available
                        process.env.RUSTFLAGS = '-C target-cpu=native';
                    }

                    const times = [];
                    
                    // Warmup
                    try {
                        await this.runCommand(binaryPath, args, '# Warmup');
                    } catch (error) {
                        console.warn(`Warmup failed for LightningMD ${format}:`, error.message);
                    }

                    for (let i = 0; i < iterations; i++) {
                        const start = process.hrtime.bigint();
                        
                        try {
                            await this.runCommand(binaryPath, args, markdown);
                            const end = process.hrtime.bigint();
                            times.push(Number(end - start) / 1000000);
                        } catch (error) {
                            console.warn(`LightningMD iteration ${i} failed:`, error.message);
                            continue;
                        }
                    }

                    if (times.length > 0) {
                        times.sort((a, b) => a - b);
                        const mean = times.reduce((a, b) => a + b) / times.length;
                        
                        results[format][`${threads}_threads`][feature] = {
                            iterations: times.length,
                            mean,
                            median: times[Math.floor(times.length / 2)],
                            min: times[0],
                            max: times[times.length - 1],
                            p95: times[Math.floor(times.length * 0.95)],
                            throughput: {
                                docsPerSecond: 1000 / mean,
                                mbPerSecond: (markdown.length / 1024 / 1024) / (mean / 1000)
                            }
                        };
                    }
                }
            }
        }

        return results;
    }

    async runCommand(command, args, input) {
        return new Promise((resolve, reject) => {
            const child = spawn(command, args, { stdio: ['pipe', 'pipe', 'pipe'] });
            
            let stdout = '';
            let stderr = '';
            
            child.stdout.on('data', (data) => stdout += data.toString());
            child.stderr.on('data', (data) => stderr += data.toString());
            
            child.on('close', (code) => {
                if (code === 0) {
                    resolve(stdout);
                } else {
                    reject(new Error(`Command failed: ${stderr}`));
                }
            });
            
            child.stdin.write(input);
            child.stdin.end();
        });
    }

    getAvailableParsers() {
        return Object.entries(this.parsers)
            .filter(([, config]) => config.available)
            .map(([key]) => key);
    }

    async installDependencies() {
        const commands = [
            'cargo install pulldown-cmark --features=simd',
            'cargo install comrak --features=simd'
        ];

        for (const command of commands) {
            try {
                console.log(`Installing: ${command}`);
                execSync(command, { stdio: 'inherit' });
            } catch (error) {
                console.warn(`Failed to install: ${command}`, error.message);
            }
        }

        // Check availability again
        this.parsers['pulldown-cmark'].available = this.checkAvailability('pulldown-cmark');
        this.parsers['comrak'].available = this.checkAvailability('comrak');
    }
}

module.exports = RustCompetitors;