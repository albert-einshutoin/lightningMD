/**
 * Performance Analysis Engine
 * Statistical analysis and performance insights for benchmark results
 */

class PerformanceAnalyzer {
    constructor() {
        this.statisticalMethods = {
            mean: arr => arr.reduce((a, b) => a + b, 0) / arr.length,
            median: arr => {
                const sorted = arr.slice().sort((a, b) => a - b);
                const mid = Math.floor(sorted.length / 2);
                return sorted.length % 2 !== 0 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
            },
            standardDeviation: arr => {
                const mean = arr.reduce((a, b) => a + b, 0) / arr.length;
                const variance = arr.reduce((a, b) => a + Math.pow(b - mean, 2), 0) / arr.length;
                return Math.sqrt(variance);
            },
            percentile: (arr, p) => {
                const sorted = arr.slice().sort((a, b) => a - b);
                const index = (p / 100) * (sorted.length - 1);
                if (Math.floor(index) === index) {
                    return sorted[index];
                } else {
                    const lower = sorted[Math.floor(index)];
                    const upper = sorted[Math.ceil(index)];
                    return lower + (upper - lower) * (index - Math.floor(index));
                }
            }
        };
    }

    async analyze(benchmarkResults) {
        const analysis = {
            summary: this.generateSummary(benchmarkResults),
            comparisons: this.generateComparisons(benchmarkResults),
            trends: this.analyzeTrends(benchmarkResults),
            insights: this.generateInsights(benchmarkResults),
            recommendations: this.generateRecommendations(benchmarkResults),
            statisticalTests: this.performStatisticalTests(benchmarkResults),
            scalabilityAnalysis: this.analyzeScalability(benchmarkResults),
            memoryAnalysis: this.analyzeMemoryUsage(benchmarkResults)
        };

        return analysis;
    }

    generateSummary(results) {
        const summary = {
            totalParsers: 0,
            totalDatasets: 0,
            winners: {},
            improvements: {},
            quickStats: {}
        };

        // Count parsers and datasets
        const allParsers = new Set();
        const allDatasets = new Set();

        // Process JavaScript competitors
        if (results.competitors?.javascript) {
            Object.keys(results.competitors.javascript).forEach(parser => {
                allParsers.add(`js:${parser}`);
                Object.keys(results.competitors.javascript[parser]).forEach(dataset => {
                    allDatasets.add(dataset);
                });
            });
        }

        // Process Rust competitors
        if (results.competitors?.rust) {
            Object.keys(results.competitors.rust).forEach(parser => {
                allParsers.add(`rust:${parser}`);
                Object.keys(results.competitors.rust[parser]).forEach(dataset => {
                    allDatasets.add(dataset);
                });
            });
        }

        summary.totalParsers = allParsers.size;
        summary.totalDatasets = allDatasets.size;

        // Find winners by category
        summary.winners = this.findCategoryWinners(results);

        // Calculate improvements
        summary.improvements = this.calculateImprovements(results);

        // Generate quick stats
        summary.quickStats = this.generateQuickStats(results);

        return summary;
    }

    findCategoryWinners(results) {
        const winners = {
            speed: null,
            memory: null,
            throughput: null,
            consistency: null
        };

        const allResults = this.flattenResults(results);

        // Speed winner (lowest mean time)
        const speedResults = allResults
            .filter(r => r.times && !r.failed)
            .sort((a, b) => a.times.mean - b.times.mean);
        
        if (speedResults.length > 0) {
            winners.speed = {
                parser: speedResults[0].parser,
                value: `${speedResults[0].times.mean.toFixed(2)}ms`
            };
        }

        // Memory winner (lowest memory usage)
        const memoryResults = allResults
            .filter(r => r.memory && !r.failed)
            .sort((a, b) => (a.memory.heapUsed || a.memory.rss || 0) - (b.memory.heapUsed || b.memory.rss || 0));
        
        if (memoryResults.length > 0) {
            const memUsed = memoryResults[0].memory.heapUsed || memoryResults[0].memory.rss || 0;
            winners.memory = {
                parser: memoryResults[0].parser,
                value: `${(memUsed / 1024 / 1024).toFixed(1)}MB`
            };
        }

        // Throughput winner (highest throughput)
        const throughputResults = allResults
            .filter(r => r.throughput && !r.failed)
            .sort((a, b) => b.throughput.mbPerSecond - a.throughput.mbPerSecond);
        
        if (throughputResults.length > 0) {
            winners.throughput = {
                parser: throughputResults[0].parser,
                value: `${throughputResults[0].throughput.mbPerSecond.toFixed(1)} MB/s`
            };
        }

        // Consistency winner (lowest standard deviation relative to mean)
        const consistencyResults = allResults
            .filter(r => r.times && r.times.stddev && !r.failed)
            .map(r => ({
                ...r,
                coefficientOfVariation: r.times.stddev / r.times.mean
            }))
            .sort((a, b) => a.coefficientOfVariation - b.coefficientOfVariation);
        
        if (consistencyResults.length > 0) {
            winners.consistency = {
                parser: consistencyResults[0].parser,
                value: `${(consistencyResults[0].coefficientOfVariation * 100).toFixed(1)}% CV`
            };
        }

        return winners;
    }

