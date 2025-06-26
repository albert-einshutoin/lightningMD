# Security Policy

## Supported Versions

We provide security updates for the following versions of LightningMD:

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |
| < 0.1   | :x:                |

## Reporting a Vulnerability

The LightningMD team takes security vulnerabilities seriously. If you discover a security vulnerability, please report it privately to help us resolve it quickly and responsibly.

### How to Report

**Please do NOT report security vulnerabilities through public GitHub issues.**

Instead, please use one of these methods:

1. **GitHub Security Advisories** (Preferred)
   - Go to [Security Advisories](https://github.com/lightning-md/lightning-md/security/advisories)
   - Click "Report a vulnerability"
   - Fill out the form with details

2. **Email**
   - Send an email to: security@lightning-md.org
   - Include "SECURITY" in the subject line

### What to Include

Please include the following information in your report:

- **Description**: A clear description of the vulnerability
- **Impact**: What the vulnerability allows an attacker to do
- **Reproduction**: Step-by-step instructions to reproduce the issue
- **Affected Versions**: Which versions of LightningMD are affected
- **Environment**: Platform, OS, browser (if applicable)
- **Proof of Concept**: Minimal code example demonstrating the vulnerability
- **Suggested Fix**: If you have ideas for how to fix the issue

### Example Vulnerability Report

```
Subject: SECURITY - XSS vulnerability in HTML rendering

Description:
LightningMD does not properly escape user input in HTML attributes, allowing XSS attacks.

Impact:
An attacker can inject malicious JavaScript that executes in users' browsers when they view the generated HTML.

Reproduction:
1. Create a markdown file with: [link](javascript:alert('XSS'))  
2. Convert to HTML with LightningMD
3. Open the HTML file in a browser
4. JavaScript executes when clicking the link

Affected Versions: 0.1.0 and earlier
Environment: All platforms, all browsers
```

## Response Timeline

- **Acknowledgment**: We aim to acknowledge receipt within 24 hours
- **Initial Assessment**: We will provide an initial assessment within 72 hours
- **Status Updates**: We will provide regular updates on our progress
- **Resolution**: We aim to resolve critical vulnerabilities within 7 days

## Security Measures

LightningMD implements several security measures:

### Input Sanitization
- HTML output is properly escaped to prevent XSS attacks
- Dangerous HTML tags and attributes are filtered
- URL validation prevents javascript: and data: URI schemes

### WASM Security
- WebAssembly builds use security-focused compilation flags
- WASM modules run in sandboxed environments
- Memory safety is ensured through Rust's ownership system

### Dependency Management
- Regular security audits using `cargo audit`
- Automated dependency updates via Dependabot
- Minimal dependency tree to reduce attack surface

### CI/CD Security
- Automated security scanning in all pull requests
- Secret scanning to prevent credential leaks
- Code signing for release artifacts

## Vulnerability Types

We are particularly interested in vulnerabilities related to:

### High Priority
- **Cross-Site Scripting (XSS)**: Injection attacks through HTML output
- **Code Injection**: Arbitrary code execution vulnerabilities
- **Path Traversal**: Unauthorized file system access
- **Denial of Service**: Resource exhaustion attacks
- **Memory Safety**: Buffer overflows, use-after-free

### Medium Priority
- **Information Disclosure**: Unauthorized information access
- **Privilege Escalation**: Gaining higher permissions
- **WASM Sandbox Escape**: Breaking out of WebAssembly sandbox

### Low Priority
- **Dependency Vulnerabilities**: Issues in third-party dependencies
- **Configuration Issues**: Insecure default configurations

## Security Best Practices for Users

### CLI Usage
- Validate input files from untrusted sources
- Use appropriate file permissions for output files
- Keep LightningMD updated to the latest version

### WASM Usage
- Validate markdown input from untrusted sources
- Sanitize HTML output if displaying user-generated content
- Use Content Security Policy (CSP) headers

### Library Usage
- Enable security features in your configuration
- Validate all inputs before processing
- Handle errors appropriately to avoid information leaks

## Coordinated Disclosure

We follow responsible disclosure practices:

1. **Private Disclosure**: Report vulnerabilities privately first
2. **Coordinated Fix**: We work with reporters to develop fixes
3. **Public Disclosure**: Details are published after fixes are available
4. **Credit**: We credit security researchers (unless they prefer anonymity)

## Security Advisories

Published security advisories can be found at:
- [GitHub Security Advisories](https://github.com/lightning-md/lightning-md/security/advisories)
- [CVE Database](https://cve.mitre.org/) (for assigned CVEs)

## Hall of Fame

We maintain a hall of fame for security researchers who have helped improve LightningMD's security:

<!-- This section will be updated as we receive reports -->

*No reports received yet - be the first!*

## Contact

For questions about this security policy, please contact:
- Email: security@lightning-md.org
- GitHub: [@lightning-md/security-team](https://github.com/orgs/lightning-md/teams/security-team)

---

*This security policy is effective as of [date] and may be updated periodically.*