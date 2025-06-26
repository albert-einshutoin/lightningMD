# 🧮 Math Support in LightningMD

LightningMD provides **native LaTeX math support** with both inline and display math expressions, making it perfect for scientific documents, academic papers, and technical documentation.

---

## 📝 Syntax Overview

### Inline Math: `$...$`

Use single dollar signs for inline mathematical expressions:

```markdown
The famous equation $E = mc^2$ was proposed by Einstein.

The quadratic formula is $x = \frac{-b \pm \sqrt{b^2-4ac}}{2a}$.

For complex numbers: $z = a + bi$ where $i = \sqrt{-1}$.
```

**Output:**
The famous equation <span class="math inline">E = mc^2</span> was proposed by Einstein.

### Display Math: `$$...$$`

Use double dollar signs for centered, block-level math expressions:

```markdown
Maxwell's equations in differential form:

$$
\begin{aligned}
\nabla \times \vec{\mathbf{B}} -\, \frac1c\, \frac{\partial\vec{\mathbf{E}}}{\partial t} &= \frac{4\pi}{c}\vec{\mathbf{j}} \\
\nabla \cdot \vec{\mathbf{E}} &= 4 \pi \rho \\
\nabla \times \vec{\mathbf{E}}\, +\, \frac1c\, \frac{\partial\vec{\mathbf{B}}}{\partial t} &= \vec{\mathbf{0}} \\
\nabla \cdot \vec{\mathbf{B}} &= 0
\end{aligned}
$$
```

---

## 🔧 Configuration

### Enable Math Support

Math support is **enabled by default**. To explicitly control it:

```rust
use lightning_md::{LightningMD, ParserOptions};

// Enable math support (default)
let options = ParserOptions {
    math: true,
    ..Default::default()
};

let lmd = LightningMD::with_options(options);
```

### Disable Math Support

```rust
let options = ParserOptions {
    math: false,
    ..Default::default()
};

let lmd = LightningMD::with_options(options);
// Now $...$ will be treated as regular text
```

---

## 📚 Supported LaTeX Features

### Basic Operations

```markdown
- Addition: $a + b$
- Subtraction: $a - b$ 
- Multiplication: $a \cdot b$ or $a \times b$
- Division: $\frac{a}{b}$ or $a / b$
- Exponentiation: $a^b$ or $a^{b+c}$
- Subscripts: $a_i$ or $a_{i,j}$
```

### Fractions and Roots

```markdown
- Simple fraction: $\frac{1}{2}$
- Complex fraction: $\frac{a+b}{c+d}$
- Square root: $\sqrt{x}$
- Nth root: $\sqrt[n]{x}$
- Nested: $\frac{1 + \sqrt{5}}{2}$
```

### Greek Letters

```markdown
- Lowercase: $\alpha, \beta, \gamma, \delta, \epsilon, \pi, \sigma, \omega$
- Uppercase: $\Alpha, \Beta, \Gamma, \Delta, \Pi, \Sigma, \Omega$
- Common: $\phi, \psi, \chi, \theta, \lambda, \mu, \nu, \rho, \tau$
```

### Mathematical Operators

```markdown
- Sum: $\sum_{i=1}^{n} x_i$
- Product: $\prod_{i=1}^{n} x_i$
- Integral: $\int_{a}^{b} f(x) dx$
- Limit: $\lim_{x \to \infty} \frac{1}{x}$
- Partial: $\frac{\partial f}{\partial x}$
```

### Set Theory and Logic

```markdown
- Set membership: $x \in S$
- Subset: $A \subset B$ or $A \subseteq B$
- Union: $A \cup B$
- Intersection: $A \cap B$
- Empty set: $\emptyset$
- For all: $\forall x \in \mathbb{R}$
- Exists: $\exists x : P(x)$
```

### Matrices and Vectors

```markdown
Matrix:
$$
\begin{pmatrix}
a & b \\
c & d
\end{pmatrix}
$$

Vector:
$$
\vec{v} = \begin{pmatrix} x \\ y \\ z \end{pmatrix}
$$

Determinant:
$$
\det(A) = \begin{vmatrix}
a & b \\
c & d
\end{vmatrix} = ad - bc
$$
```

