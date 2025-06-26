# LightningMD CI/CD Pipeline

This directory contains the complete CI/CD pipeline configuration for LightningMD, including GitHub Actions workflows, issue templates, and automation tools.

## 📋 Overview

The CI/CD pipeline provides:

- **Continuous Integration**: Multi-platform testing, code quality checks, and security scanning
- **Release Automation**: Automated versioning, building, and publishing
- **Security**: Comprehensive security auditing and vulnerability scanning
- **Performance**: Automated benchmarking and regression detection
- **Documentation**: Automated documentation building and deployment
- **Maintenance**: Automated dependency updates and issue management

## 🔄 Workflows

### Core Workflows

#### 1. Continuous Integration (`ci.yml`)
- **Triggers**: Push/PR to main branches, daily schedule
- **Features**:
  - Multi-platform testing (Linux, macOS, Windows)
  - Multiple Rust versions (stable, beta, nightly)
  - Code formatting and linting (rustfmt, clippy)
  - WebAssembly build validation
  - Test coverage reporting
  - Feature combination testing
  - Cross-compilation verification
  - MSRV (Minimum Supported Rust Version) checks

#### 2. Release Automation (`release.yml`)
- **Triggers**: Git tags (v*), manual dispatch
- **Features**:
  - Automated changelog generation
  - Multi-platform binary builds
  - WASM package publishing to NPM
  - Crates.io publishing
  - Docker image building and pushing
  - GitHub release creation with assets

#### 3. Security Audit (`security.yml`)
- **Triggers**: Push/PR, daily schedule, manual dispatch
- **Features**:
  - Cargo audit for dependency vulnerabilities
  - License compatibility checking
  - WASM security analysis
  - CodeQL static analysis
  - Semgrep security scanning
  - Supply chain security with cargo-deny
  - Secret scanning with TruffleHog

#### 4. Performance Benchmarking (`benchmark.yml`)
- **Triggers**: Push/PR, weekly schedule, manual dispatch
- **Features**:
  - Rust criterion benchmarks
  - CLI performance testing with hyperfine
  - WASM performance benchmarks
  - Memory usage profiling with Valgrind
  - Parser comparison benchmarks
  - Performance regression detection

#### 5. Documentation (`docs.yml`)
- **Triggers**: Push/PR affecting docs or source, manual dispatch
- **Features**:
  - Rust API documentation building
  - Markdown linting and link checking
  - Documentation accessibility testing
  - Performance auditing with Lighthouse
  - GitHub Pages deployment

### Configuration Files

#### Dependabot (`dependabot.yml`)
- **Ecosystems**: Cargo, npm, GitHub Actions, Docker
- **Schedule**: Weekly updates on Mondays
- **Features**:
  - Grouped dependency updates
  - Ignore policies for major versions
  - Automatic labeling and assignment

## 📝 Templates

### Issue Templates

#### Bug Report (`ISSUE_TEMPLATE/bug_report.yml`)
- Structured form for bug reporting
- Environment and reproduction information
- Sample input/output collection
- Pre-submission checklist

#### Feature Request (`ISSUE_TEMPLATE/feature_request.yml`)
- Detailed feature proposal form
- Use case and priority assessment
- Implementation complexity estimation
- Contribution interest tracking

#### Performance Issue (`ISSUE_TEMPLATE/performance_issue.yml`)
- Performance problem reporting
- Benchmarking data collection
- Comparison with other tools
- Profiling information gathering

#### Configuration (`ISSUE_TEMPLATE/config.yml`)
- Links to documentation and discussions
- Security vulnerability reporting guidance
- Blank issues disabled for better organization

### Pull Request Template (`PULL_REQUEST_TEMPLATE.md`)
- Comprehensive PR description format
- Testing and compatibility checklists
- Breaking change documentation
- Security consideration assessment

## 🔒 Security Policy (`SECURITY.md`)
- Supported versions matrix
- Private vulnerability reporting process
- Response timeline commitments
- Security best practices for users
- Coordinated disclosure policy

## 🐳 Docker Support (`../Dockerfile`)
- Multi-stage build for optimized images
- Security-focused runtime environment
- Non-root user execution
- Health checks and proper labeling

