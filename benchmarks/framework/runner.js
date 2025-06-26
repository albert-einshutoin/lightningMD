/**
 * Comprehensive Benchmarking Framework Runner
 * Coordinates all benchmark tests and generates comprehensive reports
 */

const fs = require('fs-extra');
const path = require('path');
const { execSync } = require('child_process');
const yargs = require('yargs');
const chalk = require('chalk');
const ora = require('ora');
const { table } = require('table');
const si = require('systeminformation');

const JavaScriptCompetitors = require('../competitors/javascript');
const RustCompetitors = require('../competitors/rust_wrapper');
const DatasetGenerator = require('../datasets/generator');
const PerformanceAnalyzer = require('./performance_analyzer');
const ReportGenerator = require('./report_generator');

class BenchmarkRunner {
    constructor(options = {}) {
        this.options = {
            iterations: 1000,
            warmupIterations: 100,
            outputDir: path.join(__dirname, '../results'),
            includeCompetitors: true,
            includeLightningMD: true,
            generateReports: true,
            ...options
        };

        this.jsCompetitors = new JavaScriptCompetitors();
        this.rustCompetitors = new RustCompetitors();
        this.datasetGenerator = new DatasetGenerator();
        this.analyzer = new PerformanceAnalyzer();
        this.reportGenerator = new ReportGenerator();

        this.results = {
            metadata: {},
            datasets: {},
            competitors: {},
            lightningmd: {},
            analysis: {},
            timestamp: new Date().toISOString()
        };

        // Ensure output directory exists
        fs.ensureDirSync(this.options.outputDir);
    }

    async run() {
        console.log(chalk.blue.bold('🚀 LightningMD Comprehensive Benchmark Suite'));
        console.log(chalk.blue('=' .repeat(50)));

        try {
            await this.collectSystemInfo();
            await this.prepareDatasets();
            await this.runCompetitorBenchmarks();
            await this.runLightningMDBenchmarks();
            await this.analyzeResults();
            await this.generateReports();
            
            console.log(chalk.green.bold('✅ Benchmark suite completed successfully!'));
            console.log(chalk.green(`📊 Results saved to: ${this.options.outputDir}`));
            
        } catch (error) {
            console.error(chalk.red.bold('❌ Benchmark suite failed:'), error.message);
            console.error(error.stack);
            process.exit(1);
        }
    }

    async collectSystemInfo() {
        const spinner = ora('Collecting system information...').start();
        
        try {
            const [cpu, memory, osInfo, versions] = await Promise.all([
                si.cpu(),
                si.mem(),
                si.osInfo(),
                this.getVersionInfo()
            ]);

            this.results.metadata = {
                system: {
                    platform: osInfo.platform,
                    distro: osInfo.distro,
                    release: osInfo.release,
                    arch: osInfo.arch,
                    hostname: osInfo.hostname
                },
                cpu: {
                    manufacturer: cpu.manufacturer,
                    brand: cpu.brand,
                    family: cpu.family,
                    model: cpu.model,
                    speed: cpu.speed,
                    cores: cpu.cores,
                    physicalCores: cpu.physicalCores,
                    processors: cpu.processors
                },
                memory: {
                    total: memory.total,
                    available: memory.available,
                    used: memory.used
                },
                versions,
                timestamp: new Date().toISOString()
            };

            spinner.succeed('System information collected');
        } catch (error) {
            spinner.fail('Failed to collect system information');
            throw error;
        }
    }

    async getVersionInfo() {
        const versions = {};
        
        try {
            versions.node = process.version;
            versions.rust = execSync('rustc --version', { encoding: 'utf8' }).trim();
            versions.cargo = execSync('cargo --version', { encoding: 'utf8' }).trim();
            
            // Try to get competitor versions
            try {
                versions.pulldownCmark = execSync('pulldown-cmark --version', { encoding: 'utf8' }).trim();
            } catch (e) {
                versions.pulldownCmark = 'Not installed';
            }
            
            try {
                versions.comrak = execSync('comrak --version', { encoding: 'utf8' }).trim();
            } catch (e) {
                versions.comrak = 'Not installed';
            }
            
        } catch (error) {
            console.warn('Could not collect all version information');
        }
        
        return versions;
    }

