use super::{R, edges, nodes, pick, require, s};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::OpenOptions,
    io::{self, IsTerminal, Write},
    path::Path,
};

#[cfg(feature = "desktop")]
mod desktop;

#[cfg(feature = "desktop")]
pub(super) fn desktop(versions: &[Value], version: &str, compare: Option<&str>) -> R<()> {
    desktop::run(versions, version, compare)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Same,
    Added,
    Changed,
    Removed,
}

impl State {
    fn label(self) -> &'static str {
        match self {
            Self::Same => "inalterado",
            Self::Added => "adicionado",
            Self::Changed => "alterado",
            Self::Removed => "removido",
        }
    }

    fn colors(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Same => ("#edf2f7", "#73889c", "\x1b[48;5;254;38;5;235m"),
            Self::Added => ("#e1f4ee", "#16775b", "\x1b[48;5;157;38;5;22m"),
            Self::Changed => ("#fff0ce", "#a86b13", "\x1b[48;5;223;38;5;94m"),
            Self::Removed => ("#fee6e6", "#b83d48", "\x1b[48;5;224;38;5;88m"),
        }
    }
}

struct Node {
    rect: Rect,
    label: String,
    detail: String,
    status: String,
    evidence: String,
    state: State,
}

struct Graph {
    version: String,
    comparison: Option<String>,
    nodes: BTreeMap<String, Node>,
    edges: Vec<(String, String, State)>,
    bounds: Rect,
}

impl Graph {
    fn new(current: &Value, previous: Option<&Value>) -> R<Self> {
        let now = nodes(current)?;
        let before = previous.map(nodes).transpose()?.unwrap_or_default();
        let mut graph_nodes = BTreeMap::new();
        let mut bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 320.0,
            h: 200.0,
        };
        for id in now
            .keys()
            .chain(before.keys().filter(|id| !now.contains_key(*id)))
        {
            let (value, state) = match (now.get(id), before.get(id)) {
                (Some(n), Some(old)) if n != old => (*n, State::Changed),
                (Some(n), Some(_)) => (*n, State::Same),
                (Some(n), None) if previous.is_some() => (*n, State::Added),
                (Some(n), None) => (*n, State::Same),
                (None, Some(old)) => (*old, State::Removed),
                (None, None) => unreachable!(),
            };
            let number = |key: &str| value[key].as_f64().ok_or("geometria inválida");
            let rect = Rect {
                x: number("x")?,
                y: number("y")?,
                w: number("w")?,
                h: number("h")?,
            };
            require(
                rect.x >= 0.0
                    && rect.y >= 0.0
                    && rect.w > 0.0
                    && rect.h > 0.0
                    && rect.x + rect.w <= 1e9
                    && rect.y + rect.h <= 1e9,
                "geometria fora do intervalo do atlas",
            )?;
            bounds.w = bounds.w.max(rect.x + rect.w + 30.0);
            bounds.h = bounds.h.max(rect.y + rect.h + 30.0);
            let evidence = match value.get("evidence") {
                Some(Value::String(text)) => text.clone(),
                Some(value) => value.to_string(),
                None => String::new(),
            };
            graph_nodes.insert(
                id.clone(),
                Node {
                    rect,
                    label: s(value, "label")?.into(),
                    detail: s(value, "detail")?.into(),
                    status: s(value, "status")?.into(),
                    evidence,
                    state,
                },
            );
        }
        let current_edges = edges(current)?;
        let previous_edges = previous.map(edges).transpose()?.unwrap_or_default();
        let mut graph_edges = Vec::new();
        for (from, to) in &current_edges {
            let state =
                if previous.is_some() && !previous_edges.contains(&(from.clone(), to.clone())) {
                    State::Added
                } else {
                    State::Same
                };
            graph_edges.push((from.clone(), to.clone(), state));
        }
        for (from, to) in previous_edges.difference(&current_edges) {
            graph_edges.push((from.clone(), to.clone(), State::Removed));
        }
        require(
            graph_edges
                .iter()
                .all(|(a, b, _)| graph_nodes.contains_key(a) && graph_nodes.contains_key(b)),
            "conexão sem componente",
        )?;
        Ok(Self {
            version: s(current, "version")?.into(),
            comparison: previous
                .map(|v| s(v, "version").map(str::to_owned))
                .transpose()?,
            nodes: graph_nodes,
            edges: graph_edges,
            bounds,
        })
    }

    fn svg(&self, view: Rect) -> String {
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" role="img"><title>Ideal Mesh v{}</title><rect x="{}" y="{}" width="{}" height="{}" fill="#f8fafc"/>"##,
            view.x,
            view.y,
            view.w,
            view.h,
            xml(&self.version),
            view.x,
            view.y,
            view.w,
            view.h
        );
        for (from, to, state) in &self.edges {
            let a = self.nodes[from].rect;
            let b = self.nodes[to].rect;
            let color = if *state == State::Same {
                "#96a8b8"
            } else {
                state.colors().1
            };
            let dash = if *state == State::Removed {
                r#" stroke-dasharray="6 5""#
            } else {
                ""
            };
            out.push_str(&format!(
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="1.7"{}/>"#,
                a.x + a.w / 2.0,
                a.y + a.h / 2.0,
                b.x + b.w / 2.0,
                b.y + b.h / 2.0,
                color,
                dash
            ));
        }
        for (i, (id, node)) in self.nodes.iter().enumerate() {
            let r = node.rect;
            let (fill, stroke, _) = node.state.colors();
            out.push_str(&format!(
                r##"<g><title>{} · {} · {}</title><defs><clipPath id="node-{}"><rect x="{}" y="{}" width="{}" height="{}"/></clipPath></defs><rect x="{}" y="{}" width="{}" height="{}" rx="8" fill="{}" stroke="{}" stroke-width="1.7"/><g clip-path="url(#node-{})" font-family="sans-serif" fill="#142c40"><text x="{}" y="{}" font-size="15" font-weight="bold">{}</text><text x="{}" y="{}" font-size="11">{}</text></g></g>"##,
                xml(id), node.state.label(), xml(&node.status), i, r.x, r.y, r.w, r.h,
                r.x, r.y, r.w, r.h, fill, stroke, i, r.x + 12.0, r.y + 25.0,
                xml(&node.label), r.x + 12.0, r.y + 47.0, xml(&node.detail)
            ));
        }
        out.push_str("</svg>\n");
        out
    }
}

