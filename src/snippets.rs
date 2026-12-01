//! Panel de snippets: biblioteca de serie + snippets propios del usuario
//! (en `~/.config/grammata/snippets.json`).
//!
//! Marcadores en el cuerpo (ver `expand`):
//! - `${sel}`: el texto seleccionado (el snippet lo envuelve).
//! - `${sel:x}`: la selección, o `x` si no hay.
//! - `${x}`: texto de relleno `x`; el primero queda seleccionado para escribir encima.
//! - `${}`: posición del cursor.

use crate::actions::Action;
use crate::app::State;
use crate::theme;
use crate::widgets;
use egui::RichText;
use egui_phosphor::regular as icon;
use serde::{Deserialize, Serialize};

pub struct Snippet {
    pub name: &'static str,
    pub body: &'static str,
}

pub struct Group {
    pub name: &'static str,
    pub icon: &'static str,
    pub items: &'static [Snippet],
}

const fn sn(name: &'static str, body: &'static str) -> Snippet {
    Snippet { name, body }
}

pub const BUILTIN: &[Group] = &[
    Group {
        name: "Document",
        icon: icon::FILE_TEXT,
        items: &[
            sn(
                "Basic setup",
                "#set page(paper: \"a4\", margin: 2.5cm)\n#set text(size: 11pt, lang: \"en\")\n#set par(justify: true)\n#set heading(numbering: \"1.1\")\n${}",
            ),
            sn(
                "Title and author",
                "#align(center)[\n  #text(size: 20pt, weight: \"bold\")[${Title}]\n\n  Author · #datetime.today().display(\"[month]/[day]/[year]\")\n]\n",
            ),
            sn("Table of contents", "#outline(title: [${Contents}])\n"),
            sn(
                "Header and footer",
                "#set page(\n  header: align(right)[${Header}],\n  numbering: \"1 / 1\",\n)\n",
            ),
            sn(
                "Abstract",
                "#block(inset: (x: 2em))[\n  *Abstract.* ${sel:Abstract text.}\n]\n",
            ),
        ],
    },
    Group {
        name: "Text",
        icon: icon::TEXT_T,
        items: &[
            sn("Bold", "*${sel:text}*"),
            sn("Italic", "_${sel:text}_"),
            sn("Inline code", "`${sel:code}`"),
            sn("Link", "#link(\"${https://typst.app}\")[${sel:link}]"),
            sn("Footnote", "#footnote[${sel:note}]"),
            sn(
                "Block quote",
                "#quote(block: true, attribution: [${Author}])[\n  ${sel:Quote.}\n]\n",
            ),
            sn("Highlight", "#highlight[${sel:text}]"),
            sn("Colored text", "#text(fill: ${blue})[${sel:text}]"),
            sn("Small caps", "#smallcaps[${sel:text}]"),
        ],
    },
    Group {
        name: "Lists",
        icon: icon::LIST_NUMBERS,
        items: &[
            sn("Bullets", "- ${Item}\n- Item\n- Item\n"),
            sn("Numbered", "+ ${Step}\n+ Step\n+ Step\n"),
            sn("Terms", "/ ${Term}: definition\n/ Other: definition\n"),
            sn("Nested list", "- ${One}\n  - One a\n  - One b\n- Two\n"),
        ],
    },
    Group {
        name: "Figures and tables",
        icon: icon::TABLE,
        items: &[
            sn(
                "Image with caption",
                "#figure(\n  image(\"${image.png}\", width: 80%),\n  caption: [Description],\n) <fig:name>\n",
            ),
            sn(
                "Table",
                "#table(\n  columns: 3,\n  table.header[*A*][*B*][*C*],\n  [${1}], [2], [3],\n  [4], [5], [6],\n)\n",
            ),
            sn(
                "Table with caption",
                "#figure(\n  table(\n    columns: 2,\n    table.header[*Name*][*Value*],\n    [${a}], [1],\n  ),\n  caption: [Description],\n) <tab:name>\n",
            ),
        ],
    },
    // Matemáticas: solo expresiones completas. Las piezas sueltas (frac,
    // raíz, matriz, casos…) están en Símbolos › Estructuras, que además
    // funcionan dentro de una ecuación.
    Group {
        name: "Equations",
        icon: icon::SIGMA,
        items: &[
            sn("Inline equation", "$${sel:x}$"),
            sn("Block equation", "$ ${sel:x} $"),
            sn(
                "Aligned equations",
                "$ ${f(x)} &= (x + 1)^2 \\\n  &= x^2 + 2x + 1 $",
            ),
            sn("Labeled equation", "$ ${x} $ <${eq}>"),
            sn(
                "Number equations",
                "#set math.equation(numbering: \"(1)\")\n${}",
            ),
            sn("Cancel term", "$ cancel(${x + y}) $"),
            sn("Underbrace", "$ underbrace(${x + y}, \"${sum}\") $"),
        ],
    },
    Group {
        name: "Algebra and calculus",
        icon: icon::FUNCTION,
        items: &[
            sn(
                "System of equations",
                "$ cases(x + y &= ${7},\n  x - y &= ${1}) $",
            ),
            sn("3×3 matrix", "$ mat(${1}, 2, 3;\n  4, 5, 6;\n  7, 8, 9) $"),
            sn("Limit", "$ lim_(${x} -> ${0}) ${f(x)} $"),
            sn("Derivative", "$ (dif ${f}) / (dif ${x}) $"),
            sn("Integral", "$ integral_${a}^${b} ${f(x)} dif x $"),
            sn("Summation", "$ sum_(${i} = 1)^${n} ${a_i} $"),
            sn("Product", "$ product_(${i} = 1)^${n} ${a_i} $"),
        ],
    },
    Group {
        name: "Formulas",
        icon: icon::MATH_OPERATIONS,
        items: &[
            sn(
                "Quadratic formula",
                "$ x = (-b plus.minus sqrt(b^2 - 4 a c)) / (2 a) $",
            ),
            sn(
                "Roots by averaging (Po-Shen Loh)",
                "$ u = -(${B}) / 2 = ${u} $\n$ d = sqrt((${u})^2 - ${C}) = ${d} $\n$ x = ${u} plus.minus ${d} $",
            ),
        ],
    },
    // Calculan el resultado con `calc` (no es cálculo infinitesimal: eso
    // va en «Álgebra y cálculo»).
    Group {
        name: "Compute with typst",
        icon: icon::CALCULATOR,
        items: &[
            sn("Round", "#calc.round(${3.14159}, digits: ${2})"),
            sn("Power", "#calc.pow(${2}, ${10})"),
            sn(
                "Compute discriminant",
                "#let a = ${2}\n#let b = ${8}\n#let c = ${6}\n#let D = calc.pow(b, 2) - 4 * a * c\n$Delta = #D$",
            ),
            sn(
                "Compute roots (formula)",
                "#let a = ${2}\n#let b = ${8}\n#let c = ${6}\n#let D = calc.pow(b, 2) - 4 * a * c\n#let r = calc.sqrt(D)\n$x = (#(-b) plus.minus #r) / #(2 * a)$",
            ),
            sn(
                "Compute roots (averaging)",
                "#let B = ${4}\n#let C = ${3}\n#let u = -B / 2\n#let d = calc.sqrt(calc.pow(u, 2) - C)\n$u = #u, quad d = #d, quad x = #u plus.minus #d$",
            ),
        ],
    },
    Group {
        name: "Blocks",
        icon: icon::QUOTES,
        items: &[
            sn(
                "Theorem",
                "#block(stroke: (left: 2pt + gray), inset: (left: 1em, y: 4pt))[\n  *Theorem.* ${sel:Statement.}\n]\n",
            ),
            sn(
                "Definition",
                "#block(stroke: (left: 2pt + gray), inset: (left: 1em, y: 4pt))[\n  *Definition.* ${sel:Term.}\n]\n",
            ),
            sn(
                "Proof",
                "_Proof._ ${sel:Reasoning.} $square$",
            ),
        ],
    },
    Group {
        name: "Code",
        icon: icon::CODE,
        items: &[
            sn("Code block", "```${rust}\n${sel}\n```\n"),
            sn("Variable", "#let ${name} = 1\n"),
            sn("Function", "#let ${name}(x) = {\n  x\n}\n"),
            sn("Show rule", "#show heading: it => {\n  ${it}\n}\n"),
            sn("Loop", "#for i in range(${3}) [\n  - Item #i\n]\n"),
        ],
    },
    Group {
        name: "Layout",
        icon: icon::LAYOUT,
        items: &[
            sn(
                "Two columns",
                "#columns(2)[\n  ${sel:Left column.}\n  #colbreak()\n  Right column.\n]\n",
            ),
            sn(
                "Grid",
                "#grid(\n  columns: (1fr, 1fr),\n  gutter: 1em,\n  [${A}], [B],\n)\n",
            ),
            sn("Centered", "#align(center)[${sel:text}]"),
            sn(
                "Box",
                "#rect(width: 100%, inset: 1em, radius: 4pt)[\n  ${sel:text}\n]\n",
            ),
            sn("Page break", "#pagebreak()\n${}"),
            sn("Vertical space", "#v(${1em})\n"),
        ],
    },
    Group {
        name: "References",
        icon: icon::BOOKMARK_SIMPLE,
        items: &[
            sn("Label", "<${label}>"),
            sn("Reference", "@${label}"),
            sn(
                "Bibliography",
                "#bibliography(\"${refs.bib}\", style: \"apa\")\n",
            ),
            sn("Citation", "#cite(<${key}>)"),
        ],
    },
];