    calculateImprovements(results) {
        const improvements = {};
        const lightningMDResults = this.getLightningMDResults(results);
        const competitorResults = this.getCompetitorResults(results);

        // Calculate improvement ratios
        for (const [competitor, datasets] of Object.entries(competitorResults)) {
            const improvements_for_competitor = [];
            
            for (const [dataset, result] of Object.entries(datasets)) {
                if (result.failed || !result.times) continue;
                
                const lmdResult = lightningMDResults[dataset];
                if (!lmdResult || lmdResult.failed || !lmdResult.times) continue;
                
                const improvement = result.times.mean / lmdResult.times.mean;
                improvements_for_competitor.push(improvement);
            }
            
            if (improvements_for_competitor.length > 0) {
                improvements[competitor] = this.statisticalMethods.mean(improvements_for_competitor);
            }
        }

        return improvements;
    }

    generateQuickStats(results) {
        const lightningMDResults = this.getLightningMDResults(results);
        const competitorResults = this.getCompetitorResults(results);

        const stats = {};

        // Average processing time
        const lmdTimes = Object.values(lightningMDResults)
            .filter(r => r.times && !r.failed)
            .map(r => r.times.mean);
        
        if (lmdTimes.length > 0) {
            const avgLmdTime = this.statisticalMethods.mean(lmdTimes);
            
            // Find best competitor average
            let bestCompetitorTime = Infinity;
            let bestCompetitorName = '';
            
            for (const [competitor, datasets] of Object.entries(competitorResults)) {
                const competitorTimes = Object.values(datasets)
                    .filter(r => r.times && !r.failed)
                    .map(r => r.times.mean);
                
                if (competitorTimes.length > 0) {
                    const avgTime = this.statisticalMethods.mean(competitorTimes);
                    if (avgTime < bestCompetitorTime) {
                        bestCompetitorTime = avgTime;
                        bestCompetitorName = competitor;
                    }
                }
            }
            
            stats['Avg Processing Time'] = {
                lightningmd: `${avgLmdTime.toFixed(2)}ms`,
                bestCompetitor: bestCompetitorName ? `${bestCompetitorTime.toFixed(2)}ms (${bestCompetitorName})` : 'N/A',
                improvement: bestCompetitorTime !== Infinity ? bestCompetitorTime / avgLmdTime : null
            };
        }

        // Memory efficiency
        const lmdMemory = Object.values(lightningMDResults)
            .filter(r => r.memory && !r.failed)
            .map(r => r.memory.heapUsed || r.memory.rss || 0);
        
        if (lmdMemory.length > 0) {
            const avgLmdMemory = this.statisticalMethods.mean(lmdMemory);
            
            let bestCompetitorMemory = Infinity;
            let bestCompetitorName = '';
            
            for (const [competitor, datasets] of Object.entries(competitorResults)) {
                const competitorMemory = Object.values(datasets)
                    .filter(r => r.memory && !r.failed)
                    .map(r => r.memory.heapUsed || r.memory.rss || 0);
                
                if (competitorMemory.length > 0) {
                    const avgMemory = this.statisticalMethods.mean(competitorMemory);
                    if (avgMemory < bestCompetitorMemory) {
                        bestCompetitorMemory = avgMemory;
                        bestCompetitorName = competitor;
                    }
                }
            }
            
            stats['Memory Usage'] = {
                lightningmd: `${(avgLmdMemory / 1024 / 1024).toFixed(1)}MB`,
                bestCompetitor: bestCompetitorName ? `${(bestCompetitorMemory / 1024 / 1024).toFixed(1)}MB (${bestCompetitorName})` : 'N/A',
                improvement: bestCompetitorMemory !== Infinity ? bestCompetitorMemory / avgLmdMemory : null
            };
        }

        return stats;
    }

