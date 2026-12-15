use super::{Graph, R, Rect, State, graph, save};
use eframe::egui::{self, Color32, FontId, Pos2, Sense, Stroke, StrokeKind, Vec2, vec2};
use serde_json::Value;
use std::path::Path;

#[derive(Clone, Copy)]
struct Transform {
    view: Rect,
    origin: Pos2,
    scale: f32,
}

impl Transform {
    fn new(view: Rect, canvas: egui::Rect) -> Self {
        let scale = (canvas.width() / view.w as f32)
            .min(canvas.height() / view.h as f32)
            .max(0.0001);
        let origin = canvas.center() - vec2(view.w as f32, view.h as f32) * (scale / 2.0);
        Self {
            view,
            origin,
            scale,
        }
    }

    fn point(self, x: f64, y: f64) -> Pos2 {
        self.origin + vec2((x - self.view.x) as f32, (y - self.view.y) as f32) * self.scale
    }

    fn world(self, p: Pos2) -> (f64, f64) {
        let v = (p - self.origin) / self.scale;
        (self.view.x + f64::from(v.x), self.view.y + f64::from(v.y))
    }

    fn rect(self, r: Rect) -> egui::Rect {
        egui::Rect::from_min_max(self.point(r.x, r.y), self.point(r.x + r.w, r.y + r.h))
    }

    fn zoom_at(self, factor: f64, anchor: Pos2, bounds: Rect) -> Rect {
        let (x, y) = self.world(anchor);
        let zoom = self.view.zoom(factor, bounds);
        let ratio = zoom.w / self.view.w;
        Rect {
            x: x - (x - self.view.x) * ratio,
            y: y - (y - self.view.y) * ratio,
            ..zoom
        }
        .bounded(bounds)
    }

    fn pan(self, delta: Vec2, bounds: Rect) -> Rect {
        Rect {
            x: self.view.x - f64::from(delta.x / self.scale),
            y: self.view.y - f64::from(delta.y / self.scale),
            ..self.view
        }
        .bounded(bounds)
    }
}

fn colors(state: State) -> (Color32, Color32) {
    let (fill, stroke) = match state {
        State::Same => ((237, 242, 247), (115, 136, 156)),
        State::Added => ((225, 244, 238), (22, 119, 91)),
        State::Changed => ((255, 240, 206), (168, 107, 19)),
        State::Removed => ((254, 230, 230), (184, 61, 72)),
    };
    (
        Color32::from_rgb(fill.0, fill.1, fill.2),
        Color32::from_rgb(stroke.0, stroke.1, stroke.2),
    )
}

struct Atlas {
    versions: Vec<Value>,
    version: String,
    comparison: Option<String>,
    graph: Graph,
    view: Rect,
    selected: Option<String>,
    export_path: String,
    notice: String,
    smoke_frames: Option<u8>,
}

impl Atlas {
    fn new(versions: &[Value], version: &str, compare: Option<&str>) -> R<Self> {
        let graph = graph(versions, version, compare)?;
        let view = graph.bounds;
        Ok(Self {
            versions: versions.to_vec(),
            version: version.into(),
            comparison: compare.map(str::to_owned),
            graph,
            view,
            selected: None,
            export_path: "atlas-vista.svg".into(),
            notice: String::new(),
            smoke_frames: std::env::var_os("MESH_ATLAS_DESKTOP_SMOKE").map(|_| 0),
        })
    }

