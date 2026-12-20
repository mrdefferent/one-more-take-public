#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod actor;
mod alice;
mod audio;
mod backrooms;
mod bridge;
mod darkroom;
mod engine;
mod foyer;
mod game;
mod hall;
mod hunt;
mod kit;
mod negative;
mod perf;
mod prints;
mod puzzles;
#[cfg(test)]
mod routes;
mod scene;
mod story;
mod surfaces;
mod ui;
mod usher;
mod view;
const TITLE: &str = "Сеанс окончен";
fn main() {
    engine::start()
}
