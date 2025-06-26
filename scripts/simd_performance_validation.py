#!/usr/bin/env python3
"""
SIMD Performance Validation Script

LightningMDのSIMD最適化による3-5倍のパフォーマンス向上を検証するスクリプト。
様々なシナリオでベンチマークを実行し、結果を分析します。
"""

import subprocess
import json
import time
import statistics
from pathlib import Path
from typing import Dict, List, Tuple, Any
import argparse

class SIMDPerformanceValidator:
    def __init__(self, project_root: Path):
        self.project_root = project_root
        self.results = {}
        
    def run_benchmark(self, benchmark_name: str, iterations: int = 5) -> Dict[str, Any]:
        """指定されたベンチマークを実行し、結果を返す"""
        print(f"🚀 Running benchmark: {benchmark_name}")
        
        cmd = [
            "cargo", "bench",
            "--bench", "simd_bench",
            benchmark_name,
            "--",
            "--output-format", "json"
        ]
        
        results = []
        for i in range(iterations):
            print(f"  Iteration {i + 1}/{iterations}")
            
            try:
                result = subprocess.run(
                    cmd,
                    cwd=self.project_root,
                    capture_output=True,
                    text=True,
                    timeout=300  # 5 minutes timeout
                )
                
                if result.returncode == 0:
                    # パースして結果を抽出
                    output_lines = result.stdout.strip().split('\n')
                    for line in output_lines:
                        if benchmark_name in line and 'time:' in line:
                            # 時間を抽出 (例: "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; time: 1.23s")
                            time_part = line.split('time:')[1].strip()
                            if 'ns' in time_part:
                                time_ns = float(time_part.replace('ns', '').strip())
                                results.append(time_ns)
                            elif 'µs' in time_part:
                                time_us = float(time_part.replace('µs', '').strip())
                                results.append(time_us * 1000)
                            elif 'ms' in time_part:
                                time_ms = float(time_part.replace('ms', '').strip())
                                results.append(time_ms * 1_000_000)
                            elif 's' in time_part:
                                time_s = float(time_part.replace('s', '').strip())
                                results.append(time_s * 1_000_000_000)
                
            except subprocess.TimeoutExpired:
                print(f"  ⚠️  Iteration {i + 1} timed out")
            except Exception as e:
                print(f"  ❌ Iteration {i + 1} failed: {e}")
        
        if results:
            return {
                'mean_ns': statistics.mean(results),
                'median_ns': statistics.median(results),
                'std_dev_ns': statistics.stdev(results) if len(results) > 1 else 0,
                'min_ns': min(results),
                'max_ns': max(results),
                'samples': len(results),
                'raw_results': results
            }
        else:
            return {
                'mean_ns': 0,
                'median_ns': 0,
                'std_dev_ns': 0,
                'min_ns': 0,
                'max_ns': 0,
                'samples': 0,
                'raw_results': []
            }
    
    def run_custom_benchmark(self, test_name: str, test_code: str, iterations: int = 10) -> Dict[str, Any]:
        """カスタムのパフォーマンステストを実行"""
        print(f"🧪 Running custom test: {test_name}")
        
        # 一時的なテストファイルを作成
        test_file = self.project_root / "benches" / f"temp_{test_name}.rs"
        
        try:
            with open(test_file, 'w') as f:
                f.write(test_code)
            
            results = []
            for i in range(iterations):
                cmd = [
                    "cargo", "test",
                    "--release",
                    "--test", f"temp_{test_name}",
                    "--",
                    "--nocapture"
                ]
                
                start_time = time.perf_counter()
                result = subprocess.run(
                    cmd,
                    cwd=self.project_root,
                    capture_output=True,
                    text=True,
                    timeout=60
                )
                end_time = time.perf_counter()
                
                if result.returncode == 0:
                    duration_ns = (end_time - start_time) * 1_000_000_000
                    results.append(duration_ns)
                
            return {
                'mean_ns': statistics.mean(results) if results else 0,
                'median_ns': statistics.median(results) if results else 0,
                'std_dev_ns': statistics.stdev(results) if len(results) > 1 else 0,
                'samples': len(results),
                'raw_results': results
            }
            
        finally:
            # 一時ファイルを削除
            if test_file.exists():
                test_file.unlink()
    
    def validate_performance_improvement(self) -> Dict[str, Any]:
        """SIMD最適化による性能向上を検証"""
        print("📊 Validating SIMD Performance Improvements")
        print("=" * 50)
        
        validation_results = {}
        
        # 1. HTMLエスケープのパフォーマンス比較
        print("\n1. HTML Escape Performance Comparison")
        html_escape_simd = self.run_benchmark("bench_html_escape_simd")
        html_escape_fallback = self.run_benchmark("bench_html_escape_fallback")
        
        if html_escape_simd['samples'] > 0 and html_escape_fallback['samples'] > 0:
            speedup = html_escape_fallback['mean_ns'] / html_escape_simd['mean_ns']
            validation_results['html_escape_speedup'] = speedup
            print(f"   SIMD: {html_escape_simd['mean_ns']:.0f} ns")
            print(f"   Fallback: {html_escape_fallback['mean_ns']:.0f} ns")
            print(f"   Speedup: {speedup:.2f}x")
            
            if speedup >= 1.5:
                print("   ✅ Significant improvement achieved!")
            else:
                print("   ⚠️  Improvement is marginal")
        
        # 2. レンダラーのパフォーマンス比較
        print("\n2. Renderer Performance Comparison")
        renderer_simd = self.run_benchmark("bench_enhanced_html_renderer")
        renderer_fallback = self.run_benchmark("bench_html_renderer")
        
        # 3. パターン検索のパフォーマンス比較
        print("\n3. Pattern Search Performance Comparison")
        pattern_simd = self.run_benchmark("bench_enhanced_simd_features")
        
        # 4. 実世界のMarkdownファイルでのテスト
        print("\n4. Real-world Markdown Performance")
        real_world_simd = self.run_benchmark("bench_performance_regression")
        
        return validation_results
    
    def generate_performance_report(self, results: Dict[str, Any]) -> str:
        """パフォーマンス検証レポートを生成"""
        report = []
        report.append("🚀 LightningMD SIMD Performance Validation Report")
        report.append("=" * 60)
        report.append("")
        
        # 実行環境情報
        report.append("📋 Test Environment")
        report.append("-" * 20)
        try:
            # システム情報を取得
            import platform
            report.append(f"Platform: {platform.platform()}")
            report.append(f"Architecture: {platform.architecture()[0]}")
            report.append(f"Processor: {platform.processor()}")
            report.append(f"Python: {platform.python_version()}")
        except:
            report.append("System information not available")
        report.append("")
        
        # パフォーマンス結果
        report.append("📊 Performance Results")
        report.append("-" * 22)
        
        total_improvements = []
        
        if 'html_escape_speedup' in results:
            speedup = results['html_escape_speedup']
            total_improvements.append(speedup)
            report.append(f"HTML Escape Speedup: {speedup:.2f}x")
            
            if speedup >= 3.0:
                report.append("  🎯 Target 3x+ improvement achieved!")
            elif speedup >= 2.0:
                report.append("  ✅ Good improvement achieved")
            elif speedup >= 1.5:
                report.append("  ⚠️  Moderate improvement")
            else:
                report.append("  ❌ Insufficient improvement")
        
        # 全体的な評価
        report.append("")
        report.append("🎯 Overall Assessment")
        report.append("-" * 20)
        
        if total_improvements:
            avg_improvement = statistics.mean(total_improvements)
            report.append(f"Average Speedup: {avg_improvement:.2f}x")
            
            if avg_improvement >= 3.0:
                report.append("✅ EXCELLENT: Target 3-5x improvement achieved!")
                grade = "A+"
            elif avg_improvement >= 2.0:
                report.append("✅ GOOD: Significant improvement achieved")
                grade = "A"
            elif avg_improvement >= 1.5:
                report.append("⚠️  FAIR: Moderate improvement")
                grade = "B"
            else:
                report.append("❌ POOR: Insufficient improvement")
                grade = "C"
                
            report.append(f"Performance Grade: {grade}")
        else:
            report.append("❌ No valid performance measurements obtained")
            grade = "F"
        
        # 推奨事項
        report.append("")
        report.append("💡 Recommendations")
        report.append("-" * 18)
        
        if grade in ["A+", "A"]:
            report.append("- Performance targets achieved successfully")
            report.append("- Consider documenting optimal use cases")
            report.append("- Monitor performance regressions in future updates")
        elif grade == "B":
            report.append("- Investigate additional optimization opportunities")
            report.append("- Consider tuning SIMD chunk sizes")
            report.append("- Profile hot paths for further improvements")
        else:
            report.append("- Review SIMD implementation for correctness")
            report.append("- Check compiler optimization settings")
            report.append("- Verify target architecture SIMD support")
            report.append("- Consider alternative optimization strategies")
        
        return "\n".join(report)
    
    def run_comprehensive_validation(self) -> None:
        """包括的なパフォーマンス検証を実行"""
        print("🔍 Starting Comprehensive SIMD Performance Validation")
        print("=" * 60)
        
        start_time = time.time()
        
        # パフォーマンス検証を実行
        results = self.validate_performance_improvement()
        
        # レポートを生成
        report = self.generate_performance_report(results)
        
        # レポートを保存
        report_file = self.project_root / "benchmark_results" / f"simd_validation_{int(time.time())}.md"
        report_file.parent.mkdir(exist_ok=True)
        
        with open(report_file, 'w') as f:
            f.write(report)
        
        # 結果を表示
        print("\n" + report)
        
        end_time = time.time()
        print(f"\n⏱️  Total validation time: {end_time - start_time:.2f} seconds")
        print(f"📝 Report saved to: {report_file}")

def main():
    parser = argparse.ArgumentParser(description="SIMD Performance Validation for LightningMD")
    parser.add_argument("--project-root", type=Path, default=Path.cwd(),
                       help="Path to LightningMD project root")
    parser.add_argument("--iterations", type=int, default=5,
                       help="Number of benchmark iterations")
    
    args = parser.parse_args()
    
    validator = SIMDPerformanceValidator(args.project_root)
    validator.run_comprehensive_validation()

if __name__ == "__main__":
    main()