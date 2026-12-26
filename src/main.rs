use eframe::egui;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use std::{
    sync::mpsc::{self, Receiver},
    time::Instant,
};

// assets/config.toml is embedded at build time together with assets/atlas.webp.
// See README.md for how to prepare both files from a video or from photos.
const CONFIG: &str = include_str!("../assets/config.toml");

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Video,
    Photos,
}

#[derive(Clone, Copy)]
struct Config {
    mode: Mode,
    frame_count: usize,
    cols: usize,
    frame_w: f32,
    frame_h: f32,
    fps: f32,
    rotate_secs: f32,
}

impl Config {
    fn parse(text: &str) -> Self {
        let get = |key: &str| -> Option<&str> {
            text.lines().find_map(|line| {
                let (k, v) = line.split_once('=')?;
                (k.trim() == key).then(|| v.trim().trim_matches('"'))
            })
        };
        let num = |key: &str, default: f32| {
            get(key).and_then(|v| v.parse().ok()).unwrap_or(default)
        };
        Self {
            mode: if get("mode") == Some("photos") {
                Mode::Photos
            } else {
                Mode::Video
            },
            frame_count: num("frame_count", 1.0) as usize,
            cols: num("cols", 1.0) as usize,
            frame_w: num("frame_w", 360.0),
            frame_h: num("frame_h", 640.0),
            fps: num("fps", 20.0),
            rotate_secs: num("rotate_secs", 5.0),
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    ToggleVisible,
    TogglePassthrough,
    NextPhoto,
}

struct KarinaApp {
    texture: egui::TextureHandle,
    atlas_w: f32,
    atlas_h: f32,
    config: Config,
    started: Instant,
    visible: bool,
    passthrough: bool,
    photo_offset: usize,
    actions: Receiver<Action>,
    _hotkeys: Option<GlobalHotKeyManager>,
}

impl KarinaApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::parse(CONFIG);
        let image = image::load_from_memory(include_bytes!("../assets/atlas.webp"))
            .expect("assets/atlas.webp decode")
            .to_rgba8();
        let (atlas_w, atlas_h) = (image.width() as f32, image.height() as f32);
        let size = [image.width() as usize, image.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
        let texture = cc
            .egui_ctx
            .load_texture("karina-atlas", color_image, egui::TextureOptions::LINEAR);

        let (tx, actions) = mpsc::channel();
        let hotkeys = GlobalHotKeyManager::new().ok();
        if let Some(manager) = &hotkeys {
            let toggle = HotKey::new(Some(Modifiers::ALT), Code::KeyK);
            let passthrough = HotKey::new(Some(Modifiers::ALT), Code::KeyL);
            let next = HotKey::new(Some(Modifiers::ALT), Code::KeyN);
            let (toggle_id, passthrough_id, next_id) = (toggle.id(), passthrough.id(), next.id());
            for hotkey in [toggle, passthrough, next] {
                if let Err(err) = manager.register(hotkey) {
                    eprintln!("hotkey register failed: {err}");
                }
            }

            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                let receiver = GlobalHotKeyEvent::receiver();
                while let Ok(event) = receiver.recv() {
                    if event.state != HotKeyState::Pressed {
                        continue;
                    }
                    let action = if event.id == toggle_id {
                        Action::ToggleVisible
                    } else if event.id == passthrough_id {
                        Action::TogglePassthrough
                    } else if event.id == next_id {
                        Action::NextPhoto
                    } else {
                        continue;
                    };
                    if tx.send(action).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        }

        Self {
            texture,
            atlas_w,
            atlas_h,
            config,
            started: Instant::now(),
            visible: true,
            passthrough: false,
            photo_offset: 0,
            actions,
            _hotkeys: hotkeys,
        }
    }

    fn frame_index(&self) -> usize {
        let cfg = &self.config;
        match cfg.mode {
            // Ping-pong loop so the clip does not jump at the seam.
            Mode::Video => {
                if cfg.frame_count < 2 {
                    return 0;
                }
                let sequence_len = cfg.frame_count * 2 - 2;
                let pos =
                    (self.started.elapsed().as_secs_f32() * cfg.fps) as usize % sequence_len;
                if pos < cfg.frame_count {
                    pos
                } else {
                    sequence_len - pos
                }
            }
            Mode::Photos => {
                let auto = (self.started.elapsed().as_secs_f32() / cfg.rotate_secs) as usize;
                (auto + self.photo_offset) % cfg.frame_count.max(1)
            }
        }
    }
}

impl eframe::App for KarinaApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(action) = self.actions.try_recv() {
            match action {
                Action::ToggleVisible => {
                    self.visible = !self.visible;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
                }
                Action::TogglePassthrough => {
                    self.passthrough = !self.passthrough;
                    ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(
                        self.passthrough,
                    ));
                }
                Action::NextPhoto => {
                    self.photo_offset += 1;
                }
            }
        }

