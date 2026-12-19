//! Frame-time monitor. F3 toggles an on-screen readout; setting SEANS_PERF=1 also appends
//! every slow frame (> 33 ms) to perf.log, with a label for what was on screen.
use macroquad::prelude::*;
use std::{collections::VecDeque, io::Write};
pub struct Perf {
    recent: VecDeque<f32>,
    pub shown: bool,
    log: bool,
    clock: f32,
}
impl Perf {
    pub fn new() -> Self {
        Self {
            recent: VecDeque::new(),
            shown: false,
            log: std::env::var_os("SEANS_PERF").is_some(),
            clock: 0.,
        }
    }
    /// Call once per frame with the raw (unclamped) frame time and a label for the current page.
    pub fn tick(&mut self, raw: f32, label: &str) {
        self.clock += raw;
        self.recent.push_back(raw);
        while self.recent.len() > 240 {
            self.recent.pop_front();
        }
        if is_key_pressed(KeyCode::F3) {
            self.shown = !self.shown
        }
        if self.log && raw > 0.033 {
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("perf.log")
            {
                let _ = writeln!(f, "{:8.2}s  {:6.1} ms  {label}", self.clock, raw * 1000.);
            }
        }
    }
    pub fn draw(&self) {
        if !self.shown || self.recent.is_empty() {
            return;
        }
        let n = self.recent.len() as f32;
        let avg = self.recent.iter().sum::<f32>() / n;
        let worst = self.recent.iter().copied().fold(0., f32::max);
        let slow = self.recent.iter().filter(|t| **t > 0.025).count();
        let text = format!(
            "{:.0} FPS   среднее {:.1} мс   худший {:.0} мс   тяжёлых кадров {}/{}",
            1. / avg.max(1e-4),
            avg * 1000.,
            worst * 1000.,
            slow,
            self.recent.len()
        );
        draw_rectangle(8., 8., 520., 26., Color::new(0., 0., 0., 0.62));
        draw_text(&text, 14., 27., 20., Color::new(0.75, 1., 0.75, 1.));
    }
}
