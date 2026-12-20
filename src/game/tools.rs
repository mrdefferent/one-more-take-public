//! Modal panels leave Page untouched. Never let a click reach the weapon below.
use super::*;
use crate::ui::{Ui, CREAM, FADE, GOLD};
#[derive(Default)]
pub struct Tools {
    pub open: bool,
    pub bag: bool,
    pub sandbox: bool,
    pub god: bool,
    pub freeze: bool,
    pub rapid: bool,
    pub fly: bool,
    pub map: bool,
    speed: usize,
    drag: Option<usize>,
}
const SPEED: [f32; 4] = [1., 1.5, 0.5, 0.25];
impl Game {
    pub fn before_test_run(&mut self) -> Option<Run> {
        self.before_test.take()
    }
    pub fn tick(&mut self, dt: f32, blocks: &[Block]) {
        if matches!(self.page, Page::Play) && self.catch.is_none() {
            let keys = self.nook.is_none();
            if is_key_pressed(KeyCode::F2) && keys {
                self.tools.open = !self.tools.open;
                self.tools.bag = false;
                self.tools.drag = None;
            } else if is_key_pressed(KeyCode::Tab) && keys && !self.tools.open {
                self.tools.bag = !self.tools.bag;
                self.tools.drag = None;
            }
            if self.tools.bag || self.tools.open {
                if self.grab {
                    set_cursor_grab(false);
                    show_mouse(true);
                    self.grab = false;
                }
                if is_key_pressed(KeyCode::Escape) {
                    self.tools.bag = false;
                    self.tools.open = false;
                    self.tools.drag = None;
                }
                return;
            }
        }
        self.update(dt * SPEED[self.tools.speed], blocks);
    }
    pub fn panels(&mut self, u: &Ui, v: &mut view::View, perf: &mut crate::perf::Perf, dt: f32) {
        if self.tools.open {
            self.console(u, v, perf);
            return;
        }
        if self.tools.bag {
            self.inventory_panel(u);
            return;
        }
        self.overlay(u, dt);
        if matches!(self.page, Page::Play) && self.tools.sandbox {
            u.txt(
                25.,
                672.,
                "F2    Тестовый режим  ·  сохранение отключено",
                18.,
                GOLD,
            );
            if self.tools.map {
                self.map(u, &v.blocks)
            }
        }
    }
    fn map(&self, u: &Ui, blocks: &[Block]) {
        let pt = self.run.pos();
        u.rect(978., 48., 270., 270., 0x100e13, 0.9);
        for b in blocks {
            let project = |p: Vec2| ((p - pt) * 10.).clamp(Vec2::splat(-134.), Vec2::splat(134.));
            let a = project(b.min);
            let d = project(b.max) - a;
            if d.x > 0. && d.y > 0. {
                u.rect(1113. + a.x, 183. + a.y, d.x, d.y, FADE, 0.85)
            }
        }
        let d = view::direction(self.run.yaw, 0.);
        u.rect(1110., 180., 6., 6., GOLD, 1.);
        u.rect(1111. + d.x * 10., 181. + d.z * 10., 4., 4., CREAM, 1.);
    }
    fn console(&mut self, u: &Ui, v: &mut view::View, perf: &mut crate::perf::Perf) {
        u.shade(0.78);
        u.panel(142., 49., 996., 622.);
        u.txt(184., 78., "Пульт киномеханика", 43., CREAM);
        u.txt(
            185.,
            141.,
            &format!(
                "АЛИСА   /   {}      ·      X {:.1}    Z {:.1}      ·      {:?}",
                v.actor_status(),
                self.run.x,
                self.run.z,
                self.run.stage
            ),
            21.,
            GOLD,
        );
        let t = &self.tools;
        let on = |v| if v { "ВКЛ" } else { "ВЫКЛ" };
        let names = [
            format!("Бессмертие   {}", on(t.god)),
            format!("Стоп ИИ   {}", on(t.freeze)),
            format!("Без перезарядки   {}", on(t.rapid)),
            format!("Полёт   {}", on(t.fly)),
            format!("Темп   ×{}", SPEED[t.speed]),
            format!("Коллизии   {}", on(t.map)),
            "Фойе · Алиса".into(),
            "Зал № 3".into(),
            "Архив".into(),
            "Вызвать Билетёра".into(),
            "Убрать врагов".into(),
            "Проверить захват".into(),
            "Выдать ключ и фото".into(),
            "Следующий этап".into(),
            "Обновить Алису".into(),
            format!("Счётчик FPS   {}", on(perf.shown)),
            "Откатить тест".into(),
            "Вернуться   F2".into(),
        ];
        for (i, name) in names.iter().enumerate() {
            if !u.btn(
                185. + (i % 3) as f32 * 306.,
                193. + (i / 3) as f32 * 61.,
                294.,
                49.,
                name,
            ) {
                continue;
            }
            if i < 14 && !self.tools.sandbox {
                self.before_test = Some(self.run.clone());
                self.tools.sandbox = true
            }
            match i {
                0 => self.tools.god = !self.tools.god,
                1 => self.tools.freeze = !self.tools.freeze,
                2 => self.tools.rapid = !self.tools.rapid,
                3 => {
                    self.tools.fly = !self.tools.fly;
                    if !self.tools.fly {
                        self.height = 1.62;
                    }
                }
                4 => self.tools.speed = (self.tools.speed + 1) % SPEED.len(),
                5 => self.tools.map = !self.tools.map,
                6..=9 => {
                    match i {
                        6 => self.run.move_to(-4.7, 1.2, 0.),
                        7 => {
                            self.run.move_to(3.75, -9., 0.);
                            self.open = 1.;
                            self.door = true;
                        }
                        8 => self.run.move_to(52., -2., 0.),
                        _ => {
                            self.run.move_to(40., -2., 0.);
                            self.run.stage = Stage::Tape;
                            self.run.usher_gone = false;
                            self.run.usher_hits = 0;
                            self.tools.freeze = false;
                        }
                    }
                    hunt::reset_at(&mut self.world, self.run.pos());
                    if i == 9 {
                        self.world.resource_mut::<Threat>().pos = vec2(40., -6.);
                    }
                    self.events = Default::default();
                    self.events.grace = 2.;
                    self.chase = false;
                    self.tools.open = false;
                }
                10 => {
                    self.run.usher_gone = true;
                    self.run.exposed = 3;
                    self.events = Default::default();
                    self.chase = false;
                }
                11 => {
                    let d = view::direction(self.run.yaw, self.run.pitch);
                    self.catch = Some(Grab::new(
                        self.eye(),
                        d,
                        self.run.pos() + view::direction(self.run.yaw, 0.).xz() * 1.5,
                    ));
                    self.tools.open = false;
                    self.audio.hush_all();
                }
                12 => {
                    self.run.photo = true;
                    self.run.stage = self.run.stage.max(Stage::First);
                }
                13 => {
                    let r = &mut self.run;
                    r.stage = next(r.stage);
                    if r.stage >= Stage::Case {
                        r.seats = 3
                    }
                    if r.stage == Stage::Finish && r.ending == 0 {
                        r.ending = 1;
                    }
                }
                14 => v.reload(),
                15 => perf.shown = !perf.shown,
                16 => {
                    if let Some(r) = self.before_test.take() {
                        self.begin(r)
                    } else {
                        self.tools = Tools::default()
                    }
                }
                _ => self.tools.open = false,
            }
            break;
        }
        u.txt(
            185.,
            574.,
            "Тесты временные. Сохранения заблокированы до отката. Полёт — пробел / Ctrl.",
            20.,
            FADE,
        );
        u.txt(
            185.,
            611.,
            "Esc   /   закрыть                             F2   /   пульт доступен во время игры",
            19.,
            GOLD,
        );
    }
    fn inventory_panel(&mut self, u: &Ui) {
        u.shade(0.75);
        u.panel(152., 108., 976., 504.);
        u.txt(198., 141., "Содержимое сумки", 42., CREAM);
        u.txt(938., 155., "TAB   /   Закрыть", 19., GOLD);
        let items = self.run.inventory();
        for (i, (name, _)) in items.iter().enumerate() {
            let x = 198. + (i % 4) as f32 * 224.;
            let y = 224. + (i / 4) as f32 * 89.;
            let hover = u.hover(x, y, 212., 78.);
            u.rect(
                x,
                y,
                212.,
                78.,
                if hover || i == self.run.selected {
                    GOLD
                } else {
                    0x705849
                },
                0.9,
            );
            u.rect(
                x + 2.,
                y + 2.,
                208.,
                74.,
                if hover { 0x623325 } else { 0x201819 },
                1.,
            );
            u.txt(x + 12., y + 6., &(i + 1).to_string(), 16., FADE);
            u.center(
                x + 106.,
                y + 26.,
                if name.is_empty() { "·" } else { name },
                24.,
                CREAM,
            );
            if hover {
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.run.selected = i;
                    if !name.is_empty() {
                        self.tools.drag = Some(i)
                    }
                }
                if is_mouse_button_released(MouseButton::Left) {
                    if let Some(from) = self.tools.drag.take() {
                        if self
                            .run
                            .kit
                            .combine(self.run.order[from], self.run.order[i])
                        {
                            self.run.selected =
                                self.run.order.iter().position(|&id| id == 6).unwrap_or(0);
                            self.audio.fx("paper");
                            return;
                        }
                        self.run.order.swap(from, i);
                        self.run.selected = i;
                    }
                }
                if is_mouse_button_pressed(MouseButton::Right) && !name.is_empty() {
                    self.run.selected = i;
                    self.tools.bag = false;
                    self.tools.drag = None;
                    self.inspect();
                    return;
                }
            }
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.tools.drag = None
        }
        let (name, desc) = self.run.inventory()[self.run.selected];
        u.txt(
            198.,
            425.,
            if name.is_empty() {
                "Пустой карман"
            } else {
                name
            },
            25.,
            GOLD,
        );
        let id = self.run.order[self.run.selected];
        if !name.is_empty() {
            if is_key_pressed(KeyCode::KeyE) && self.run.kit.equip(id) {
                self.tools.bag = false;
                self.audio.fx("cut");
                return;
            }
            crate::usher::preview(
                id,
                u.o + vec2(972., 489.) * u.scale,
                u.scale,
                get_time() as f32 + u.mouse.x * 0.006,
            );
        }
        u.wrap(198., 467., 643., desc, 21., CREAM);
        u.txt(
            198.,
            554.,
            "ЛКМ   Перенести / соединить         ПКМ   Осмотреть         E   Взять оружие / лечиться",
            20.,
            FADE,
        );
    }
    pub(super) fn inspect(&mut self) {
        let (title, body) = self.run.inventory()[self.run.selected];
        if title.is_empty() {
            self.toast = ("Слот пуст", 1.5);
            return;
        }
        self.enter(if self.run.order[self.run.selected] == 3 {
            Page::Photograph
        } else {
            Page::Note(title, body)
        });
    }
}
fn next(s: Stage) -> Stage {
    use Stage::*;
    let stages = [
        Meet, Phone, Key, First, Seats, Case, Power, Mic, Show, Screen, Stub, Warn, Archive, Board,
        Motor, Tape, FindNote, Pipes, Safe, Edit, Alarm, Escape, Home, Finish,
    ];
    stages.get(s as usize + 1).copied().unwrap_or(Finish)
}