// ---------- Sintaxis (typst-syntax) ----------

/// Qué es un snippet para typst, según su sintaxis (no según el grupo).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Una o varias ecuaciones y nada más: dentro de otra ecuación se
    /// inserta su interior (ver `strip_equations`).
    Math,
    /// Código (`#let`, `#calc…`) que acaba en ecuaciones: vale en el
    /// borrador en modo ecuación (lo previsualiza como marcado).
    MathCode,
    /// Texto, listas, bloques…
    Markup,
}

impl Mode {
    /// ¿Tiene sentido en el borrador en modo ecuación?
    pub fn for_equation(self) -> bool {
        self != Mode::Markup
    }
}

/// Hijos de primer nivel del marcado sin espacios ni saltos de párrafo.
fn top_level(root: &typst_syntax::SyntaxNode) -> Vec<&typst_syntax::SyntaxNode> {
    use typst_syntax::SyntaxKind as K;
    root.children()
        .filter(|n| !matches!(n.kind(), K::Space | K::Parbreak))
        .collect()
}

/// Clasifica un cuerpo de snippet (los marcadores se sustituyen por relleno
/// antes de analizarlo).
pub fn mode(body: &str) -> Mode {
    use typst_syntax::SyntaxKind as K;
    let text = expand(body, "x").0;
    let root = typst_syntax::parse(&text);
    if !root.errors_and_warnings().0.is_empty() {
        return Mode::Markup;
    }
    let nodes = top_level(&root);
    let eqs = nodes.iter().filter(|n| n.kind() == K::Equation).count();
    if eqs == 0 {
        return Mode::Markup;
    }
    if eqs == nodes.len() {
        return Mode::Math;
    }
    // `#expr` se parte en `Hash` + la expresión de código.
    let code_or_eq = nodes
        .iter()
        .all(|n| n.kind() == K::Equation || n.kind() == K::Hash || is_code(n.kind()));
    if code_or_eq {
        Mode::MathCode
    } else {
        Mode::Markup
    }
}

