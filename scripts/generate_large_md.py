#!/usr/bin/env python3

import random

# Generate a large markdown file for performance testing
sections = []

# Add header
sections.append('# Large Performance Test Document\n')
sections.append('This is an automatically generated document for performance testing of LightningMD.\n')

# Generate 100 sections
for i in range(1, 101):
    sections.append(f'\n## Section {i}\n')
    
    # Add some paragraphs
    for p in range(3):
        words = ['Lorem', 'ipsum', 'dolor', 'sit', 'amet', 'consectetur', 'adipiscing', 'elit', 
                 'sed', 'do', 'eiusmod', 'tempor', 'incididunt', 'ut', 'labore', 'et', 'dolore', 
                 'magna', 'aliqua', 'Ut', 'enim', 'ad', 'minim', 'veniam', 'quis', 'nostrud']
        paragraph = ' '.join(random.choices(words, k=50))
        sections.append(f'{paragraph}. ')
        
        # Add some inline formatting
        if p == 1:
            sections.append(f'This paragraph contains **bold text**, *italic text*, and `inline code`. ')
    
    sections.append('\n\n')
    
    # Add a list every 5 sections
    if i % 5 == 0:
        sections.append('### Feature List\n\n')
        for j in range(1, 6):
            sections.append(f'- Feature {j}: Description of feature with **emphasis**\n')
        sections.append('\n')
    
    # Add a code block every 10 sections
    if i % 10 == 0:
        sections.append('### Code Example\n\n')
        sections.append('```python\n')
        sections.append('def process_data(items):\n')
        sections.append('    """Process a list of items."""\n')
        sections.append('    results = []\n')
        sections.append('    for item in items:\n')
        sections.append('        if validate(item):\n')
        sections.append('            results.append(transform(item))\n')
        sections.append('    return results\n')
        sections.append('```\n\n')
    
    # Add a table every 20 sections
    if i % 20 == 0:
        sections.append('### Performance Metrics\n\n')
        sections.append('| Metric | Value | Unit | Status |\n')
        sections.append('|--------|-------|------|--------|\n')
        for j in range(5):
            sections.append(f'| Metric {j+1} | {random.randint(10, 100)} | ms | ✅ |\n')
        sections.append('\n')

# Write to file
with open('tests/fixtures/large.md', 'w') as f:
    f.write(''.join(sections))

print('Generated large.md')