    async prepareDatasets() {
        const spinner = ora('Preparing benchmark datasets...').start();
        
        try {
            // Generate datasets if they don't exist
            const indexPath = path.join(__dirname, '../datasets/index.json');
            if (!fs.existsSync(indexPath)) {
                spinner.text = 'Generating benchmark datasets...';
                await this.datasetGenerator.generateAll();
            }
            
            // Load dataset index
            const index = fs.readJsonSync(indexPath);
            this.results.datasets = index;
            
            spinner.succeed(`Prepared ${index.sizeVariants.length + index.featureVariants.length + index.realWorldSamples.length} datasets`);
        } catch (error) {
            spinner.fail('Failed to prepare datasets');
            throw error;
        }
    }

    async runCompetitorBenchmarks() {
        if (!this.options.includeCompetitors) {
            console.log(chalk.yellow('⏭️  Skipping competitor benchmarks'));
            return;
        }

        console.log(chalk.blue.bold('\n📊 Running Competitor Benchmarks'));
        console.log(chalk.blue('=' .repeat(35)));

        // JavaScript competitors
        await this.runJavaScriptBenchmarks();
        
        // Rust competitors
        await this.runRustBenchmarks();
    }

    async runJavaScriptBenchmarks() {
        const parsers = this.jsCompetitors.getAvailableParsers();
        const datasets = this.loadDatasets();
        
        this.results.competitors.javascript = {};

        for (const parser of parsers) {
            console.log(chalk.cyan(`\n🧪 Testing ${parser}...`));
            this.results.competitors.javascript[parser] = {};
            
            for (const [datasetName, content] of Object.entries(datasets)) {
                const spinner = ora(`Benchmarking ${parser} with ${datasetName}...`).start();
                
                try {
                    const result = await this.jsCompetitors.benchmark(
                        parser, 
                        content, 
                        this.getIterationsForDataset(datasetName)
                    );
                    
                    this.results.competitors.javascript[parser][datasetName] = result;
                    
                    spinner.succeed(`${parser} + ${datasetName}: ${result.times.mean.toFixed(2)}ms avg`);
                } catch (error) {
                    spinner.fail(`${parser} + ${datasetName}: ${error.message}`);
                    this.results.competitors.javascript[parser][datasetName] = {
                        error: error.message,
                        failed: true
                    };
                }
            }
        }
    }

    async runRustBenchmarks() {
        const parsers = this.rustCompetitors.getAvailableParsers();
        const datasets = this.loadDatasets();
        
        this.results.competitors.rust = {};

        for (const parser of parsers) {
            console.log(chalk.cyan(`\n🦀 Testing ${parser}...`));
            this.results.competitors.rust[parser] = {};
            
            for (const [datasetName, content] of Object.entries(datasets)) {
                const spinner = ora(`Benchmarking ${parser} with ${datasetName}...`).start();
                
                try {
                    const result = await this.rustCompetitors.benchmark(
                        parser, 
                        content, 
                        this.getIterationsForDataset(datasetName)
                    );
                    
                    this.results.competitors.rust[parser][datasetName] = result;
                    
                    spinner.succeed(`${parser} + ${datasetName}: ${result.times.mean.toFixed(2)}ms avg`);
                } catch (error) {
                    spinner.fail(`${parser} + ${datasetName}: ${error.message}`);
                    this.results.competitors.rust[parser][datasetName] = {
                        error: error.message,
                        failed: true
                    };
                }
            }
        }
    }

    async runLightningMDBenchmarks() {
        if (!this.options.includeLightningMD) {
            console.log(chalk.yellow('⏭️  Skipping LightningMD benchmarks'));
            return;
        }

        console.log(chalk.blue.bold('\n⚡ Running LightningMD Benchmarks'));
        console.log(chalk.blue('=' .repeat(35)));

        const datasets = this.loadDatasets();
        
        // Enhanced LightningMD benchmarks
        this.results.lightningmd = await this.runEnhancedLightningMDBenchmarks(datasets);
        
        // Standard format benchmarks
        await this.runStandardLightningMDBenchmarks(datasets);
    }

