#!/usr/bin/env python3
"""
Content Security Policy (CSP) Validation Script for LightningMD
Validates CSP implementations for security best practices.
"""

import re
import sys
import json
from pathlib import Path
from typing import Dict, List, Set, Optional, Tuple
from dataclasses import dataclass

@dataclass
class CSPDirective:
    """Represents a CSP directive with its sources."""
    name: str
    sources: List[str]
    raw_value: str

@dataclass
class CSPViolation:
    """Represents a CSP validation violation."""
    severity: str
    directive: str
    source: Optional[str]
    message: str
    recommendation: str
    file_path: str
    line_number: Optional[int] = None

class CSPValidator:
    """Validates Content Security Policy configurations."""
    
    def __init__(self):
        self.violations = []
        
        # Define security best practices
        self.dangerous_sources = {
            "'unsafe-inline'": {
                'severity': 'critical',
                'message': 'unsafe-inline allows execution of inline scripts/styles',
                'recommendation': 'Use nonces, hashes, or strict-dynamic instead'
            },
            "'unsafe-eval'": {
                'severity': 'critical',
                'message': 'unsafe-eval allows eval() and similar functions',
                'recommendation': 'Remove unsafe-eval and avoid dynamic code execution'
            },
            "*": {
                'severity': 'high',
                'message': 'Wildcard (*) allows resources from any domain',
                'recommendation': 'Specify exact domains or use \'self\''
            },
            "data:": {
                'severity': 'medium',
                'message': 'data: URIs can be used for XSS attacks',
                'recommendation': 'Use specific data: schemes or avoid data: URIs'
            },
            "'unsafe-hashes'": {
                'severity': 'medium',
                'message': 'unsafe-hashes reduces CSP effectiveness',
                'recommendation': 'Use specific hashes or nonces instead'
            }
        }
        
        self.required_directives = {
            'default-src': {
                'severity': 'high',
                'message': 'default-src should be defined as fallback',
                'recommendation': 'Add default-src \'self\' or \'none\''
            },
            'script-src': {
                'severity': 'critical',
                'message': 'script-src should be explicitly defined',
                'recommendation': 'Add script-src directive to control script execution'
            },
            'object-src': {
                'severity': 'medium',
                'message': 'object-src should be set to \'none\'',
                'recommendation': 'Add object-src \'none\' to prevent plugin execution'
            },
            'base-uri': {
                'severity': 'medium',
                'message': 'base-uri should be restricted',
                'recommendation': 'Add base-uri \'self\' to prevent base tag injection'
            }
        }
        
        self.http_pattern = re.compile(r'https?://[^"\s]+')
        self.csp_header_patterns = [
            re.compile(r'content-security-policy["\']?\s*[:=]\s*["\']([^"\']+)["\']', re.IGNORECASE),
            re.compile(r'csp["\']?\s*[:=]\s*["\']([^"\']+)["\']', re.IGNORECASE),
            re.compile(r'Content-Security-Policy["\']?\s*[:=]\s*["\']([^"\']+)["\']', re.IGNORECASE),
        ]
    
    def parse_csp(self, csp_string: str) -> List[CSPDirective]:
        """Parse a CSP string into directives."""
        directives = []
        
        # Split by semicolon and clean up
        directive_parts = [part.strip() for part in csp_string.split(';') if part.strip()]
        
        for part in directive_parts:
            # Split directive name from sources
            tokens = part.split()
            if not tokens:
                continue
                
            directive_name = tokens[0].lower()
            sources = tokens[1:] if len(tokens) > 1 else []
            
            directives.append(CSPDirective(
                name=directive_name,
                sources=sources,
                raw_value=part
            ))
        
        return directives
    
    def validate_directive_sources(self, directive: CSPDirective, file_path: str) -> None:
        """Validate sources within a CSP directive."""
        for source in directive.sources:
            # Check for dangerous sources
            for dangerous_source, info in self.dangerous_sources.items():
                if dangerous_source in source:
                    self.violations.append(CSPViolation(
                        severity=info['severity'],
                        directive=directive.name,
                        source=source,
                        message=f"{directive.name}: {info['message']}",
                        recommendation=info['recommendation'],
                        file_path=file_path
                    ))
            
            # Check for HTTP sources (should be HTTPS)
            if source.startswith('http://'):
                self.violations.append(CSPViolation(
                    severity='medium',
                    directive=directive.name,
                    source=source,
                    message=f"{directive.name}: HTTP source should use HTTPS",
                    recommendation="Replace HTTP URLs with HTTPS versions",
                    file_path=file_path
                ))
            
            # Check for overly permissive sources
            if source.startswith('*.'):
                domain = source[2:]  # Remove *.
                if len(domain.split('.')) < 2:  # Top-level domain wildcard
                    self.violations.append(CSPViolation(
                        severity='high',
                        directive=directive.name,
                        source=source,
                        message=f"{directive.name}: Overly permissive wildcard subdomain",
                        recommendation="Use specific subdomains or \'self\'",
                        file_path=file_path
                    ))
    
    def validate_csp_completeness(self, directives: List[CSPDirective], file_path: str) -> None:
        """Validate that CSP includes required directives."""
        present_directives = {d.name for d in directives}
        
        for directive_name, info in self.required_directives.items():
            if directive_name not in present_directives:
                self.violations.append(CSPViolation(
                    severity=info['severity'],
                    directive=directive_name,
                    source=None,
                    message=f"Missing required directive: {directive_name}",
                    recommendation=info['recommendation'],
                    file_path=file_path
                ))
    
    def validate_directive_logic(self, directives: List[CSPDirective], file_path: str) -> None:
        """Validate logical consistency between directives."""
        directive_map = {d.name: d for d in directives}
        
        # Check if script-src is more permissive than default-src
        if 'default-src' in directive_map and 'script-src' in directive_map:
            default_sources = set(directive_map['default-src'].sources)
            script_sources = set(directive_map['script-src'].sources)
            
            # If script-src contains unsafe-inline but default-src doesn't
            if "'unsafe-inline'" in script_sources and "'unsafe-inline'" not in default_sources:
                if "'self'" in default_sources or "'none'" in default_sources:
                    self.violations.append(CSPViolation(
                        severity='high',
                        directive='script-src',
                        source="'unsafe-inline'",
                        message="script-src is more permissive than default-src",
                        recommendation="Make script-src consistent with default-src security level",
                        file_path=file_path
                    ))
        
        # Check for conflicting directives
        if 'object-src' in directive_map:
            object_sources = directive_map['object-src'].sources
            if "'none'" not in object_sources and len(object_sources) > 0:
                if any(source not in ["'self'", "'none'"] for source in object_sources):
                    self.violations.append(CSPViolation(
                        severity='medium',
                        directive='object-src',
                        source=None,
                        message="object-src should typically be 'none' for security",
                        recommendation="Set object-src to 'none' unless plugins are required",
                        file_path=file_path
                    ))
    
    def find_csp_in_file(self, file_path: Path) -> List[Tuple[str, int]]:
        """Find CSP declarations in a file."""
        csp_declarations = []
        
        try:
            with open(file_path, 'r', encoding='utf-8', errors='ignore') as f:
                for line_num, line in enumerate(f, 1):
                    for pattern in self.csp_header_patterns:
                        match = pattern.search(line)
                        if match:
                            csp_declarations.append((match.group(1), line_num))
        except Exception as e:
            print(f"Warning: Could not read {file_path}: {e}")
        
        return csp_declarations
    
    def validate_file(self, file_path: Path) -> None:
        """Validate CSP in a single file."""
        csp_declarations = self.find_csp_in_file(file_path)
        
        for csp_string, line_num in csp_declarations:
            # Parse the CSP
            directives = self.parse_csp(csp_string)
            
            if not directives:
                self.violations.append(CSPViolation(
                    severity='high',
                    directive='',
                    source=None,
                    message="Empty or invalid CSP declaration",
                    recommendation="Provide a valid CSP with appropriate directives",
                    file_path=str(file_path),
                    line_number=line_num
                ))
                continue
            
            # Validate individual directive sources
            for directive in directives:
                self.validate_directive_sources(directive, str(file_path))
            
            # Validate CSP completeness
            self.validate_csp_completeness(directives, str(file_path))
            
            # Validate directive logic
            self.validate_directive_logic(directives, str(file_path))
    
    def scan_directory(self, directory: Path) -> None:
        """Scan all relevant files in a directory for CSP."""
        file_patterns = ['*.rs', '*.html', '*.js', '*.ts', '*.toml', '*.yaml', '*.yml']
        
        for pattern in file_patterns:
            for file_path in directory.rglob(pattern):
                # Skip target and node_modules directories
                if any(part in ['target', 'node_modules', '.git'] for part in file_path.parts):
                    continue
                
                self.validate_file(file_path)
    
    def generate_report(self) -> Dict:
        """Generate a comprehensive CSP validation report."""
        # Categorize violations by severity
        critical = [v for v in self.violations if v.severity == 'critical']
        high = [v for v in self.violations if v.severity == 'high']
        medium = [v for v in self.violations if v.severity == 'medium']
        low = [v for v in self.violations if v.severity == 'low']
        
        # Generate recommendations
        recommendations = self._generate_recommendations()
        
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
            'recommendations': recommendations,
            'best_practices': self._get_best_practices()
        }
    
    def _generate_recommendations(self) -> List[str]:
        """Generate specific recommendations based on violations."""
        recommendations = []
        
        # Count violation types
        violation_types = {}
        for violation in self.violations:
            key = f"{violation.directive}_{violation.source}"
            violation_types[key] = violation_types.get(key, 0) + 1
        
        # Generate specific recommendations
        if any('unsafe-inline' in v.source or '' for v in self.violations if v.source):
            recommendations.append("Replace 'unsafe-inline' with nonces or hashes")
        
        if any('unsafe-eval' in v.source or '' for v in self.violations if v.source):
            recommendations.append("Remove 'unsafe-eval' and avoid dynamic code execution")
        
        if any(v.directive == 'script-src' for v in self.violations):
            recommendations.append("Implement strict script-src policy")
        
        if any('*' in v.source or '' for v in self.violations if v.source):
            recommendations.append("Replace wildcard sources with specific domains")
        
        # General recommendations
        recommendations.extend([
            "Implement comprehensive CSP covering all resource types",
            "Use 'strict-dynamic' for modern browsers when possible",
            "Test CSP in report-only mode before enforcement",
            "Monitor CSP violation reports",
            "Regularly audit and update CSP policies"
        ])
        
        return list(set(recommendations))  # Remove duplicates
    
    def _get_best_practices(self) -> List[str]:
        """Get list of CSP best practices."""
        return [
            "Use 'self' as the primary source for most directives",
            "Set object-src to 'none' to prevent plugin execution",
            "Avoid 'unsafe-inline' and 'unsafe-eval' in production",
            "Use nonces or hashes for inline scripts/styles",
            "Implement 'strict-dynamic' for script loading",
            "Set base-uri to 'self' to prevent base tag injection",
            "Use report-uri or report-to for violation monitoring",
            "Regularly test CSP with browser developer tools",
            "Keep CSP as restrictive as possible while maintaining functionality",
            "Use HTTPS-only sources in production environments"
        ]
    
    def print_report(self, report: Dict) -> None:
        """Print a formatted CSP validation report."""
        print("=" * 60)
        print("Content Security Policy Validation Report")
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
                    print(f"  📁 {violation.file_path}")
                    if violation.line_number:
                        print(f"     📍 Line {violation.line_number}")
                    print(f"     ⚠️  {violation.message}")
                    print(f"     💡 {violation.recommendation}")
                    if violation.source:
                        print(f"     🎯 Source: {violation.source}")
                    print()
        
        # Print recommendations
        if report['recommendations']:
            print("\nRecommendations:")
            for i, rec in enumerate(report['recommendations'], 1):
                print(f"  {i}. {rec}")
        
        # Print best practices
        print("\nCSP Best Practices:")
        for i, practice in enumerate(report['best_practices'], 1):
            print(f"  {i}. {practice}")
        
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
    validator = CSPValidator()
    
    # Scan the project
    print(f"Scanning {project_root} for CSP implementations...")
    validator.scan_directory(project_root)
    
    # Generate and print report
    report = validator.generate_report()
    validator.print_report(report)
    
    # Exit with appropriate code
    critical_count = report['summary']['critical']
    high_count = report['summary']['high']
    
    if critical_count > 0:
        print(f"\n❌ CSP validation failed: {critical_count} critical violations found")
        sys.exit(1)
    elif high_count > 0:
        print(f"\n⚠️  CSP validation warning: {high_count} high-severity violations found")
        sys.exit(0)  # Don't fail pre-commit for high-severity issues
    else:
        print("\n✅ CSP validation passed")
        sys.exit(0)


if __name__ == "__main__":
    main()