    fn refresh(&mut self) {
        match graph(&self.versions, &self.version, self.comparison.as_deref()) {
            Ok(graph) => {
                self.view = graph.bounds;
                self.graph = graph;
                self.selected = None;
                self.notice.clear();
            }
            Err(error) => self.notice = error.to_string(),
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Ideal Mesh");
            ui.separator();
            ui.label("Versão");
            let mut changed = false;
            egui::ComboBox::from_id_salt("atlas-version")
                .selected_text(&self.version)
                .show_ui(ui, |ui| {
                    for v in &self.versions {
                        if let Some(version) = v["version"].as_str() {
                            changed |= ui
                                .selectable_value(&mut self.version, version.to_owned(), version)
                                .changed();
                        }
                    }
                });
            ui.label("Comparar");
            let mut comparison = self.comparison.clone().unwrap_or_else(|| "none".into());
            egui::ComboBox::from_id_salt("atlas-compare")
                .selected_text(if comparison == "none" {
                    "Nenhuma"
                } else {
                    &comparison
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut comparison, "none".into(), "Nenhuma")
                        .changed();
                    for v in &self.versions {
                        if let Some(version) = v["version"].as_str() {
                            changed |= ui
                                .selectable_value(&mut comparison, version.to_owned(), version)
                                .changed();
                        }
                    }
                });
            self.comparison = (comparison != "none").then_some(comparison);
            if changed {
                self.refresh();
            }
            if ui.button("−").on_hover_text("Diminuir zoom").clicked() {
                self.view = self.view.zoom(1.25, self.graph.bounds);
            }
            ui.label(format!("{:.0}%", self.graph.bounds.w / self.view.w * 100.0));
            if ui.button("+").on_hover_text("Aumentar zoom").clicked() {
                self.view = self.view.zoom(0.8, self.graph.bounds);
            }
            if ui.button("Ajustar").clicked() {
                self.view = self.graph.bounds;
            }
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(change) = self
                .versions
                .iter()
                .find(|v| v["version"] == self.version)
                .and_then(|v| v["change"].as_str())
            {
                ui.strong("Histórico da versão");
                ui.label(change);
                ui.separator();
            }
            if self.comparison.is_some() {
                ui.horizontal_wrapped(|ui| {
                    for state in [State::Added, State::Changed, State::Removed, State::Same] {
                        let marker = match state {
                            State::Added => Color32::from_rgb(55, 190, 135),
                            State::Changed => Color32::from_rgb(230, 165, 55),
                            State::Removed => Color32::from_rgb(225, 85, 105),
                            State::Same => Color32::from_rgb(145, 165, 185),
                        };
                        ui.colored_label(marker, format!("■ {}", state.label()));
                    }
                });
                ui.separator();
            }
            ui.heading("Componentes");
            ui.label("Selecione um bloco no mapa ou na lista.");
            if let Some(id) = &self.selected
                && let Some(node) = self.graph.nodes.get(id)
            {
                ui.separator();
                ui.strong(&node.label);
                ui.label(format!("{id} · {} · {}", node.status, node.state.label()));
                ui.label(&node.detail);
                ui.label(format!(
                    "Evidência: {}",
                    if node.evidence.is_empty() {
                        "ausente"
                    } else {
                        &node.evidence
                    }
                ));
                for (from, to, state) in &self.graph.edges {
                    if from == id || to == id {
                        ui.label(format!("{from} → {to} · {}", state.label()));
                    }
                }
            }
            ui.separator();
            for (id, node) in &self.graph.nodes {
                if ui
                    .selectable_label(
                        self.selected.as_ref() == Some(id),
                        format!("{} · {}", node.label, node.state.label()),
                    )
                    .clicked()
                {
                    self.selected = Some(id.clone());
                }
            }
            ui.separator();
            ui.heading("Exportar SVG");
            ui.text_edit_singleline(&mut self.export_path);
            if ui.button("Salvar vista").clicked() {
                self.notice = match save(&self.graph, self.view, Path::new(&self.export_path)) {
                    Ok(()) => "SVG exportado.".into(),
                    Err(error) => format!("Falha ao exportar: {error}"),
                };
            }
            if !self.notice.is_empty() {
                ui.label(&self.notice);
            }
        });
    }

    fn map(&mut self, ui: &mut egui::Ui) {
        let size = ui.available_size().max(vec2(1.0, 1.0));
        let (canvas, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let mut transform = Transform::new(self.view, canvas);
        if response.dragged() {
            self.view = transform.pan(response.drag_delta(), self.graph.bounds);
            transform = Transform::new(self.view, canvas);
        }
        if let Some(pointer) = response.hover_pos() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let factor = f64::from((-scroll * 0.002).exp().clamp(0.7, 1.4));
                self.view = transform.zoom_at(factor, pointer, self.graph.bounds);
                transform = Transform::new(self.view, canvas);
            }
        }
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let (x, y) = transform.world(pointer);
            self.selected = self.graph.nodes.iter().rev().find_map(|(id, node)| {
                let r = node.rect;
                (x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h).then(|| id.clone())
            });
        }
        let painter = ui.painter().with_clip_rect(canvas);
        painter.rect_filled(canvas, 0.0, Color32::from_rgb(248, 250, 252));
        for (from, to, state) in &self.graph.edges {
            let a = self.graph.nodes[from].rect;
            let b = self.graph.nodes[to].rect;
            let color = if *state == State::Same {
                Color32::from_rgb(150, 168, 184)
            } else {
                colors(*state).1
            };
            painter.line_segment(
                [
                    transform.point(a.x + a.w / 2.0, a.y + a.h / 2.0),
                    transform.point(b.x + b.w / 2.0, b.y + b.h / 2.0),
                ],
                Stroke::new(1.5, color),
            );
        }
        for (id, node) in &self.graph.nodes {
            let rect = transform.rect(node.rect);
            if !rect.intersects(canvas) {
                continue;
            }
            let (fill, stroke) = colors(node.state);
            let selected = self.selected.as_ref() == Some(id);
            painter.rect_filled(rect, 6.0, fill);
            painter.rect_stroke(
                rect,
                6.0,
                Stroke::new(
                    if selected { 3.0 } else { 1.5 },
                    if selected {
                        Color32::from_rgb(20, 90, 180)
                    } else {
                        stroke
                    },
                ),
                StrokeKind::Inside,
            );
            let clipped = painter.with_clip_rect(rect.intersect(canvas));
            let scale = transform.scale.clamp(0.65, 1.5);
            clipped.text(
                rect.min + vec2(10.0, 9.0) * scale,
                egui::Align2::LEFT_TOP,
                &node.label,
                FontId::proportional(15.0 * scale),
                Color32::from_rgb(20, 44, 64),
            );
            clipped.text(
                rect.min + vec2(10.0, 32.0) * scale,
                egui::Align2::LEFT_TOP,
                &node.detail,
                FontId::proportional(11.0 * scale),
                Color32::from_rgb(50, 70, 85),
            );
        }
    }
}

