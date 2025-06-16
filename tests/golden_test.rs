use lightning_md::LightningMD;
use std::fs;

#[test]
fn test_sample_markdown_golden() {
    let sample_markdown = fs::read_to_string("tests/fixtures/sample.md")
        .expect("Failed to read sample.md");
    
    let lmd = LightningMD::new();
    
    // Test HTML conversion
    let html_result = lmd.to_html(&sample_markdown)
        .expect("Failed to convert to HTML");
    
    // Basic sanity checks - in a real project, you'd compare against a golden file
    assert!(html_result.contains("<h1>Sample Document</h1>"));
    assert!(html_result.contains("<h2>Text Formatting</h2>"));
    assert!(html_result.contains("<strong>bold text</strong>"));
    assert!(html_result.contains("<em>italic text</em>"));
    assert!(html_result.contains("<code>inline code</code>"));
    assert!(html_result.contains("<pre><code class=\"language-rust\">"));
    assert!(html_result.contains("<pre><code class=\"language-javascript\">"));
    assert!(html_result.contains("<table>"));
    assert!(html_result.contains("<blockquote>"));
    assert!(html_result.contains("<ul>"));
    assert!(html_result.contains("<ol>"));
    assert!(html_result.contains("<hr />"));
    
    // Test JSON conversion
    let json_result = lmd.to_json(&sample_markdown)
        .expect("Failed to convert to JSON");
    
    let parsed: serde_json::Value = serde_json::from_str(&json_result)
        .expect("Failed to parse JSON result");
    
    assert_eq!(parsed["type"], "Document");
    assert!(parsed["children"].is_array());
    
    // Verify we have the expected number of top-level elements
    let children = parsed["children"].as_array().unwrap();
    assert!(children.len() > 10, "Expected more than 10 top-level elements");
    
    // Check for specific elements
    let has_h1 = children.iter().any(|child| {
        child["type"] == "Heading" && child["level"] == 1
    });
    assert!(has_h1, "Should have at least one H1 heading");
    
    let has_table = children.iter().any(|child| {
        child["type"] == "Table"
    });
    assert!(has_table, "Should have at least one table");
    
    let has_code_block = children.iter().any(|child| {
        child["type"] == "CodeBlock"
    });
    assert!(has_code_block, "Should have at least one code block");
    
    println!("HTML output length: {} characters", html_result.len());
    println!("JSON output length: {} characters", json_result.len());
}

#[test]
fn test_performance_sample() {
    let sample_markdown = fs::read_to_string("tests/fixtures/sample.md")
        .expect("Failed to read sample.md");
    
    let lmd = LightningMD::new();
    
    // Warm up
    for _ in 0..10 {
        let _ = lmd.to_html(&sample_markdown).unwrap();
    }
    
    // Measure HTML conversion performance
    let html_start = std::time::Instant::now();
    let iterations = 100;
    
    for _ in 0..iterations {
        let _ = lmd.to_html(&sample_markdown).unwrap();
    }
    
    let html_duration = html_start.elapsed();
    let html_avg = html_duration / iterations;
    
    println!("HTML conversion average time: {:?}", html_avg);
    println!("HTML conversion rate: {:.0} conversions/second", 
             iterations as f64 / html_duration.as_secs_f64());
    
    // Measure JSON conversion performance
    let json_start = std::time::Instant::now();
    
    for _ in 0..iterations {
        let _ = lmd.to_json(&sample_markdown).unwrap();
    }
    
    let json_duration = json_start.elapsed();
    let json_avg = json_duration / iterations;
    
    println!("JSON conversion average time: {:?}", json_avg);
    println!("JSON conversion rate: {:.0} conversions/second", 
             iterations as f64 / json_duration.as_secs_f64());
    
    // Performance assertions (adjust thresholds as needed)
    assert!(html_avg.as_millis() < 10, "HTML conversion should be under 10ms");
    assert!(json_avg.as_millis() < 10, "JSON conversion should be under 10ms");
}