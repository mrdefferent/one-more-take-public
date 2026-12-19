#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod actor;
mod alice;
mod audio;
mod backrooms;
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
use macroquad::prelude::*;
use ui::*;
const TITLE: &str = "Сеанс окончен";
fn conf() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: TITLE.into(),
            window_width: 1280,
            window_height: 720,
            high_dpi: true,
            ..Default::default()
        },
        draw_call_vertex_capacity: 12000,
        draw_call_index_capacity: 20000,
        ..Default::default()
    }
}
#[macroquad::main(conf)]
async fn main() {
    macroquad::rand::srand((macroquad::miniquad::date::now() * 1_000_000.) as u64);
    let mut u = Ui::new();
    u.resize();
    clear_background(BLACK);
    u.center(640., 320., TITLE, 60., CREAM);
    next_frame().await;
    let mut v = view::View::new();
    let mut game = game::Game::new(&v.blocks).await;
    let mut perf = perf::Perf::new();
    loop {
        u.resize();
        u.warm();
        let raw = get_frame_time();
        perf.tick(raw, &game.label());
        let dt = raw.clamp(0.0001, 0.08);
        if is_key_pressed(KeyCode::F4) {
            game.cycle_look()
        }
        game.tick(dt, &v.blocks);
        v.render(&game.run, game.frame());
        game.panels(&u, &mut v, &mut perf, dt);
        perf.draw(&u);
        if game.exit {
            break;
        }
        next_frame().await;
    }
}