    generateComparisons(results) {
        const comparisons = {
            pairwise: {},
            rankings: {},
            categoricalComparisons: {}
        };

        // Pairwise comparisons
        const allResults = this.flattenResults(results);
        
        for (let i = 0; i < allResults.length; i++) {
            for (let j = i + 1; j < allResults.length; j++) {
                const parser1 = allResults[i];
                const parser2 = allResults[j];
                
                if (parser1.failed || parser2.failed) continue;
                if (!parser1.times || !parser2.times) continue;
                
                const key = `${parser1.parser}_vs_${parser2.parser}`;
                comparisons.pairwise[key] = {
                    faster: parser1.times.mean < parser2.times.mean ? parser1.parser : parser2.parser,
                    ratio: Math.max(parser1.times.mean, parser2.times.mean) / Math.min(parser1.times.mean, parser2.times.mean),
                    significantDifference: this.isSignificantDifference(parser1.times, parser2.times)
                };
            }
        }

        // Rankings by different metrics
        comparisons.rankings = this.generateRankings(allResults);

        // Categorical comparisons
        comparisons.categoricalComparisons = this.generateCategoricalComparisons(results);

        return comparisons;
    }

    generateRankings(allResults) {
        const validResults = allResults.filter(r => !r.failed && r.times);
        
        return {
            speed: validResults
                .slice()
                .sort((a, b) => a.times.mean - b.times.mean)
                .map((r, i) => ({ rank: i + 1, parser: r.parser, value: r.times.mean })),
            
            consistency: validResults
                .filter(r => r.times.stddev)
                .slice()
                .sort((a, b) => (a.times.stddev / a.times.mean) - (b.times.stddev / b.times.mean))
                .map((r, i) => ({ 
                    rank: i + 1, 
                    parser: r.parser, 
                    value: (r.times.stddev / r.times.mean * 100).toFixed(2) + '%' 
                })),
            
            throughput: validResults
                .filter(r => r.throughput)
                .slice()
                .sort((a, b) => b.throughput.mbPerSecond - a.throughput.mbPerSecond)
                .map((r, i) => ({ 
                    rank: i + 1, 
                    parser: r.parser, 
                    value: r.throughput.mbPerSecond.toFixed(1) + ' MB/s' 
                }))
        };
    }

    generateCategoricalComparisons(results) {
        const comparisons = {
            byDocumentSize: {},
            byFeatureComplexity: {},
            byContentType: {}
        };

        // Analyze performance by document size
        const sizeCategories = ['tiny', 'small', 'medium', 'large'];
        for (const size of sizeCategories) {
            comparisons.byDocumentSize[size] = this.compareByCategory(results, dataset => 
                dataset.includes(size)
            );
        }

        // Analyze performance by feature complexity
        const featureCategories = ['simple', 'tables', 'code', 'mixed'];
        for (const feature of featureCategories) {
            comparisons.byFeatureComplexity[feature] = this.compareByCategory(results, dataset => 
                dataset.includes(feature)
            );
        }

        // Analyze performance by content type
        const contentTypes = ['github_readme', 'blog_post', 'api_documentation'];
        for (const type of contentTypes) {
            comparisons.byContentType[type] = this.compareByCategory(results, dataset => 
                dataset.includes(type)
            );
        }

        return comparisons;
    }

    compareByCategory(results, categoryFilter) {
        const categoryResults = {};
        
        // Collect results for this category
        if (results.competitors?.javascript) {
            for (const [parser, datasets] of Object.entries(results.competitors.javascript)) {
                for (const [dataset, result] of Object.entries(datasets)) {
                    if (categoryFilter(dataset) && !result.failed && result.times) {
                        if (!categoryResults[parser]) categoryResults[parser] = [];
                        categoryResults[parser].push(result.times.mean);
                    }
                }
            }
        }
        
        if (results.competitors?.rust) {
            for (const [parser, datasets] of Object.entries(results.competitors.rust)) {
                for (const [dataset, result] of Object.entries(datasets)) {
                    if (categoryFilter(dataset) && !result.failed && result.times) {
                        if (!categoryResults[parser]) categoryResults[parser] = [];
                        categoryResults[parser].push(result.times.mean);
                    }
                }
            }
        }

        // Calculate statistics for each parser in this category
        const categoryStats = {};
        for (const [parser, times] of Object.entries(categoryResults)) {
            if (times.length > 0) {
                categoryStats[parser] = {
                    mean: this.statisticalMethods.mean(times),
                    median: this.statisticalMethods.median(times),
                    stddev: this.statisticalMethods.standardDeviation(times),
                    count: times.length
                };
            }
        }

        // Rank parsers in this category
        const ranking = Object.entries(categoryStats)
            .sort(([, a], [, b]) => a.mean - b.mean)
            .map(([parser, stats], index) => ({
                rank: index + 1,
                parser,
                ...stats
            }));

        return {
            stats: categoryStats,
            ranking
        };
    }

