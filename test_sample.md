# SIMD Performance Test Document

This is a **test document** with _various_ formatting elements to test our `SIMD optimization`.

## HTML Characters That Need Escaping

Here are some characters that need escaping: `<script>alert('XSS')</script>`

The following special characters should be handled: & < > " '

## Links and Code

Visit [our website](https://example.com/path?param=value&other=test) for more information.

```javascript
function escapeHtml(text) {
    return text
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;");
}
```

## More Content for Testing

This document contains **many** different _formatting_ elements to test performance:

- Lists with **bold** items
- Code blocks with `special characters`
- Links with [complex URLs](https://example.com?foo=bar&baz=qux)

> Blockquotes with > special characters & symbols

### Tables

| Name | Description | Special Chars |
|------|-------------|---------------|
| Test | Description with <tags> | &amp; symbols |
| More | Another row with "quotes" | <>&" |

The **goal** is to have _enough_ content with `special characters` that need **escaping** to properly _test_ our `SIMD implementation`.