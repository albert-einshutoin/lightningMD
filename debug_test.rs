use lightning_md::LightningMD;

fn main() {
    let lmd = LightningMD::new();
    
    // Test links and images
    let markdown = "[Link](https://example.com) and ![Image](image.png \"Alt text\")";
    let html = lmd.to_html(markdown).unwrap();
    println!("Links/Images HTML: {}", html);
    
    // Test tables  
    let markdown2 = "| Header 1 | Header 2 |\n|----------|----------|\n| Cell 1   | Cell 2   |";
    let html2 = lmd.to_html(markdown2).unwrap();
    println!("Table HTML: {}", html2);
    
    // Test escaping
    let markdown3 = "Test with <script>alert('xss')</script>";
    let html3 = lmd.to_html(markdown3).unwrap();
    println!("Escaping HTML: {}", html3);
}