/// Expresiones de código que pueden ir tras `#` en el marcado.
fn is_code(k: typst_syntax::SyntaxKind) -> bool {
    use typst_syntax::SyntaxKind as K;
    matches!(
        k,
        K::LetBinding
            | K::SetRule
            | K::ShowRule
            | K::FuncCall
            | K::FieldAccess
            | K::Ident
            | K::Conditional
            | K::ForLoop
            | K::WhileLoop
            | K::ModuleImport
            | K::CodeBlock
            | K::ContentBlock
            | K::Semicolon
    )
}

/// Si `text` (ya expandido) son solo ecuaciones, devuelve su interior para
/// insertarlo dentro de otra ecuación: sin los `$`, varias unidas con un
/// salto de línea de mate (`\`). `sa..sb` (selección en chars) se traslada
/// al texto nuevo. `None` si hay algo más que ecuaciones.
pub fn strip_equations(text: &str, sa: usize, sb: usize) -> Option<(String, usize, usize)> {
    use typst_syntax::SyntaxKind as K;
    let root = typst_syntax::parse(text);
    if !root.errors_and_warnings().0.is_empty() {
        return None;
    }
    let nodes = top_level(&root);
    if nodes.is_empty() || nodes.iter().any(|n| n.kind() != K::Equation) {
        return None;
    }
    // Rango en bytes del interior (`Math`) de cada ecuación.
    let mut ranges = Vec::new();
    let mut offset = 0;
    for n in root.children() {
        if n.kind() == K::Equation {
            let mut o = offset;
            let mut inner = o..o;
            for c in n.children() {
                if c.kind() == K::Math {
                    inner = o..o + c.len();
                }
                o += c.len();
            }
            ranges.push(inner);
        }
        offset += n.len();
    }
    const SEP: &str = " \\\n";
    let mut out = String::new();
    // (inicio en el original, fin en el original, inicio en la salida) en bytes.
    let mut map = Vec::new();
    for (i, r) in ranges.iter().enumerate() {
        if i > 0 {
            out.push_str(SEP);
        }
        map.push((r.start, r.end, out.len()));
        out.push_str(&text[r.clone()]);
    }
    let to_out = |c: usize| {
        let b = crate::text::char_to_byte(text, c);
        let ob = map
            .iter()
            .rev()
            .find(|(start, _, _)| *start <= b)
            .map(|&(start, end, o)| o + b.min(end) - start)
            .unwrap_or(0);
        out[..ob].chars().count()
    };
    let (na, nb) = (to_out(sa), to_out(sb));
    Some((out, na, nb))
}