        // Fallback: Option+K/L/N while the widget window has focus,
        // in case global hotkey registration is unavailable.
        let (alt_k, alt_l, alt_n) = ctx.input(|i| {
            (
                i.modifiers.alt && i.key_pressed(egui::Key::K),
                i.modifiers.alt && i.key_pressed(egui::Key::L),
                i.modifiers.alt && i.key_pressed(egui::Key::N),
            )
        });
        if alt_k {
            self.visible = !self.visible;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
        }
        if alt_l {
            self.passthrough = !self.passthrough;
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(self.passthrough));
        }
        if alt_n {
            self.photo_offset += 1;
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let response =
                    ui.interact(rect, ui.id().with("karina-drag"), egui::Sense::click_and_drag());

                // Bottom-right corner drag resizes; elsewhere drag moves.
                let corner = egui::Rect::from_min_max(
                    rect.max - egui::vec2(36.0, 36.0),
                    rect.max,
                );
                let corner_response = ui.interact(
                    corner,
                    ui.id().with("karina-resize"),
                    egui::Sense::drag(),
                );
                if corner_response.dragged() {
                    let delta = corner_response.drag_delta();
                    let height = (rect.height() + delta.y).clamp(160.0, 900.0);
                    let width = height * (self.config.frame_w / self.config.frame_h);
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        width, height,
                    )));
                } else if response.drag_started_by(egui::PointerButton::Primary)
                    && !corner_response.hovered()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if response.clicked() && self.config.mode == Mode::Photos {
                    self.photo_offset += 1;
                }

                let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.1 {
                    let current = rect.size();
                    let height = (current.y + scroll * 0.6).clamp(160.0, 900.0);
                    let width = height * (self.config.frame_w / self.config.frame_h);
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        width, height,
                    )));
                }

                response.context_menu(|ui| {
                    if self.config.mode == Mode::Photos
                        && ui.button("Next photo (Option+N)").clicked()
                    {
                        self.photo_offset += 1;
                        ui.close();
                    }
                    if ui.button("Toggle click-through (Option+L)").clicked() {
                        self.passthrough = !self.passthrough;
                        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(
                            self.passthrough,
                        ));
                        ui.close();
                    }
                    if ui.button("Hide (Option+K)").clicked() {
                        self.visible = false;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                        ui.close();
                    }
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                let cfg = &self.config;
                let idx = self.frame_index();
                let col = (idx % cfg.cols) as f32;
                let row = (idx / cfg.cols) as f32;
                let uv = egui::Rect::from_min_max(
                    egui::pos2(
                        (col * cfg.frame_w + 0.5) / self.atlas_w,
                        (row * cfg.frame_h + 0.5) / self.atlas_h,
                    ),
                    egui::pos2(
                        ((col + 1.0) * cfg.frame_w - 0.5) / self.atlas_w,
                        ((row + 1.0) * cfg.frame_h - 0.5) / self.atlas_h,
                    ),
                );
                ui.painter()
                    .image(self.texture.id(), rect, uv, egui::Color32::WHITE);
            });

        let interval = match self.config.mode {
            Mode::Video => 50,
            Mode::Photos => 250,
        };
        ctx.request_repaint_after(std::time::Duration::from_millis(interval));
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_title("KarinaWidget")
        .with_inner_size([236.0, 420.0])
        .with_transparent(true)
        .with_decorations(false)
        .with_has_shadow(false)
        .with_always_on_top()
        .with_resizable(false);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "KarinaWidget",
        options,
        Box::new(|cc| Ok(Box::new(KarinaApp::new(cc)))),
    )
}
