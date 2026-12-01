// Snippets for the example plugin: each public #let is one.

/// Verse. Block quote with its reference. Group: Quotes
#let versiculo = quote(block: true, attribution: [John 1:1])[In the beginning was the Word.]

/// Side note. Group: Quotes
#let nota = [#text(size: 0.85em, style: "italic")[Note: …]]