/// Expande los marcadores. Devuelve (texto, inicio, fin) de la selección
/// final en chars: el primer relleno o `${}`; si no hay, el final.
pub fn expand(body: &str, selection: &str) -> (String, usize, usize) {
    let mut out = String::new();
    let mut target: Option<(usize, usize)> = None;
    let mut rest = body;
    while let Some(i) = rest.find("${") {
        let Some(j) = rest[i + 2..].find('}') else {
            break;
        };
        out.push_str(&rest[..i]);
        let inner = &rest[i + 2..i + 2 + j];
        rest = &rest[i + 3 + j..];
        let fill = match inner {
            "sel" => {
                // Sin selección, el cursor queda donde iría (dentro de
                // `#text(...)[]`, entre `**`…) para seguir escribiendo.
                if selection.is_empty() && target.is_none() {
                    let at = out.chars().count();
                    target = Some((at, at));
                }
                out.push_str(selection);
                continue;
            }
            _ if inner.starts_with("sel:") && !selection.is_empty() => {
                out.push_str(selection);
                continue;
            }
            _ => inner.strip_prefix("sel:").unwrap_or(inner),
        };
        let start = out.chars().count();
        out.push_str(fill);
        if target.is_none() {
            target = Some((start, start + fill.chars().count()));
        }
    }
    out.push_str(rest);
    let n = out.chars().count();
    let (a, b) = target.unwrap_or((n, n));
    (out, a, b)
}