impl eframe::App for Atlas {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("toolbar").show(ui, |ui| self.toolbar(ui));
        egui::Panel::right("details")
            .default_size(260.0)
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default().show(ui, |ui| self.map(ui));
        if let Some(frames) = &mut self.smoke_frames {
            *frames += 1;
            if *frames == 3 {
                println!("P483_DESKTOP_RENDERED");
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ui.ctx().request_repaint();
            }
        }
    }
}

pub(super) fn run(versions: &[Value], version: &str, compare: Option<&str>) -> R<()> {
    let app = Atlas::new(versions, version, compare)?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 800.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Ideal Mesh — Atlas",
        options,
        Box::new(move |_| Ok(Box::new(app))),
    )
    .map_err(|e| format!("falha no atlas desktop: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_round_trips_and_zoom_preserves_pointer() {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 1200.0,
            h: 800.0,
        };
        let canvas = egui::Rect::from_min_size(egui::pos2(20.0, 30.0), vec2(900.0, 600.0));
        let transform = Transform::new(bounds, canvas);
        let anchor = transform.point(500.0, 300.0);
        let zoomed = transform.zoom_at(0.8, anchor, bounds);
        let (x, y) = Transform::new(zoomed, canvas).world(anchor);
        assert!((x - 500.0).abs() < 0.01 && (y - 300.0).abs() < 0.01);
        let panned = Transform::new(zoomed, canvas).pan(vec2(30.0, 0.0), bounds);
        assert!(panned.x < zoomed.x);
    }

    #[test]
    fn map_selects_components_and_zooms_from_input() {
        let versions = vec![serde_json::json!({
            "version": "1.0",
            "nodes": [{"id": "core", "label": "Core", "detail": "Detalhe",
                "status": "planned", "x": 30, "y": 30, "w": 100, "h": 60}],
            "edges": []
        })];
        let mut atlas = Atlas::new(&versions, "1.0", None).unwrap();
        let context = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0));
        let mut pointer = egui::Pos2::ZERO;
        let mut frame = |events| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = context.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let transform = Transform::new(atlas.view, ui.available_rect_before_wrap());
                    pointer = transform.point(80.0, 60.0);
                    atlas.map(ui);
                });
            });
            output.textures_delta.clear();
            pointer
        };
        let target = frame(Vec::new());
        let button = |pressed| egui::Event::PointerButton {
            pos: target,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![egui::Event::PointerMoved(target), button(true)]);
        frame(vec![button(false)]);
        frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 100.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        }]);
        assert_eq!(atlas.selected.as_deref(), Some("core"));
        assert!(atlas.view.w < atlas.graph.bounds.w);
    }
}