    analyzeTrends(results) {
        const trends = {
            scalabilityTrends: this.analyzeScalabilityTrends(results),
            featureComplexityTrends: this.analyzeFeatureComplexityTrends(results),
            performanceRegression: this.analyzePerformanceRegression(results)
        };

        return trends;
    }

    analyzeScalabilityTrends(results) {
        const sizeOrder = ['tiny', 'small', 'medium', 'large'];
        const scalabilityData = {};

        // Collect data for each parser across different sizes
        const allParsers = new Set();
        
        if (results.competitors?.javascript) {
            Object.keys(results.competitors.javascript).forEach(p => allParsers.add(`js:${p}`));
        }
        if (results.competitors?.rust) {
            Object.keys(results.competitors.rust).forEach(p => allParsers.add(`rust:${p}`));
        }

        for (const parser of allParsers) {
            scalabilityData[parser] = [];
            
            for (const size of sizeOrder) {
                const result = this.getResultForParserAndDataset(results, parser, size);
                if (result && !result.failed && result.times) {
                    scalabilityData[parser].push({
                        size,
                        time: result.times.mean,
                        throughput: result.throughput?.mbPerSecond || 0
                    });
                }
            }
        }

        // Calculate scalability metrics
        const scalabilityMetrics = {};
        for (const [parser, data] of Object.entries(scalabilityData)) {
            if (data.length >= 2) {
                // Calculate linear regression to determine scalability
                const times = data.map(d => d.time);
                const sizes = data.map((_, i) => i); // Use index as size proxy
                
                const slope = this.calculateLinearRegressionSlope(sizes, times);
                const correlation = this.calculateCorrelation(sizes, times);
                
                scalabilityMetrics[parser] = {
                    slope, // How much time increases with size
                    correlation, // How linear the relationship is
                    scalabilityScore: Math.max(0, 1 - (slope / 100)) // Higher is better
                };
            }
        }

        return {
            data: scalabilityData,
            metrics: scalabilityMetrics
        };
    }

    analyzeFeatureComplexityTrends(results) {
        const featureOrder = ['simple', 'tables', 'code', 'mixed'];
        const complexityData = {};

        // Similar analysis to scalability but for feature complexity
        const allParsers = new Set();
        
        if (results.competitors?.javascript) {
            Object.keys(results.competitors.javascript).forEach(p => allParsers.add(`js:${p}`));
        }
        if (results.competitors?.rust) {
            Object.keys(results.competitors.rust).forEach(p => allParsers.add(`rust:${p}`));
        }

        for (const parser of allParsers) {
            complexityData[parser] = [];
            
            for (const feature of featureOrder) {
                const result = this.getResultForParserAndDataset(results, parser, `feature_${feature}`);
                if (result && !result.failed && result.times) {
                    complexityData[parser].push({
                        feature,
                        time: result.times.mean,
                        throughput: result.throughput?.mbPerSecond || 0
                    });
                }
            }
        }

        return complexityData;
    }

    analyzePerformanceRegression(results) {
        // This would analyze historical performance data if available
        // For now, return placeholder structure
        return {
            historical: [],
            regressionDetected: false,
            trends: {}
        };
    }