// ---------- Snippets del usuario ----------

#[derive(Clone, Serialize, Deserialize)]
pub struct UserSnippet {
    pub name: String,
    pub body: String,
}

fn path() -> std::path::PathBuf {
    crate::session::config_dir().join("snippets.json")
}

pub fn load_user() -> Vec<UserSnippet> {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_user(list: &[UserSnippet]) -> std::io::Result<()> {
    let p = path();
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(list).map_err(std::io::Error::other)?;
    std::fs::write(p, json)
}

/// Snippet en edición (diálogo). `index` = `None` para uno nuevo.
pub struct Editing {
    pub index: Option<usize>,
    pub name: String,
    pub body: String,
}

// ---------- Panel ----------

pub fn panel(st: &mut State, ui: &mut egui::Ui) {
    let pal = theme::palette(ui.ctx());
    {
        let d = st.docs.cur();
        let dir = d.path.as_deref().and_then(std::path::Path::parent);
        st.snippet_libs.refresh(dir, st.prefs.files_root.as_deref());
        st.plugins.refresh_snippets();
    }
    widgets::toolbar_frame(&pal).show(ui, |ui| {
        ui.horizontal(|ui| {
            if widgets::icon_button(ui, icon::PLUS, "New snippet (with the current selection)")
                .clicked()
            {
                st.actions.push(Action::NewSnippet);
            }
            ui.add(
                egui::TextEdit::singleline(&mut st.snippet_query)
                    .id_salt("snippet-query")
                    .hint_text(format!("{}  Search snippets", icon::MAGNIFYING_GLASS))
                    .desired_width(f32::INFINITY),
            );
        });
    });
    let q = st.snippet_query.trim().to_lowercase();
    let matches = |name: &str, body: &str| {
        q.is_empty() || name.to_lowercase().contains(&q) || body.to_lowercase().contains(&q)
    };
    let mut act: Option<Action> = None;

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
            // Propios.
            let mine: Vec<(usize, &UserSnippet)> =
                st.user_snippets.iter().enumerate().filter(|(_, s)| matches(&s.name, &s.body)).collect();
            egui::CollapsingHeader::new(RichText::new(format!("{}  My snippets", icon::STAR)).color(pal.text))
                .default_open(true)
                .show(ui, |ui| {
                    if st.user_snippets.is_empty() {
                        ui.label(
                            RichText::new("Select text in the editor and press + to save it as a snippet.")
                                .small()
                                .color(pal.text_faint),
                        );
                    }
                    for (i, s) in mine {
                        let size = egui::vec2(ui.available_width(), 24.0);
                        ui.allocate_ui_with_layout(size, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::icon_button(ui, icon::TRASH, "Delete").clicked() {
                                act = Some(Action::DeleteSnippet(i));
                            }
                            if widgets::icon_button(ui, icon::PENCIL_SIMPLE, "Edit").clicked() {
                                act = Some(Action::EditSnippet(i));
                            }
                            let w = ui.available_width();
                            if row(ui, &pal, &s.name, &s.body, "", w).clicked() {
                                act = Some(Action::InsertSnippet(s.body.clone()));
                            }
                        });
                    }
                });
            // Bibliotecas en typst: global y del proyecto.
            let libs = &st.snippet_libs;
            lib_section(ui, &pal, &libs.global, "Library", &matches, &st.docs, &mut act);
            if let Some(p) = &libs.project {
                let dir = p
                    .path
                    .parent()
                    .and_then(|d| d.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                lib_section(ui, &pal, p, &format!("Project: {dir}"), &matches, &st.docs, &mut act);
            } else if let Some(dir) = st.docs.cur().path.as_deref().and_then(std::path::Path::parent)
                && q.is_empty()
                && ui
                    .small_button(format!("{}  Create project snippets.typ", icon::FOLDER_PLUS))
                    .on_hover_text(format!(
                        "Creates {} with examples; its functions are imported into the documents in that folder",
                        dir.join(crate::snippet_lib::FILE).display()
                    ))
                    .clicked()
            {
                act = Some(Action::CreateSnippetLib(dir.join(crate::snippet_lib::FILE)));
            }
            // De los plugins activos.
            for p in st.plugins.list.iter().filter(|p| p.active()) {
                for lib in &p.snippets {
                    let title = format!("Plugin: {}", p.manifest.name);
                    lib_section(ui, &pal, lib, &title, &matches, &st.docs, &mut act);
                }
            }
            // De serie.
            for g in BUILTIN {
                let items: Vec<&Snippet> = g.items.iter().filter(|s| matches(s.name, s.body)).collect();
                if items.is_empty() {
                    continue;
                }
                egui::CollapsingHeader::new(RichText::new(format!("{}  {}", g.icon, g.name)).color(pal.text))
                    .default_open(!q.is_empty())
                    .show(ui, |ui| {
                        for s in items {
                            let w = ui.available_width();
                            if row(ui, &pal, s.name, s.body, "", w).clicked() {
                                act = Some(Action::InsertSnippet(s.body.to_string()));
                            }
                        }
                    });
            }
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new("Click to insert at the cursor. Those that use the selection wrap it.")
                        .small()
                        .color(pal.text_faint),
                )
                .wrap(),
            );
        });
    });
    if let Some(a) = act {
        st.actions.push(a);
    }
}