fn xml(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            '\'' => "&apos;".into(),
            c if (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
                || matches!(c, '\u{fffe}' | '\u{ffff}') =>
            {
                "�".into()
            }
            c => c.to_string(),
        })
        .collect()
}

impl Rect {
    fn zoom(self, factor: f64, bounds: Self) -> Self {
        let width = (self.w * factor).clamp(bounds.w / 8.0, bounds.w * 2.0);
        let height = width * bounds.h / bounds.w;
        Self {
            x: self.x + (self.w - width) / 2.0,
            y: self.y + (self.h - height) / 2.0,
            w: width,
            h: height,
        }
        .bounded(bounds)
    }

    fn pan(self, dx: f64, dy: f64, bounds: Self) -> Self {
        Self {
            x: self.x + dx * self.w / 5.0,
            y: self.y + dy * self.h / 5.0,
            ..self
        }
        .bounded(bounds)
    }

    fn bounded(self, bounds: Self) -> Self {
        Self {
            x: self.x.clamp(-bounds.w / 2.0, bounds.w * 1.5 - self.w),
            y: self.y.clamp(-bounds.h / 2.0, bounds.h * 1.5 - self.h),
            ..self
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Cell {
    ch: char,
    style: Option<&'static str>,
}

struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![
                Cell {
                    ch: ' ',
                    style: None
                };
                width * height
            ],
        }
    }

    fn put(&mut self, x: i32, y: i32, ch: char, style: Option<&'static str>) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.cells[y as usize * self.width + x as usize] = Cell { ch, style };
        }
    }

    fn text(&mut self, x: i32, y: i32, end: i32, text: &str, style: &'static str) {
        for (offset, ch) in text.chars().take((end - x).max(0) as usize).enumerate() {
            self.put(
                x + offset as i32,
                y,
                if ch.is_control() { ' ' } else { ch },
                Some(style),
            );
        }
    }

    fn render(graph: &Graph, view: Rect, width: usize, height: usize) -> Self {
        let mut canvas = Self::new(width, height);
        let project = |x: f64, y: f64| {
            (
                (x - view.x) / view.w * (width - 1) as f64,
                (y - view.y) / view.h * (height - 1) as f64,
            )
        };
        for (from, to, state) in &graph.edges {
            let a = graph.nodes[from].rect;
            let b = graph.nodes[to].rect;
            let (x1, y1) = project(a.x + a.w / 2.0, a.y + a.h / 2.0);
            let (x2, y2) = project(b.x + b.w / 2.0, b.y + b.h / 2.0);
            let (dx, dy) = (x2 - x1, y2 - y1);
            let length = dx * dx + dy * dy;
            for y in 0..height {
                for x in 0..width {
                    let t = if length == 0.0 {
                        0.0
                    } else {
                        (((x as f64 - x1) * dx + (y as f64 - y1) * dy) / length).clamp(0.0, 1.0)
                    };
                    let distance = (x as f64 - x1 - t * dx).hypot(y as f64 - y1 - t * dy);
                    if distance <= 0.55 {
                        canvas.put(
                            x as i32,
                            y as i32,
                            if *state == State::Removed { '.' } else { ':' },
                            None,
                        );
                    }
                }
            }
        }
        for (id, node) in &graph.nodes {
            let r = node.rect;
            let (x0, y0) = project(r.x, r.y);
            let (x1, y1) = project(r.x + r.w, r.y + r.h);
            let (x0, y0, x1, y1) = (
                x0.round() as i32,
                y0.round() as i32,
                x1.round() as i32,
                y1.round() as i32,
            );
            let style = node.state.colors().2;
            for y in y0.max(0)..=y1.min(height as i32 - 1) {
                for x in x0.max(0)..=x1.min(width as i32 - 1) {
                    let ch = match (x == x0 || x == x1, y == y0 || y == y1) {
                        (true, true) => '+',
                        (true, false) => '|',
                        (false, true) => '-',
                        _ => ' ',
                    };
                    canvas.put(x, y, ch, Some(style));
                }
            }
            if y0 + 1 < y1 {
                canvas.text(x0 + 1, y0 + 1, x1, &node.label, style);
            }
            if y0 + 2 < y1 {
                canvas.text(x0 + 1, y0 + 2, x1, id, style);
            }
        }
        canvas
    }

    fn display(&self, color: bool) -> String {
        let mut output = String::new();
        for row in self.cells.chunks(self.width) {
            let mut style = None;
            for cell in row {
                if color && style != cell.style {
                    output.push_str(cell.style.unwrap_or("\x1b[0m"));
                    style = cell.style;
                }
                output.push(cell.ch);
            }
            if color {
                output.push_str("\x1b[0m");
            }
            output.push('\n');
        }
        output
    }
}