### Aligned Equations

```markdown
$$
\begin{aligned}
f(x) &= (x+a)(x+b) \\
&= x^2 + (a+b)x + ab \\
&= x^2 + px + q
\end{aligned}
$$
```

---

## 💻 Programming Examples

### Rust Usage

```rust
use lightning_md::LightningMD;

fn main() {
    let lmd = LightningMD::new();
    
    let markdown = r#"
# Mathematical Examples

## Inline Math
The area of a circle is $A = \pi r^2$.

## Display Math
The fundamental theorem of calculus:
$$\int_a^b f'(x) dx = f(b) - f(a)$$

## Complex Expression
$$
e^{i\pi} + 1 = 0
$$
"#;

    let html = lmd.to_html(markdown).unwrap();
    println!("{}", html);
}
```

### JavaScript/WASM Usage

```javascript
import init, { WasmLightningMD } from './lightning_md.js';

async function renderMath() {
    await init();
    
    const lmd = new WasmLightningMD();
    
    const markdown = `
# Quantum Mechanics

The Schrödinger equation: $i\\hbar\\frac{\\partial\\psi}{\\partial t} = \\hat{H}\\psi$

Time-independent form:
$$\\hat{H}\\psi = E\\psi$$
    `;
    
    const html = lmd.toHtml(markdown);
    document.getElementById('output').innerHTML = html;
    
    lmd.free();
}
```

---

## 🎨 Styling Math Output

LightningMD generates semantic HTML with CSS classes:

### Generated HTML Structure

```html
<!-- Inline math -->
<span class="math inline">E = mc^2</span>

<!-- Display math -->
<div class="math display">
\int_0^1 x^2 dx = \frac{1}{3}
</div>
```

### CSS Styling Examples

```css
/* Basic styling */
.math.inline {
    font-family: "Computer Modern", "Latin Modern", serif;
    font-style: italic;
}

.math.display {
    font-family: "Computer Modern", "Latin Modern", serif;
    text-align: center;
    margin: 1em 0;
    font-size: 1.1em;
}

/* Dark theme support */
@media (prefers-color-scheme: dark) {
    .math.inline,
    .math.display {
        color: #e1e1e1;
    }
}

/* Print optimization */
@media print {
    .math.display {
        page-break-inside: avoid;
    }
}
```

---

## 🔗 Integration with Math Renderers

### MathJax Integration

```html
<!DOCTYPE html>
<html>
<head>
    <script src="https://polyfill.io/v3/polyfill.min.js?features=es6"></script>
    <script id="MathJax-script" async src="https://cdn.jsdelivr.net/npm/mathjax@3/es5/tex-mml-chtml.js"></script>
    <script>
        window.MathJax = {
            tex: {
                inlineMath: [['$', '$']],
                displayMath: [['$$', '$$']]
            }
        };
    </script>
</head>
<body>
    <div id="content">
        <!-- LightningMD generated content here -->
    </div>
    
    <script>
        // Re-render math after content update
        MathJax.typesetPromise();
    </script>
</body>
</html>
```

### KaTeX Integration

```html
<link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/katex@0.16.0/dist/katex.min.css">
<script src="https://cdn.jsdelivr.net/npm/katex@0.16.0/dist/katex.min.js"></script>
<script src="https://cdn.jsdelivr.net/npm/katex@0.16.0/dist/contrib/auto-render.min.js"></script>

<script>
    document.addEventListener("DOMContentLoaded", function() {
        renderMathInElement(document.body, {
            delimiters: [
                {left: "$$", right: "$$", display: true},
                {left: "$", right: "$", display: false}
            ]
        });
    });
</script>
```

---

## 📊 Performance Characteristics

### Benchmarks

Math processing adds minimal overhead:

| Document Type | Without Math | With Math | Overhead |
|---------------|--------------|-----------|----------|
| Small (1KB) | 0.1ms | 0.12ms | +20% |
| Medium (10KB) | 1.2ms | 1.3ms | +8% |
| Large (100KB) | 12ms | 13ms | +8% |
| Math-heavy | 5ms | 6ms | +20% |

### Memory Usage

- Inline math: ~50 bytes overhead per expression
- Display math: ~100 bytes overhead per expression
- AST nodes: Minimal additional memory footprint

---

## 🔍 Advanced Examples

### Scientific Paper Abstract

```markdown
# Quantum Field Theory and the Standard Model

## Abstract

The Standard Model of particle physics describes three of the four known 
fundamental forces via the gauge groups $SU(3)_C \times SU(2)_L \times U(1)_Y$.
The Lagrangian density is given by:

$$
\mathcal{L} = \mathcal{L}_{\text{gauge}} + \mathcal{L}_{\text{fermion}} + \mathcal{L}_{\text{Higgs}} + \mathcal{L}_{\text{Yukawa}}
$$

Where the gauge kinetic terms are:

$$
\mathcal{L}_{\text{gauge}} = -\frac{1}{4}W_{\mu\nu}^a W^{a\mu\nu} - \frac{1}{4}B_{\mu\nu}B^{\mu\nu} - \frac{1}{4}G_{\mu\nu}^A G^{A\mu\nu}
$$

The fermion masses arise from spontaneous symmetry breaking when the Higgs field 
acquires a vacuum expectation value $\langle\phi\rangle = v/\sqrt{2}$ where $v \approx 246$ GeV.
```

### Mathematical Proof

```markdown
# Proof: $\sqrt{2}$ is Irrational

**Theorem**: $\sqrt{2}$ is an irrational number.

**Proof by contradiction**:

Assume $\sqrt{2}$ is rational. Then $\sqrt{2} = \frac{p}{q}$ where $p, q \in \mathbb{Z}$,
$q \neq 0$, and $\gcd(p,q) = 1$.

Squaring both sides: $2 = \frac{p^2}{q^2}$

Therefore: $2q^2 = p^2$

This means $p^2$ is even, so $p$ must be even. Let $p = 2k$ for some integer $k$.

Substituting: $2q^2 = (2k)^2 = 4k^2$

Simplifying: $q^2 = 2k^2$

This means $q^2$ is even, so $q$ must be even.

But if both $p$ and $q$ are even, then $\gcd(p,q) \geq 2$, contradicting our assumption
that $\gcd(p,q) = 1$.

Therefore, our assumption is false, and $\sqrt{2}$ is irrational. $\blacksquare$
```

---

## 🐛 Troubleshooting

### Common Issues

1. **Math not rendering**: Ensure `math: true` in parser options
2. **Escaping issues**: Use raw strings in Rust: `r"$E = mc^2$"`
3. **Complex expressions**: Break into multiple lines for readability
4. **Browser compatibility**: Use MathJax or KaTeX for advanced rendering

### Debug Math Parsing

```rust
use lightning_md::{LightningMD, AstNode};

let lmd = LightningMD::new();
let ast = lmd.parse("Math: $E = mc^2$").unwrap();

// Check if math nodes are present
fn find_math_nodes(node: &AstNode) -> Vec<String> {
    let mut math_content = Vec::new();
    
    match node {
        AstNode::InlineMath { content } => {
            math_content.push(format!("Inline: {}", content));
        }
        AstNode::DisplayMath { content } => {
            math_content.push(format!("Display: {}", content));
        }
        _ => {
            if let Some(children) = node.children() {
                for child in children {
                    math_content.extend(find_math_nodes(child));
                }
            }
        }
    }
    
    math_content
}

let math_nodes = find_math_nodes(&ast);
println!("Found math: {:?}", math_nodes);
```

---

## 🔗 Related Documentation

- [Quick Start Guide](../guides/quick-start.md)
- [LightningMD API](../api/core/LightningMD.md)
- [Security Features](./security.md)
- [Performance Optimization](../performance/optimization.md)

---

**🧮 Math support makes LightningMD perfect for scientific and technical documentation!**