    async runEnhancedLightningMDBenchmarks(datasets) {
        const results = {};
        
        for (const [datasetName, content] of Object.entries(datasets)) {
            const spinner = ora(`Enhanced LightningMD benchmark: ${datasetName}...`).start();
            
            try {
                const result = await this.rustCompetitors.benchmarkLightningMD(content, {
                    iterations: this.getIterationsForDataset(datasetName),
                    formats: ['html', 'json'],
                    parallel: [1, 2, 4, 8, 16],
                    features: ['default', 'simd']
                });
                
                results[datasetName] = result;
                
                const bestTime = Math.min(
                    ...Object.values(result.html)
                        .flatMap(threads => Object.values(threads))
                        .map(r => r.mean)
                );
                
                spinner.succeed(`Enhanced LightningMD + ${datasetName}: ${bestTime.toFixed(2)}ms best`);
            } catch (error) {
                spinner.fail(`Enhanced LightningMD + ${datasetName}: ${error.message}`);
                results[datasetName] = {
                    error: error.message,
                    failed: true
                };
            }
        }
        
        return results;
    }

    async runStandardLightningMDBenchmarks(datasets) {
        if (!this.results.competitors.rust) {
            this.results.competitors.rust = {};
        }
        
        this.results.competitors.rust.lightningmd = {};
        
        for (const [datasetName, content] of Object.entries(datasets)) {
            const spinner = ora(`Standard LightningMD benchmark: ${datasetName}...`).start();
            
            try {
                const result = await this.rustCompetitors.benchmark(
                    'lightningmd', 
                    content, 
                    this.getIterationsForDataset(datasetName)
                );
                
                this.results.competitors.rust.lightningmd[datasetName] = result;
                
                spinner.succeed(`Standard LightningMD + ${datasetName}: ${result.times.mean.toFixed(2)}ms avg`);
            } catch (error) {
                spinner.fail(`Standard LightningMD + ${datasetName}: ${error.message}`);
                this.results.competitors.rust.lightningmd[datasetName] = {
                    error: error.message,
                    failed: true
                };
            }
        }
    }

    async analyzeResults() {
        console.log(chalk.blue.bold('\n📈 Analyzing Results'));
        console.log(chalk.blue('=' .repeat(20)));

        const spinner = ora('Performing statistical analysis...').start();
        
        try {
            this.results.analysis = await this.analyzer.analyze(this.results);
            
            // Print quick summary
            this.printQuickSummary();
            
            spinner.succeed('Analysis completed');
        } catch (error) {
            spinner.fail('Analysis failed');
            throw error;
        }
    }

    async generateReports() {
        if (!this.options.generateReports) {
            console.log(chalk.yellow('⏭️  Skipping report generation'));
            return;
        }

        console.log(chalk.blue.bold('\n📋 Generating Reports'));
        console.log(chalk.blue('=' .repeat(20)));

        const spinner = ora('Generating comprehensive reports...').start();
        
        try {
            const timestamp = new Date().toISOString().replace(/[:.]/g, '-');
            const reportDir = path.join(this.options.outputDir, `benchmark_${timestamp}`);
            
            await this.reportGenerator.generateAll(this.results, reportDir);
            
            // Save raw results
            const rawResultsPath = path.join(reportDir, 'raw_results.json');
            fs.writeJsonSync(rawResultsPath, this.results, { spaces: 2 });
            
            console.log(chalk.green(`📊 Reports generated in: ${reportDir}`));
            
            spinner.succeed('Reports generated successfully');
        } catch (error) {
            spinner.fail('Report generation failed');
            throw error;
        }
    }