/// Sección de una biblioteca `snippets.typ`: sus snippets por grupo, con
/// abrir/crear el archivo y los errores de sintaxis.
fn lib_section(
    ui: &mut egui::Ui,
    pal: &theme::Palette,
    lib: &crate::snippet_lib::Library,
    title: &str,
    matches: &dyn Fn(&str, &str) -> bool,
    docs: &crate::doc::Docs,
    act: &mut Option<Action>,
) {
    use crate::snippet_lib::{self as sl, LibSnippet};
    let items: Vec<&LibSnippet> = lib
        .items
        .iter()
        .filter(|s| {
            matches(&s.name, s.insert_text())
                || matches(&s.ident, "")
                || s.group.as_deref().is_some_and(|g| matches(g, ""))
        })
        .collect();
    if lib.exists() && items.is_empty() && !lib.items.is_empty() {
        return; // la búsqueda no deja ninguno
    }
    egui::CollapsingHeader::new(RichText::new(format!("{}  {title}", icon::BOOKS)).color(pal.text))
        .id_salt(("snippet-lib", &lib.path))
        .default_open(true)
        .show(ui, |ui| {
            if !lib.exists() {
                ui.label(
                    RichText::new("Snippets written in typst: each #let is one.")
                        .small()
                        .color(pal.text_faint),
                );
                if ui
                    .small_button(format!("{}  Create with examples", icon::FILE_PLUS))
                    .on_hover_text(lib.path.display().to_string())
                    .clicked()
                {
                    *act = Some(Action::CreateSnippetLib(lib.path.clone()));
                }
                return;
            }
            ui.horizontal(|ui| {
                if ui
                    .small_button(format!("{}  Open {}", icon::PENCIL_SIMPLE, sl::FILE))
                    .on_hover_text(lib.path.display().to_string())
                    .clicked()
                {
                    *act = Some(Action::OpenPath(lib.path.clone()));
                }
                if lib.errors > 0 {
                    ui.label(
                        RichText::new(format!("{}  {} errors", icon::WARNING_CIRCLE, lib.errors))
                            .small()
                            .color(pal.err),
                    )
                    .on_hover_text("#let definitions with syntax errors are not shown");
                }
            });
            if lib.items.is_empty() {
                ui.label(
                    RichText::new("No public #let definitions yet.")
                        .small()
                        .color(pal.text_faint),
                );
            }
            // Por grupo (sin grupo, al final), en el orden del archivo.
            let mut groups: Vec<Option<&str>> = Vec::new();
            for s in &items {
                if !groups.contains(&s.group.as_deref()) {
                    groups.push(s.group.as_deref());
                }
            }
            groups.sort_by_key(|g| g.is_none());
            for g in groups {
                if let Some(g) = g {
                    ui.label(RichText::new(g).small().color(pal.text_dim));
                }
                for s in items.iter().filter(|s| s.group.as_deref() == g) {
                    let w = ui.available_width();
                    if row(ui, pal, &s.name, s.insert_text(), &s.desc, w).clicked() {
                        let d = docs.cur();
                        *act = Some(Action::InsertLibSnippet {
                            body: s.insert_text().to_string(),
                            preamble: sl::preamble(s, &lib.path, &d.root_dir(), &d.text),
                        });
                    }
                }
            }
        });
}

