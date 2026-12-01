//! Snippets del autocompletado `#…`.

pub struct Completion {
    pub name: &'static str,
    pub snippet: &'static str,
    pub detail: &'static str,
}

const fn c(name: &'static str, snippet: &'static str, detail: &'static str) -> Completion {
    Completion {
        name,
        snippet,
        detail,
    }
}

pub const COMPLETIONS: &[Completion] = &[
    c("align", "align(center)[..]", "align content"),
    c("bibliography", "bibliography(\"refs.bib\")", "bibliography"),
    c("block", "block[..]", "bloque"),
    c("box", "box[..]", "inline box"),
    c("cite", "cite(<key>)", "cita"),
    c("columns", "columns(2)[..]", "columnas"),
    c("context", "context [..]", "contexto"),
    c("counter", "counter(..)", "contador"),
    c("emph", "emph[..]", "cursiva"),
    c("enum", "+ item\n+ item", "numbered list"),
    c(
        "figure",
        "figure(caption: [], image(\"img.png\"))",
        "figura",
    ),
    c("footnote", "footnote[..]", "footnote"),
    c("for", "for x in (1, 2) [..]", "bucle"),
    c("grid", "grid(columns: 2, [..], [..])", "rejilla"),
    c("h", "h(1em)", "horizontal space"),
    c("heading", "= Title", "encabezado"),
    c("if", "if x > 1 [..]", "condicional"),
    c("image", "image(\"img.png\", width: 80%)", "imagen"),
    c("import", "import \"..\": *", "importar"),
    c("include", "include \"chapter.typ\"", "incluir"),
    c("label", "<my-label>", "etiqueta"),
    c("let", "let x = 1", "variable"),
    c("link", "link(\"https://..\")[..]", "enlace"),
    c("list", "- item\n- item", "lista"),
    c("lorem", "lorem(30)", "placeholder text"),
    c("math", "$ x^2 + y^2 = z^2 $", "equation"),
    c("outline", "outline()", "table of contents"),
    c("page", "set page(paper: \"a4\", margin: 2cm)", "page"),
    c("pagebreak", "pagebreak()", "page break"),
    c("query", "query(heading)", "consulta"),
    c("quote", "quote(block: true)[..]", "block quote"),
    c("raw", "raw(\"..\", lang: \"rust\")", "code"),
    c("ref", "ref(<lbl>)", "referencia"),
    c("set", "set text(size: 11pt)", "set rule"),
    c("show", "show heading: it => [#it]", "show rule"),
    c("stack", "stack[..]", "pila"),
    c("state", "state(..)", "estado"),
    c("strong", "strong[..]", "negrita"),
    c("table", "table(columns: 2, [a], [b])", "tabla"),
    c("text", "text(red)[..]", "styled text"),
    c("v", "v(1em)", "vertical space"),
];

/// Coincidencias por prefijo primero, luego por subcadena.
pub fn matching(prefix: &str) -> Vec<&'static Completion> {
    let p = prefix.to_lowercase();
    let mut out: Vec<_> = COMPLETIONS
        .iter()
        .filter(|c| c.name.starts_with(&p))
        .collect();
    out.extend(
        COMPLETIONS
            .iter()
            .filter(|c| !c.name.starts_with(&p) && c.name.contains(&p)),
    );
    out
}