    loadDatasets() {
        const datasets = {};
        
        // Load size variants
        const sizeVariants = ['tiny', 'small', 'medium', 'large'];
        for (const size of sizeVariants) {
            try {
                const content = fs.readFileSync(
                    path.join(__dirname, '../datasets/generated', `${size}.md`),
                    'utf8'
                );
                datasets[size] = content;
            } catch (error) {
                console.warn(`Could not load ${size} dataset:`, error.message);
            }
        }
        
        // Load feature variants
        const featureVariants = ['simple', 'tables', 'code', 'mixed'];
        for (const feature of featureVariants) {
            try {
                const content = fs.readFileSync(
                    path.join(__dirname, '../datasets/generated', `feature_${feature}.md`),
                    'utf8'
                );
                datasets[`feature_${feature}`] = content;
            } catch (error) {
                console.warn(`Could not load ${feature} feature dataset:`, error.message);
            }
        }
        
        // Load real-world samples
        const realWorldSamples = ['github_readme', 'blog_post'];
        for (const sample of realWorldSamples) {
            try {
                const content = fs.readFileSync(
                    path.join(__dirname, '../datasets/real-world', `${sample}.md`),
                    'utf8'
                );
                datasets[sample] = content;
            } catch (error) {
                console.warn(`Could not load ${sample} real-world dataset:`, error.message);
            }
        }
        
        return datasets;
    }

    getIterationsForDataset(datasetName) {
        // Adjust iterations based on dataset size
        if (datasetName.includes('large') || datasetName.includes('huge')) {
            return Math.floor(this.options.iterations / 10);
        } else if (datasetName.includes('medium')) {
            return Math.floor(this.options.iterations / 5);
        } else {
            return this.options.iterations;
        }
    }

    printQuickSummary() {
        if (!this.results.analysis.summary) return;
        
        console.log(chalk.green.bold('\n🏆 Quick Performance Summary'));
        console.log(chalk.green('=' .repeat(30)));
        
        const summary = this.results.analysis.summary;
        
        // Winner by category
        if (summary.winners) {
            console.log(chalk.yellow('\nCategory Winners:'));
            for (const [category, winner] of Object.entries(summary.winners)) {
                console.log(`  ${category}: ${chalk.green.bold(winner.parser)} (${winner.value})`);
            }
        }
        
        // Performance improvements
        if (summary.improvements) {
            console.log(chalk.yellow('\nLightningMD Performance Improvements:'));
            for (const [competitor, improvement] of Object.entries(summary.improvements)) {
                if (improvement > 1) {
                    console.log(`  vs ${competitor}: ${chalk.green.bold(improvement.toFixed(1) + 'x faster')}`);
                }
            }
        }
        
        // Quick stats table
        if (summary.quickStats) {
            console.log(chalk.yellow('\nQuick Stats:'));
            const tableData = [
                ['Metric', 'LightningMD', 'Best Competitor', 'Improvement'],
                ...Object.entries(summary.quickStats).map(([metric, data]) => [
                    metric,
                    data.lightningmd || 'N/A',
                    data.bestCompetitor || 'N/A',
                    data.improvement ? `${data.improvement.toFixed(1)}x` : 'N/A'
                ])
            ];
            
            console.log(table(tableData, {
                border: {
                    topBody: '─',
                    topJoin: '┬',
                    topLeft: '┌',
                    topRight: '┐',
                    bottomBody: '─',
                    bottomJoin: '┴',
                    bottomLeft: '└',
                    bottomRight: '┘',
                    bodyLeft: '│',
                    bodyRight: '│',
                    bodyJoin: '│',
                    joinBody: '─',
                    joinLeft: '├',
                    joinRight: '┤',
                    joinJoin: '┼'
                }
            }));
        }
    }
}

// CLI interface
if (require.main === module) {
    const argv = yargs
        .option('iterations', {
            alias: 'i',
            description: 'Number of benchmark iterations',
            type: 'number',
            default: 1000
        })
        .option('output', {
            alias: 'o',
            description: 'Output directory for results',
            type: 'string',
            default: path.join(__dirname, '../results')
        })
        .option('competitors', {
            alias: 'c',
            description: 'Include competitor benchmarks',
            type: 'boolean',
            default: true
        })
        .option('lightningmd', {
            alias: 'l',
            description: 'Include LightningMD benchmarks',
            type: 'boolean',
            default: true
        })
        .option('reports', {
            alias: 'r',
            description: 'Generate comprehensive reports',
            type: 'boolean',
            default: true
        })
        .help()
        .argv;

    const runner = new BenchmarkRunner({
        iterations: argv.iterations,
        outputDir: argv.output,
        includeCompetitors: argv.competitors,
        includeLightningMD: argv.lightningmd,
        generateReports: argv.reports
    });

    runner.run().catch(console.error);
}

module.exports = BenchmarkRunner;