## 🛠️ Required Secrets

To fully utilize the CI/CD pipeline, configure these GitHub secrets:

### Required
- `GITHUB_TOKEN`: Automatically provided by GitHub
- `CARGO_REGISTRY_TOKEN`: For publishing to crates.io
- `NPM_TOKEN`: For publishing WASM package to npm

### Optional
- `CODECOV_TOKEN`: For coverage reporting
- `SEMGREP_APP_TOKEN`: For enhanced security scanning
- `DOCKER_USERNAME`: For Docker Hub publishing
- `DOCKER_PASSWORD`: For Docker Hub publishing

## 📊 Workflow Status

| Workflow | Badge |
|----------|-------|
| CI | ![CI](https://github.com/lightning-md/lightning-md/workflows/Continuous%20Integration/badge.svg) |
| Security | ![Security](https://github.com/lightning-md/lightning-md/workflows/Security%20Audit/badge.svg) |
| Benchmarks | ![Benchmarks](https://github.com/lightning-md/lightning-md/workflows/Performance%20Benchmark/badge.svg) |
| Docs | ![Docs](https://github.com/lightning-md/lightning-md/workflows/Documentation/badge.svg) |

## 🚀 Usage

### Triggering Workflows

#### Manual Triggers
```bash
# Trigger security audit
gh workflow run security.yml

# Trigger benchmarks with comparison
gh workflow run benchmark.yml -f compare_with=v0.1.0

# Trigger release (requires tag)
git tag v0.1.1
git push origin v0.1.1
```

#### Release Process
1. Update `Cargo.toml` version
2. Update `CHANGELOG.md`
3. Create and push git tag: `git tag v0.1.1 && git push origin v0.1.1`
4. Release workflow automatically builds and publishes

### Monitoring

#### Performance Tracking
- Benchmark results are stored in GitHub Pages
- Performance regressions trigger alerts
- Memory usage is tracked over time

#### Security Monitoring
- Daily security scans
- Dependency vulnerability alerts
- Automated security updates via Dependabot

## 🔧 Customization

### Adding New Workflows
1. Create `.github/workflows/your-workflow.yml`
2. Follow existing patterns for caching and security
3. Add appropriate triggers and permissions
4. Update this README

### Modifying Templates
1. Edit files in `ISSUE_TEMPLATE/` or `PULL_REQUEST_TEMPLATE.md`
2. Test with GitHub's template preview
3. Update documentation as needed

### Adjusting Security Policies
1. Modify `security.yml` workflow
2. Update `SECURITY.md` policy
3. Configure appropriate secrets
4. Test with non-production repositories

## 📈 Best Practices

### Workflow Design
- Use caching for dependencies and build artifacts
- Implement proper error handling and cleanup
- Follow principle of least privilege for permissions
- Use matrix builds for multi-platform support

### Security
- Never expose secrets in workflow logs
- Use read-only tokens when possible
- Implement security scanning in all workflows
- Keep dependencies updated automatically

### Performance
- Cache aggressively but invalidate appropriately
- Use parallel jobs where possible
- Optimize for common use cases
- Monitor resource usage and costs

## 🆘 Troubleshooting

### Common Issues

#### Workflow Failures
- Check required secrets are configured
- Verify branch protection rules
- Review workflow permissions
- Check for rate limiting issues

#### Release Problems
- Ensure version numbers are properly formatted
- Check that all required tokens are valid
- Verify publishing permissions
- Review changelog generation

#### Security Scan Failures
- Review new vulnerabilities in dependencies
- Check for false positives in scanning tools
- Verify security policy compliance
- Update ignore lists if necessary

### Getting Help
- Check workflow run logs for detailed error messages
- Review GitHub Actions documentation
- Open an issue using the appropriate template
- Contact maintainers via discussions

## 📚 Additional Resources

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [Rust CI/CD Best Practices](https://doc.rust-lang.org/cargo/guide/continuous-integration.html)
- [WebAssembly CI/CD](https://rustwasm.github.io/wasm-pack/book/)
- [Security Best Practices](https://docs.github.com/en/actions/security-guides)

---

*This CI/CD pipeline is designed to grow with the project. Feel free to suggest improvements or report issues!*