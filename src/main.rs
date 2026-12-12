// Hide the console window on Windows in release builds (double-click friendly).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Vec2};
use enigo::{Direction::Click, Enigo, Key, Keyboard, Settings};
use std::{
    hash::{BuildHasher, RandomState},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

// Muted dark palette.
const BG: Color32 = Color32::from_rgb(0x16, 0x17, 0x1b);
const CARD: Color32 = Color32::from_rgb(0x1f, 0x21, 0x27);
const TEXT: Color32 = Color32::from_rgb(0xd4, 0xd5, 0xd9);
const MUTED: Color32 = Color32::from_rgb(0x8a, 0x8d, 0x96);
const TITLE_RED: Color32 = Color32::from_rgb(0xc9, 0x4f, 0x57);
const GREEN: Color32 = Color32::from_rgb(0x6f, 0xb3, 0x8f);
const GREEN_BTN: Color32 = Color32::from_rgb(0x3a, 0x6b, 0x55);
const RED_BTN: Color32 = Color32::from_rgb(0x7d, 0x40, 0x47);
const OFF_BTN: Color32 = Color32::from_rgb(0x26, 0x28, 0x2e);

/// Runs the clicker loop until `stop` is set; counts every Enter press.
fn run_bot(stop: Arc<AtomicBool>, count: Arc<AtomicU64>) {
    let mut enigo = match Enigo::new(&Settings::default()) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("Failed to initialise enigo: {err}");
            return;
        }
    };
    while !stop.load(Ordering::Relaxed) {
        if let Err(err) = enigo.key(Key::Return, Click) {
            eprintln!("Failed to send key: {err}");
            return;
        }
        count.fetch_add(1, Ordering::Relaxed);
        let jitter = RandomState::new().hash_one(0u8) % 4001;
        let wait = Duration::from_millis(2000 + jitter);

        // Sleep in small slices so Stop reacts quickly.
        let wake = Instant::now() + wait;
        while Instant::now() < wake && !stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
        }
    }
}

struct App {
    stop: Arc<AtomicBool>,
    count: Arc<AtomicU64>,
    handle: Option<JoinHandle<()>>,
}

impl App {
    fn new() -> Self {
        Self {
            stop: Arc::new(AtomicBool::new(false)),
            count: Arc::new(AtomicU64::new(0)),
            handle: None,
        }
    }

    fn is_running(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| !h.is_finished())
    }

    fn start(&mut self) {
        if self.is_running() {
            return;
        }
        self.stop = Arc::new(AtomicBool::new(false));
        self.count.store(0, Ordering::Relaxed);
        let (stop, count) = (self.stop.clone(), self.count.clone());
        self.handle = Some(thread::spawn(move || run_bot(stop, count)));
    }

    fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn big_button(ui: &mut egui::Ui, label: &str, enabled: bool, fill: Color32, size: Vec2) -> bool {
    let (fill, text) = if enabled {
        (fill, TEXT)
    } else {
        (OFF_BTN, MUTED)
    };
    let button = egui::Button::new(RichText::new(label).size(22.0).strong().color(text))
        .fill(fill)
        .corner_radius(CornerRadius::same(10))
        .min_size(size);
    ui.add_enabled(enabled, button).clicked()
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let running = self.is_running();

        let frame = egui::Frame::new().fill(BG).inner_margin(Margin::same(14));
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            // Title
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("Give me horde!")
                        .size(22.0)
                        .strong()
                        .color(TITLE_RED),
                );
                ui.add_space(10.0);

                // Status pill
                let (text, color) = if running {
                    ("RUNNING", GREEN)
                } else {
                    ("STOPPED", MUTED)
                };
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.6)))
                    .corner_radius(CornerRadius::same(20))
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        // The dot is drawn as a shape so we don't depend on any font
                        // containing the "●" glyph.
                        let resp = ui.label(RichText::new(text).size(15.0).strong().color(color));
                        let dot = resp.rect.left_center() - Vec2::new(12.0, 0.0);
                        ui.painter().circle_filled(dot, 4.5, color);
                    });
            });

            ui.add_space(16.0);

            // Two big buttons filling the row.
            let gap = ui.spacing().item_spacing.x;
            let size = Vec2::new((ui.available_width() - gap) / 2.0, 96.0);
            ui.horizontal(|ui| {
                if big_button(ui, "Start", !running, GREEN_BTN, size) {
                    self.start();
                }
                if big_button(ui, "Stop", running, RED_BTN, size) {
                    self.stop();
                }
            });

            ui.add_space(16.0);

            // Description
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "It's simply an “Enter clicker” - it simulates pressing the Enter key \
                         at 2-6-second intervals. The time interval was determined through \
                         trial and error, because if the interval is shorter, Blizzard seems \
                         to catch on and logs you out.",
                    )
                    .size(16.0)
                    .color(MUTED),
                )
                .wrap(),
            );

            // Counter pinned to the bottom.
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(self.count.load(Ordering::Relaxed).to_string())
                        .size(30.0)
                        .strong()
                        .color(TEXT),
                );
                ui.label(RichText::new("Enter presses").size(12.0).color(MUTED));
            });
        });

        // Keep the status label and counter fresh.
        ui.request_repaint_after(Duration::from_millis(100));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.stop();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("give-me-horde")
            .with_inner_size([200.0, 490.0])
            .with_min_inner_size([200.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Give me horde!",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new()))
        }),
    )
}
