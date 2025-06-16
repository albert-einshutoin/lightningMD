# Sample Document

This is a comprehensive test document for LightningMD.

## Text Formatting

This paragraph contains **bold text**, *italic text*, and `inline code`.

You can also combine ***bold and italic*** formatting.

## Lists

### Unordered Lists

- First item
- Second item
  - Nested item
  - Another nested item
    - Deep nesting
- Third item

### Ordered Lists

1. First ordered item
2. Second ordered item
   1. Nested ordered item
   2. Another nested ordered item
3. Third ordered item

## Code Blocks

Here's a Rust code example:

```rust
fn main() {
    println!("Hello, LightningMD!");
    
    let markdown = "# Test";
    let html = convert_to_html(markdown);
    println!("{}", html);
}

fn convert_to_html(markdown: &str) -> String {
    // Implementation here
    format!("<h1>{}</h1>", markdown.trim_start_matches("# "))
}
```

And here's some JavaScript:

```javascript
function processMarkdown(text) {
    const lines = text.split('\n');
    return lines.map(line => {
        if (line.startsWith('# ')) {
            return `<h1>${line.slice(2)}</h1>`;
        }
        return `<p>${line}</p>`;
    }).join('\n');
}

// Usage example
const markdown = "# Hello World\nThis is a paragraph.";
const html = processMarkdown(markdown);
console.log(html);
```

## Links and Images

Here's a [link to example.com](https://example.com) and another [link with title](https://example.org "Example Organization").

![Sample Image](https://via.placeholder.com/300x200 "Placeholder Image")

## Tables

| Feature | LightningMD | Other Parsers |
|---------|-------------|---------------|
| Speed | ⚡ Very Fast | 🐌 Slow |
| WASM Support | ✅ Yes | ❌ No |
| Plugin System | ✅ Yes | ⚠️ Limited |
| Size | 📦 Small | 📈 Large |

## Blockquotes

> This is a blockquote.
> 
> It can span multiple paragraphs and contain other formatting like **bold** and *italic* text.
>
> > This is a nested blockquote.
> > Even more nesting is possible.

## Horizontal Rules

Here's a horizontal rule:

---

And another one:

***

## Special Characters and Escaping

Testing special characters: & < > " '

Escaped characters: \*not bold\* \`not code\` \[not a link\]

## Mixed Content

Here's a complex example combining multiple elements:

1. **First item** with [a link](https://example.com)
2. *Second item* with `inline code`
3. Third item with a blockquote:
   
   > This is a quote within a list item.
   > It demonstrates nested formatting.

4. Fourth item with a code block:
   
   ```python
   def hello_world():
       print("Hello from within a list!")
   ```

## Unicode and International Text

支持中文文本处理。

العربية النص مدعوم أيضا.

Поддерживается русский текст.

🚀 Emoji support: 📝 📊 🎉 ⚡ 🔥

## Edge Cases

Empty lines:



Multiple spaces    between    words.

Tabs	between	words.

Mixed **bold and `code`** formatting.

Nested *emphasis with **bold** inside* emphasis.