/// Fila de snippet: nombre a la izquierda, primera línea del cuerpo atenuada.
fn row(
    ui: &mut egui::Ui,
    pal: &theme::Palette,
    name: &str,
    body: &str,
    desc: &str,
    width: f32,
) -> egui::Response {
    let preview: String = expand(body, "…")
        .0
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(28)
        .collect();
    ui.add_sized(
        [width, 24.0],
        egui::Button::new((
            RichText::new(name).color(pal.text),
            egui::Atom::grow(),
            RichText::new(preview)
                .monospace()
                .small()
                .color(pal.text_faint),
        ))
        .frame_when_inactive(false)
        .truncate(),
    )
    .on_hover_ui(|ui| {
        if !desc.is_empty() {
            ui.label(RichText::new(desc).color(pal.text_dim));
        }
        ui.label(
            RichText::new(expand(body, "⟨selection⟩").0)
                .monospace()
                .color(pal.text),
        );
    })
}

/// Diálogo de creación/edición. Devuelve `Some(guardar)` al cerrarse.
pub fn edit_modal(ctx: &egui::Context, e: &mut Editing) -> Option<bool> {
    let pal = theme::palette(ctx);
    let mut done = None;
    widgets::modal(ctx, "edit-snippet", 480.0, |ui| {
        let title = if e.index.is_some() {
            "Edit snippet"
        } else {
            "New snippet"
        };
        widgets::modal_header(
            ui,
            &pal,
            icon::BRACKETS_CURLY,
            title,
            Some("Inserted from the snippets panel or autocomplete."),
        );
        widgets::section_label(ui, &pal, "Name");
        ui.add(
            egui::TextEdit::singleline(&mut e.name)
                .hint_text("My snippet")
                .margin(widgets::FIELD_MARGIN)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(6.0);
        widgets::section_label(ui, &pal, "Content");
        egui::ScrollArea::vertical()
            .max_height(260.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut e.body)
                        .code_editor()
                        .margin(widgets::FIELD_MARGIN)
                        .desired_rows(8)
                        .desired_width(f32::INFINITY),
                );
            });
        ui.label(
            RichText::new("${sel} selection · ${sel:x} selection or x · ${x} placeholder · ${} cursor")
                .small()
                .monospace()
                .color(pal.text_dim),
        );
        widgets::modal_footer(ui, |ui| {
            let ok = !e.name.trim().is_empty() && !e.body.is_empty();
            if widgets::primary_button(ui, &pal, "Save", ok).clicked() {
                done = Some(true);
            }
            if widgets::secondary_button(ui, &pal, "Cancel").clicked()
                || ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                done = Some(false);
            }
        });
    });
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasifica_por_sintaxis() {
        assert_eq!(mode("$${sel:x}$"), Mode::Math);
        assert_eq!(mode("$ ${x} $"), Mode::Math);
        assert_eq!(mode("$ a $\n$ b $"), Mode::Math);
        assert_eq!(mode("$ ${x} $ <${eq}>"), Mode::Markup);
        assert_eq!(
            mode("#let a = ${2}\n#let D = a * 2\n$Delta = #D$"),
            Mode::MathCode
        );
        assert_eq!(mode("#calc.round(${3.14}, digits: 2)"), Mode::Markup);
        assert_eq!(
            mode("#set math.equation(numbering: \"(1)\")\n${}"),
            Mode::Markup
        );
        assert_eq!(mode("_Demostración._ ${sel:x} $square$"), Mode::Markup);
        assert_eq!(mode("*${sel:texto}*"), Mode::Markup);
    }

    #[test]
    fn pela_ecuaciones_y_traslada_la_seleccion() {
        // `$ frac(a, b) $` con `a` seleccionada → `frac(a, b)` con `a`.
        let (t, a, b) = expand("$ frac(${a}, ${b}) $", "");
        let (o, na, nb) = strip_equations(&t, a, b).unwrap();
        assert_eq!(o, "frac(a, b)");
        assert_eq!(&o[na..nb], "a");
        // Varias ecuaciones: unidas con salto de línea de mate.
        let (o, _, _) = strip_equations("$ u = 1 $\n$ d = 2 $", 0, 0).unwrap();
        assert_eq!(o, "u = 1 \\\nd = 2");
        // Selección dentro de la segunda.
        let t = "$x$ $ yz $";
        let c = t.find("yz").unwrap();
        let (o, na, nb) = strip_equations(t, c, c + 2).unwrap();
        assert_eq!(o, "x \\\nyz");
        assert_eq!(o.chars().skip(na).take(nb - na).collect::<String>(), "yz");
        // Cursor tras el `$` final → final del interior.
        let (o, na, _) = strip_equations("$x$", 3, 3).unwrap();
        assert_eq!((o.as_str(), na), ("x", 1));
        assert!(strip_equations("*a* $x$", 0, 0).is_none());
        assert!(strip_equations("$ x $ <eq>", 0, 0).is_none());
    }

    /// Los grupos de mate de serie son lo que dicen ser.
    #[test]
    fn grupos_de_mate_son_ecuaciones() {
        for g in BUILTIN {
            for s in g.items {
                let m = mode(s.body);
                match g.name {
                    "Algebra and calculus" | "Formulas" => {
                        assert_eq!(m, Mode::Math, "{}", s.name)
                    }
                    "Text" | "Lists" | "Figures and tables" | "Blocks" | "Layout" => {
                        assert_eq!(m, Mode::Markup, "{}", s.name)
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn expande_marcadores() {
        assert_eq!(expand("*${sel:texto}*", "hola"), ("*hola*".into(), 6, 6));
        assert_eq!(expand("*${sel:texto}*", ""), ("*texto*".into(), 1, 6));
        assert_eq!(
            expand("frac(${sel:a}, ${b})", ""),
            ("frac(a, b)".into(), 5, 6)
        );
        assert_eq!(
            expand("frac(${sel:a}, ${b})", "x+1"),
            ("frac(x+1, b)".into(), 10, 11)
        );
        assert_eq!(expand("#v(${}1em)", ""), ("#v(1em)".into(), 3, 3));
        assert_eq!(expand("sin marcas", ""), ("sin marcas".into(), 10, 10));
        // `${sel}` vacío: el cursor queda en su sitio; con selección, al final.
        assert_eq!(
            expand("#text(size: 9pt)[${sel}]", ""),
            ("#text(size: 9pt)[]".into(), 17, 17)
        );
        assert_eq!(expand("*${sel}*", "x"), ("*x*".into(), 3, 3));
        assert_eq!(expand("$${sel:x}$", ""), ("$x$".into(), 1, 2));
        // Offsets en chars, no en bytes.
        assert_eq!(expand("ñ${á}", ""), ("ñá".into(), 1, 2));
    }
}