fn graph(versions: &[Value], version: &str, compare: Option<&str>) -> R<Graph> {
    Graph::new(
        pick(versions, version)?,
        compare.map(|v| pick(versions, v)).transpose()?,
    )
}

fn save(graph: &Graph, viewport: Rect, path: &Path) -> R<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(graph.svg(viewport).as_bytes())?;
    Ok(())
}

pub(super) fn export(
    versions: &[Value],
    version: &str,
    compare: Option<&str>,
    path: &Path,
) -> R<()> {
    let graph = graph(versions, version, compare)?;
    save(&graph, graph.bounds, path)
}

const HELP: &str = "Comandos: + | - | left | right | up | down | fit | version V | compare V/none | nodes | select ID | export CAMINHO | history | help | quit";

fn dimension(name: &str, fallback: usize, min: usize, max: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(fallback)
        .clamp(min, max)
}

pub(super) fn view(versions: &[Value], version: &str, compare: Option<&str>) -> R<()> {
    let mut version = version.to_owned();
    let mut compare = compare.map(str::to_owned);
    let mut graph = graph(versions, &version, compare.as_deref())?;
    let mut viewport = graph.bounds;
    let terminal = io::stdout().is_terminal();
    let color = terminal && std::env::var_os("NO_COLOR").is_none();
    let width = dimension("COLUMNS", 80, 40, 200);
    let height = dimension("LINES", 20, 12, 70);
    let mut input = String::new();
    let mut message = HELP.to_owned();
    let mut stdout = io::stdout().lock();
    loop {
        if terminal {
            write!(stdout, "\x1b[2J\x1b[H")?;
        }
        writeln!(
            stdout,
            "Ideal Mesh | v{} | comparação {} | zoom {:.0}%",
            graph.version,
            graph.comparison.as_deref().unwrap_or("nenhuma"),
            graph.bounds.w / viewport.w * 100.0
        )?;
        writeln!(
            stdout,
            "{}",
            Canvas::render(&graph, viewport, width, height).display(color)
        )?;
        let safe_message: String = message
            .chars()
            .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
            .collect();
        writeln!(stdout, "{safe_message}\n> ")?;
        stdout.flush()?;
        input.clear();
        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }
        let command = input.trim();
        message.clear();
        match command {
            "quit" => break,
            "help" | "" => message = HELP.into(),
            "history" => {
                message = versions
                    .iter()
                    .filter_map(|v| {
                        Some(format!(
                            "v{} · {}",
                            v["version"].as_str()?,
                            v["change"].as_str()?
                        ))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            "nodes" => {
                message = graph
                    .nodes
                    .iter()
                    .map(|(id, node)| format!("{id} · {} · {}", node.label, node.state.label()))
                    .collect::<Vec<_>>()
                    .join("\n");
            }
            "+" => viewport = viewport.zoom(0.8, graph.bounds),
            "-" => viewport = viewport.zoom(1.25, graph.bounds),
            "left" => viewport = viewport.pan(-1.0, 0.0, graph.bounds),
            "right" => viewport = viewport.pan(1.0, 0.0, graph.bounds),
            "up" => viewport = viewport.pan(0.0, -1.0, graph.bounds),
            "down" => viewport = viewport.pan(0.0, 1.0, graph.bounds),
            "fit" => viewport = graph.bounds,
            _ => {
                let (action, argument) = command.split_once(' ').unwrap_or((command, ""));
                let argument = argument.trim();
                match action {
                    "version" | "compare" => {
                        let next_version = if action == "version" {
                            argument.to_owned()
                        } else {
                            version.clone()
                        };
                        let next_compare = if action == "compare" {
                            if argument == "none" {
                                None
                            } else {
                                Some(argument.to_owned())
                            }
                        } else {
                            compare.clone()
                        };
                        match self::graph(versions, &next_version, next_compare.as_deref()) {
                            Ok(next) => {
                                version = next_version;
                                compare = next_compare;
                                graph = next;
                                viewport = graph.bounds;
                            }
                            Err(error) => message = error.to_string(),
                        }
                    }
                    "select" => match graph.nodes.get(argument) {
                        Some(node) => {
                            let connections = graph
                                .edges
                                .iter()
                                .filter(|(a, b, _)| a == argument || b == argument)
                                .map(|(a, b, state)| format!("{a} → {b} ({})", state.label()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            message = format!(
                                "{} [{}] · {} · {}\n{}\nEvidência: {}\nConexões: {}",
                                node.label,
                                argument,
                                node.status,
                                node.state.label(),
                                node.detail,
                                if node.evidence.is_empty() {
                                    "ausente"
                                } else {
                                    &node.evidence
                                },
                                connections
                            );
                        }
                        None => message = "Componente desconhecido.".into(),
                    },
                    "export" if !argument.is_empty() => {
                        match save(&graph, viewport, Path::new(argument)) {
                            Ok(()) => message = "SVG exportado.".into(),
                            Err(error) => message = format!("Falha ao exportar: {error}"),
                        }
                    }
                    _ => message = HELP.into(),
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn snapshots() -> (Value, Value) {
        let node = |id: &str, label: &str, x: u32| {
            json!({
                "id": id, "label": label, "detail": "A & B < C", "status": "planned",
                "x": x, "y": 30, "w": 100, "h": 60
            })
        };
        let before = json!({"version": "1.0", "nodes": [node("a", "Anterior", 20),
            node("b", "Removido", 150)], "edges": [{"from": "a", "to": "b"}]});
        let current = json!({"version": "1.1", "nodes": [node("a", "A < & \"", 20),
            node("c", "Novo", 150)], "edges": [{"from": "a", "to": "c"}]});
        (current, before)
    }

    #[test]
    fn compares_nodes_and_edges_and_escapes_svg() {
        let (current, before) = snapshots();
        let graph = Graph::new(&current, Some(&before)).unwrap();
        assert_eq!(graph.nodes["a"].state, State::Changed);
        assert_eq!(graph.nodes["b"].state, State::Removed);
        assert_eq!(graph.nodes["c"].state, State::Added);
        assert!(
            graph
                .edges
                .contains(&("a".into(), "b".into(), State::Removed))
        );
        assert!(
            graph
                .edges
                .contains(&("a".into(), "c".into(), State::Added))
        );
        let svg = graph.svg(graph.bounds);
        assert!(svg.contains("A &lt; &amp; &quot;"));
        assert!(svg.contains("A &amp; B &lt; C"));
        assert!(svg.contains("stroke-dasharray"));
        assert!(!svg.contains("A <"));
        assert_eq!(xml("\u{1b}"), "�");
    }

    #[test]
    fn viewport_is_bounded_and_rendering_supports_zoom_and_pan() {
        let (current, _) = snapshots();
        let graph = Graph::new(&current, None).unwrap();
        let zoom = graph.bounds.zoom(0.5, graph.bounds);
        assert_eq!(zoom.w, graph.bounds.w / 2.0);
        assert_ne!(zoom.pan(1.0, 0.0, graph.bounds).x, zoom.x);
        let mut view = zoom;
        for _ in 0..100 {
            view = view.zoom(0.5, graph.bounds).pan(1.0, -1.0, graph.bounds);
        }
        assert_eq!(view.w, graph.bounds.w / 8.0);
        assert!(view.x <= graph.bounds.w * 1.5 - view.w);
        let display = Canvas::render(&graph, graph.bounds, 80, 24).display(false);
        assert!(display.contains("A < & \""));
        assert_eq!(display.lines().count(), 24);
        assert!(!display.contains('\x1b'));
    }

    #[test]
    fn rejects_invalid_geometry_and_missing_edge_endpoints() {
        let (mut current, _) = snapshots();
        current["nodes"][0]["w"] = json!(1e20);
        assert!(Graph::new(&current, None).is_err());
        let (mut current, _) = snapshots();
        current["edges"][0]["to"] = json!("unknown");
        assert!(Graph::new(&current, None).is_err());
    }
}