    generateInsights(results) {
        const insights = [];

        // Performance insights
        const lightningMDResults = this.getLightningMDResults(results);
        const competitorResults = this.getCompetitorResults(results);

        // Insight 1: Overall performance dominance
        const improvements = this.calculateImprovements(results);
        const avgImprovement = Object.values(improvements).length > 0 
            ? this.statisticalMethods.mean(Object.values(improvements))
            : 0;

        if (avgImprovement > 2) {
            insights.push({
                type: 'performance',
                severity: 'high',
                title: 'Significant Performance Advantage',
                description: `LightningMD shows an average ${avgImprovement.toFixed(1)}x performance improvement over competitors`,
                impact: 'high',
                category: 'speed'
            });
        }

        // Insight 2: Memory efficiency
        const memoryComparison = this.compareMemoryEfficiency(results);
        if (memoryComparison.lightningMDBetter) {
            insights.push({
                type: 'memory',
                severity: 'medium',
                title: 'Superior Memory Efficiency',
                description: `LightningMD uses ${memoryComparison.improvement.toFixed(1)}x less memory on average`,
                impact: 'medium',
                category: 'memory'
            });
        }

        // Insight 3: Scalability analysis
        const scalabilityInsight = this.analyzeScalabilityInsight(results);
        if (scalabilityInsight) {
            insights.push(scalabilityInsight);
        }

        // Insight 4: Feature complexity handling
        const complexityInsight = this.analyzeComplexityInsight(results);
        if (complexityInsight) {
            insights.push(complexityInsight);
        }

        return insights;
    }

    generateRecommendations(results) {
        const recommendations = [];

        // Analyze results to generate actionable recommendations
        const improvements = this.calculateImprovements(results);
        
        // Recommendation 1: Use case specific advice
        recommendations.push({
            category: 'usage',
            priority: 'high',
            title: 'Optimal Use Cases',
            description: 'LightningMD is ideal for high-throughput document processing, static site generation, and real-time content conversion',
            details: [
                'Use for processing large volumes of markdown files',
                'Ideal for build pipelines and CI/CD systems',
                'Perfect for real-time preview applications',
                'Excellent for API endpoints requiring fast response times'
            ]
        });

        // Recommendation 2: Performance optimization
        const bestPerformingFeatures = this.identifyBestPerformingFeatures(results);
        if (bestPerformingFeatures.length > 0) {
            recommendations.push({
                category: 'optimization',
                priority: 'medium',
                title: 'Feature-Specific Performance',
                description: 'Some features show exceptional performance advantages',
                details: bestPerformingFeatures
            });
        }

        // Recommendation 3: Integration advice
        recommendations.push({
            category: 'integration',
            priority: 'medium',
            title: 'Integration Best Practices',
            description: 'Recommended approaches for integrating LightningMD',
            details: [
                'Use WASM version for browser applications',
                'Enable parallel processing for batch operations',
                'Consider caching for frequently processed content',
                'Use streaming for very large documents'
            ]
        });

        return recommendations;
    }

    performStatisticalTests(results) {
        const tests = {
            tTests: {},
            wilcoxonTests: {},
            confidenceIntervals: {}
        };

        // Perform statistical significance tests
        const lightningMDResults = this.getLightningMDResults(results);
        const competitorResults = this.getCompetitorResults(results);

        for (const [competitor, datasets] of Object.entries(competitorResults)) {
            // Collect paired data for t-test
            const pairedData = [];
            
            for (const [dataset, result] of Object.entries(datasets)) {
                const lmdResult = lightningMDResults[dataset];
                if (lmdResult && !lmdResult.failed && !result.failed && 
                    lmdResult.times && result.times) {
                    pairedData.push({
                        lmd: lmdResult.times.mean,
                        competitor: result.times.mean
                    });
                }
            }

            if (pairedData.length >= 3) {
                tests.tTests[competitor] = this.performTTest(
                    pairedData.map(d => d.lmd),
                    pairedData.map(d => d.competitor)
                );
            }
        }

        return tests;
    }

    analyzeScalability(results) {
        const scalabilityAnalysis = {
            linearScaling: {},
            memoryScaling: {},
            parallelEfficiency: {}
        };

        // Analyze how performance scales with document size
        const sizeOrder = ['tiny', 'small', 'medium', 'large'];
        
        // Get LightningMD parallel results if available
        if (results.lightningmd) {
            scalabilityAnalysis.parallelEfficiency = this.analyzeParallelEfficiency(results.lightningmd);
        }

        return scalabilityAnalysis;
    }

