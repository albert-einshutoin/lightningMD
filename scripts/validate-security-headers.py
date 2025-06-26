#!/usr/bin/env python3
"""
Security Headers Validation Script for LightningMD
Validates that proper security headers are implemented in the codebase.
"""

import re
import sys
import os
import json
from pathlib import Path
from typing import Dict, List, Set, Optional

class SecurityHeaderValidator:
    """Validates security headers in code and configuration files."""
    
    def __init__(self):
        self.required_headers = {
            'Content-Security-Policy': {
                'description': 'Prevents XSS and other injection attacks',
                'severity': 'critical',
                'patterns': [
                    r'content-security-policy',
                    r'csp',
                    r'script-src',
                    r'style-src'
                ]
            },
            'X-Content-Type-Options': {
                'description': 'Prevents MIME type sniffing',
                'severity': 'high',
                'patterns': [
                    r'x-content-type-options',
                    r'nosniff'
                ]
            },
            'X-Frame-Options': {
                'description': 'Prevents clickjacking attacks',
                'severity': 'high',
                'patterns': [
                    r'x-frame-options',
                    r'deny',
                    r'sameorigin'
                ]
            },
            'X-XSS-Protection': {
                'description': 'Enables XSS filtering',
                'severity': 'medium',
                'patterns': [
                    r'x-xss-protection',
                    r'1;\s*mode=block'
                ]
            },
            'Strict-Transport-Security': {
                'description': 'Enforces HTTPS connections',
                'severity': 'high',
                'patterns': [
                    r'strict-transport-security',
                    r'max-age=',
                    r'includeSubDomains'
                ]
            },
            'Referrer-Policy': {
                'description': 'Controls referrer information',
                'severity': 'medium',
                'patterns': [
                    r'referrer-policy',
                    r'strict-origin-when-cross-origin',
                    r'no-referrer'
                ]
            },
            'Permissions-Policy': {
                'description': 'Controls browser features',
                'severity': 'medium',
                'patterns': [
                    r'permissions-policy',
                    r'feature-policy',
                    r'geolocation=',
                    r'microphone='
                ]
            }
        }
        
        self.insecure_patterns = {
            'unsafe-inline': {
                'description': 'Allows inline scripts/styles (security risk)',
                'severity': 'critical',
                'pattern': r"'unsafe-inline'"
            },
            'unsafe-eval': {
                'description': 'Allows eval() function (security risk)',
                'severity': 'critical',
                'pattern': r"'unsafe-eval'"
            },
            'wildcard-source': {
                'description': 'Wildcard source allows any domain',
                'severity': 'high',
                'pattern': r'"\*"'
            },
            'http-source': {
                'description': 'HTTP sources in CSP (should use HTTPS)',
                'severity': 'medium',
                'pattern': r'http://[^"\s]+'
            }
        }
        
        self.violations = []
        
    def scan_file(self, file_path: Path) -> None:
        """Scan a single file for security header implementations."""
        try:
            with open(file_path, 'r', encoding='utf-8', errors='ignore') as f:
                content = f.read().lower()
                
            # Check for required headers
            self._check_required_headers(file_path, content)
            
            # Check for insecure patterns
            self._check_insecure_patterns(file_path, content)
            
        except Exception as e:
            self.violations.append({
                'file': str(file_path),
                'type': 'error',
                'severity': 'medium',
                'message': f'Error reading file: {e}'
            })
    
    def _check_required_headers(self, file_path: Path, content: str) -> None:
        """Check if required security headers are implemented."""
        file_str = str(file_path)
        
        # Only check Rust files for header implementation
        if not file_str.endswith('.rs'):
            return
            
        found_headers = set()
        
        for header_name, header_info in self.required_headers.items():
            for pattern in header_info['patterns']:
                if re.search(pattern, content, re.IGNORECASE):
                    found_headers.add(header_name)
                    break
        
        # Check if this file should implement headers (look for HTTP response patterns)
        implements_http = any(pattern in content for pattern in [
            'http', 'header', 'response', 'server', 'web', 'wasm'
        ])
        
        if implements_http:
            missing_headers = set(self.required_headers.keys()) - found_headers
            
            for header in missing_headers:
                severity = self.required_headers[header]['severity']
                if severity in ['critical', 'high']:  # Only report critical/high for missing headers
                    self.violations.append({
                        'file': str(file_path),
                        'type': 'missing_header',
                        'severity': severity,
                        'header': header,
                        'message': f'Missing security header: {header}',
                        'description': self.required_headers[header]['description']
                    })
    
    def _check_insecure_patterns(self, file_path: Path, content: str) -> None:
        """Check for insecure patterns in security headers."""
        for pattern_name, pattern_info in self.insecure_patterns.items():
            if re.search(pattern_info['pattern'], content, re.IGNORECASE):
                self.violations.append({
                    'file': str(file_path),
                    'type': 'insecure_pattern',
                    'severity': pattern_info['severity'],
                    'pattern': pattern_name,
                    'message': f'Insecure pattern detected: {pattern_name}',
                    'description': pattern_info['description']
                })
    
    def scan_directory(self, directory: Path) -> None:
        """Scan all relevant files in a directory."""
        file_patterns = ['*.rs', '*.html', '*.js', '*.ts']
        
        for pattern in file_patterns:
            for file_path in directory.rglob(pattern):
                # Skip target and node_modules directories
                if any(part in ['target', 'node_modules', '.git'] for part in file_path.parts):
                    continue
                    
                self.scan_file(file_path)
    
    def generate_report(self) -> Dict:
        """Generate a comprehensive security header report."""
        # Categorize violations by severity
        critical = [v for v in self.violations if v['severity'] == 'critical']
        high = [v for v in self.violations if v['severity'] == 'high']
        medium = [v for v in self.violations if v['severity'] == 'medium']
        low = [v for v in self.violations if v['severity'] == 'low']
        
        return {
            'summary': {
                'total_violations': len(self.violations),
                'critical': len(critical),
                'high': len(high),
                'medium': len(medium),
                'low': len(low)
            },
            'violations': {
                'critical': critical,
                'high': high,
                'medium': medium,
                'low': low
            },
            'recommendations': self._generate_recommendations()
        }
    
    def _generate_recommendations(self) -> List[str]:
        """Generate security recommendations based on findings."""
        recommendations = []
        
        # Count violation types
        missing_headers = set()
        insecure_patterns = set()
        
        for violation in self.violations:
            if violation['type'] == 'missing_header':
                missing_headers.add(violation['header'])
            elif violation['type'] == 'insecure_pattern':
                insecure_patterns.add(violation['pattern'])
        
        # Generate specific recommendations
        if missing_headers:
            recommendations.append(
                f"Implement missing security headers: {', '.join(missing_headers)}"
            )
        
        if 'unsafe-inline' in insecure_patterns:
            recommendations.append(
                "Replace 'unsafe-inline' with nonces or hashes in CSP"
            )
        
        if 'unsafe-eval' in insecure_patterns:
            recommendations.append(
                "Remove 'unsafe-eval' from CSP and avoid dynamic code execution"
            )
        
        if 'wildcard-source' in insecure_patterns:
            recommendations.append(
                "Replace wildcard sources with specific trusted domains"
            )
        
        if 'http-source' in insecure_patterns:
            recommendations.append(
                "Replace HTTP sources with HTTPS in security policies"
            )
        
        # General recommendations
        recommendations.extend([
            "Implement comprehensive Content Security Policy",
            "Use HTTPS-only sources in security headers",
            "Test security headers with online analyzers",
            "Implement security header unit tests",
            "Review and update security headers regularly"
        ])
        
        return recommendations
    
    def print_report(self, report: Dict) -> None:
        """Print a formatted security header report."""
        print("=" * 60)
        print("Security Headers Validation Report")
        print("=" * 60)
        
        summary = report['summary']
        print(f"\nSummary:")
        print(f"  Total Violations: {summary['total_violations']}")
        print(f"  Critical: {summary['critical']}")
        print(f"  High: {summary['high']}")
        print(f"  Medium: {summary['medium']}")
        print(f"  Low: {summary['low']}")
        
        # Print violations by severity
        for severity in ['critical', 'high', 'medium', 'low']:
            violations = report['violations'][severity]
            if violations:
                print(f"\n{severity.upper()} Violations:")
                for violation in violations:
                    print(f"  📁 {violation['file']}")
                    print(f"     ⚠️  {violation['message']}")
                    if 'description' in violation:
                        print(f"     💡 {violation['description']}")
                    print()
        
        # Print recommendations
        print("\nRecommendations:")
        for i, rec in enumerate(report['recommendations'], 1):
            print(f"  {i}. {rec}")
        
        print("\n" + "=" * 60)


def main():
    """Main execution function."""
    # Parse command line arguments
    if len(sys.argv) > 1:
        project_root = Path(sys.argv[1])
    else:
        project_root = Path.cwd()
    
    if not project_root.exists():
        print(f"Error: Directory {project_root} does not exist")
        sys.exit(1)
    
    # Initialize validator
    validator = SecurityHeaderValidator()
    
    # Scan the project
    print(f"Scanning {project_root} for security header implementations...")
    validator.scan_directory(project_root)
    
    # Generate and print report
    report = validator.generate_report()
    validator.print_report(report)
    
    # Exit with appropriate code
    critical_count = report['summary']['critical']
    high_count = report['summary']['high']
    
    if critical_count > 0:
        print(f"\n❌ Validation failed: {critical_count} critical violations found")
        sys.exit(1)
    elif high_count > 0:
        print(f"\n⚠️  Validation warning: {high_count} high-severity violations found")
        sys.exit(0)  # Don't fail pre-commit for high-severity issues
    else:
        print("\n✅ Security headers validation passed")
        sys.exit(0)


if __name__ == "__main__":
    main()