    analyzeMemoryUsage(results) {
        const memoryAnalysis = {
            peakUsage: {},
            allocationPatterns: {},
            gcPressure: {},
            memoryLeaks: {}
        };

        // Analyze memory usage patterns
        const allResults = this.flattenResults(results);
        
        for (const result of allResults) {
            if (result.memory && !result.failed) {
                memoryAnalysis.peakUsage[result.parser] = {
                    heapUsed: result.memory.heapUsed || 0,
                    heapTotal: result.memory.heapTotal || 0,
                    rss: result.memory.rss || 0
                };
            }
        }

        return memoryAnalysis;
    }

    // Helper methods
    flattenResults(results) {
        const flattened = [];

        if (results.competitors?.javascript) {
            for (const [parser, datasets] of Object.entries(results.competitors.javascript)) {
                for (const [dataset, result] of Object.entries(datasets)) {
                    flattened.push({
                        ...result,
                        parser: `js:${parser}`,
                        dataset,
                        category: 'javascript'
                    });
                }
            }
        }

        if (results.competitors?.rust) {
            for (const [parser, datasets] of Object.entries(results.competitors.rust)) {
                for (const [dataset, result] of Object.entries(datasets)) {
                    flattened.push({
                        ...result,
                        parser: `rust:${parser}`,
                        dataset,
                        category: 'rust'
                    });
                }
            }
        }

        return flattened;
    }

    getLightningMDResults(results) {
        return results.competitors?.rust?.lightningmd || {};
    }

    getCompetitorResults(results) {
        const competitors = {};

        if (results.competitors?.javascript) {
            for (const [parser, datasets] of Object.entries(results.competitors.javascript)) {
                competitors[`js:${parser}`] = datasets;
            }
        }

        if (results.competitors?.rust) {
            for (const [parser, datasets] of Object.entries(results.competitors.rust)) {
                if (parser !== 'lightningmd') {
                    competitors[`rust:${parser}`] = datasets;
                }
            }
        }

        return competitors;
    }

    getResultForParserAndDataset(results, parser, dataset) {
        const [category, parserName] = parser.split(':');
        
        if (category === 'js' && results.competitors?.javascript?.[parserName]) {
            return results.competitors.javascript[parserName][dataset];
        } else if (category === 'rust' && results.competitors?.rust?.[parserName]) {
            return results.competitors.rust[parserName][dataset];
        }
        
        return null;
    }

    isSignificantDifference(times1, times2) {
        // Simple heuristic: consider significant if difference is > 10% and > 1ms
        const diff = Math.abs(times1.mean - times2.mean);
        const relativeDiff = diff / Math.min(times1.mean, times2.mean);
        
        return diff > 1 && relativeDiff > 0.1;
    }

    calculateLinearRegressionSlope(x, y) {
        const n = x.length;
        if (n === 0) return 0;
        
        const sumX = x.reduce((a, b) => a + b, 0);
        const sumY = y.reduce((a, b) => a + b, 0);
        const sumXY = x.reduce((acc, xi, i) => acc + xi * y[i], 0);
        const sumXX = x.reduce((acc, xi) => acc + xi * xi, 0);
        
        return (n * sumXY - sumX * sumY) / (n * sumXX - sumX * sumX);
    }

    calculateCorrelation(x, y) {
        const n = x.length;
        if (n === 0) return 0;
        
        const meanX = this.statisticalMethods.mean(x);
        const meanY = this.statisticalMethods.mean(y);
        
        const numerator = x.reduce((acc, xi, i) => acc + (xi - meanX) * (y[i] - meanY), 0);
        const denomX = Math.sqrt(x.reduce((acc, xi) => acc + Math.pow(xi - meanX, 2), 0));
        const denomY = Math.sqrt(y.reduce((acc, yi) => acc + Math.pow(yi - meanY, 2), 0));
        
        return denomX * denomY === 0 ? 0 : numerator / (denomX * denomY);
    }

    performTTest(sample1, sample2) {
        // Simplified t-test implementation
        const mean1 = this.statisticalMethods.mean(sample1);
        const mean2 = this.statisticalMethods.mean(sample2);
        const std1 = this.statisticalMethods.standardDeviation(sample1);
        const std2 = this.statisticalMethods.standardDeviation(sample2);
        
        const n1 = sample1.length;
        const n2 = sample2.length;
        
        const pooledStd = Math.sqrt(((n1 - 1) * std1 * std1 + (n2 - 1) * std2 * std2) / (n1 + n2 - 2));
        const tStatistic = (mean1 - mean2) / (pooledStd * Math.sqrt(1/n1 + 1/n2));
        
        return {
            tStatistic,
            degreesOfFreedom: n1 + n2 - 2,
            meanDifference: mean1 - mean2,
            significant: Math.abs(tStatistic) > 2.0 // Rough significance threshold
        };
    }

    compareMemoryEfficiency(results) {
        const lmdResults = this.getLightningMDResults(results);
        const competitorResults = this.getCompetitorResults(results);
        
        const lmdMemory = Object.values(lmdResults)
            .filter(r => r.memory && !r.failed)
            .map(r => r.memory.heapUsed || r.memory.rss || 0);
        
        const competitorMemory = [];
        for (const datasets of Object.values(competitorResults)) {
            for (const result of Object.values(datasets)) {
                if (result.memory && !result.failed) {
                    competitorMemory.push(result.memory.heapUsed || result.memory.rss || 0);
                }
            }
        }
        
        if (lmdMemory.length > 0 && competitorMemory.length > 0) {
            const avgLmdMemory = this.statisticalMethods.mean(lmdMemory);
            const avgCompetitorMemory = this.statisticalMethods.mean(competitorMemory);
            
            return {
                lightningMDBetter: avgLmdMemory < avgCompetitorMemory,
                improvement: avgCompetitorMemory / avgLmdMemory
            };
        }
        
        return { lightningMDBetter: false, improvement: 1 };
    }

    analyzeScalabilityInsight(results) {
        const scalabilityTrends = this.analyzeScalabilityTrends(results);
        
        // Find the parser with the best scalability
        let bestScalability = 0;
        let bestParser = '';
        
        for (const [parser, metrics] of Object.entries(scalabilityTrends.metrics)) {
            if (metrics.scalabilityScore > bestScalability) {
                bestScalability = metrics.scalabilityScore;
                bestParser = parser;
            }
        }
        
        if (bestParser.includes('lightningmd') && bestScalability > 0.8) {
            return {
                type: 'scalability',
                severity: 'high',
                title: 'Excellent Scalability Characteristics',
                description: `LightningMD maintains performance across document sizes better than competitors`,
                impact: 'high',
                category: 'scalability'
            };
        }
        
        return null;
    }

    analyzeComplexityInsight(results) {
        const complexityTrends = this.analyzeFeatureComplexityTrends(results);
        
        // Analyze if LightningMD handles complex features better
        const lmdComplexityData = complexityTrends['rust:lightningmd'];
        if (!lmdComplexityData || lmdComplexityData.length < 2) return null;
        
        const simpleTime = lmdComplexityData.find(d => d.feature === 'simple')?.time;
        const mixedTime = lmdComplexityData.find(d => d.feature === 'mixed')?.time;
        
        if (simpleTime && mixedTime) {
            const complexityRatio = mixedTime / simpleTime;
            
            if (complexityRatio < 3) { // Less than 3x slowdown for complex features
                return {
                    type: 'complexity',
                    severity: 'medium',
                    title: 'Efficient Complex Feature Handling',
                    description: `LightningMD shows minimal performance degradation with complex features (${complexityRatio.toFixed(1)}x)`,
                    impact: 'medium',
                    category: 'features'
                };
            }
        }
        
        return null;
    }

    identifyBestPerformingFeatures(results) {
        const features = [];
        const improvements = this.calculateImprovements(results);
        
        // Identify categories where LightningMD excels
        for (const [competitor, improvement] of Object.entries(improvements)) {
            if (improvement > 5) {
                features.push(`${improvement.toFixed(1)}x faster than ${competitor}`);
            }
        }
        
        return features;
    }

    analyzeParallelEfficiency(lightningmdResults) {
        const efficiency = {};
        
        // Analyze parallel scaling efficiency
        for (const [dataset, results] of Object.entries(lightningmdResults)) {
            if (results.html) {
                const threadCounts = Object.keys(results.html).map(key => parseInt(key.split('_')[0]));
                const times = threadCounts.map(threads => {
                    const threadResult = results.html[`${threads}_threads`];
                    return threadResult?.default?.mean || threadResult?.simd?.mean || Infinity;
                });
                
                if (times.length >= 2) {
                    const baseTime = times[0];
                    efficiency[dataset] = threadCounts.map((threads, i) => ({
                        threads,
                        time: times[i],
                        speedup: baseTime / times[i],
                        efficiency: (baseTime / times[i]) / threads
                    }));
                }
            }
        }
        
        return efficiency;
    }
}

module.exports = PerformanceAnalyzer;