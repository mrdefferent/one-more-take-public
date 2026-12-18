//! First person navigation, scheduling, input and checkpoints.
use crate::{
    audio::Audio,
    hunt::{self, Sense, Threat},
    puzzles::Puzzle,
    scene::{self, Block},
    story::*,
    view::{self, Frame},
};
use bevy_ecs::prelude::{Schedule, World};
use macroquad::prelude::*;
pub struct Game {
    pub run: Run,
    pub page: Page,
    pub prefs: Settings,
    pub slots: [Option<Run>; 4],
    pub puzzle: Puzzle,
    pub world: World,
    pub schedule: Schedule,
    pub audio: Audio,
    pub hidden: bool,
    pub pinned: bool,
    pub bag: f32,
    pub just_opened: bool,
    pub open: f32,
    pub door: bool,
    pub step: f32,
    pub height: f32,
    pub line: usize,
    pub typed: f32,
    pub alarm: f32,
    pub scare: f32,
    pub toast: (&'static str, f32),
    pub exit: bool,
    pub grab: bool,
    pub from_menu: bool,
    pub target: Option<Point>,
    pub time: f32,
    pub resume: Option<Page>,
    pub pulse: f32,
    pub chase: bool,
    pub hint: f32,
}
impl Game {
    pub async fn new(blocks: &[Block]) -> Self {
        let mut world = World::new();
        hunt::install(&mut world, blocks);
        let mut schedule = Schedule::default();
        schedule.add_systems(hunt::update);
        let prefs: Settings = read("preferences.json").unwrap_or_default();
        if prefs.fullscreen {
            set_fullscreen(true)
        }
        Self {
            run: Run::default(),
            page: Page::Title,
            prefs,
            slots: FILES.map(|f| read::<Run>(f).filter(|r| r.selected < 4)),
            world,
            schedule,
            puzzle: Puzzle::default(),
            audio: Audio::new().await,
            hidden: false,
            pinned: false,
            bag: 0.,
            just_opened: false,
            open: 0.,
            door: false,
            step: 0.,
            height: 1.62,
            line: 0,
            typed: 0.,
            alarm: 0.,
            scare: 0.,
            toast: ("", 0.),
            exit: false,
            grab: false,
            from_menu: false,
            target: None,
            time: 0.,
            resume: None,
            pulse: 0.,
            chase: false,
            hint: 0.,
        }
    }
    pub fn begin(&mut self, r: Run) {
        self.run = r;
        self.page = Page::Play;
        self.hidden = false;
        self.open = if self.run.unlocked || self.run.stage > Stage::First || self.run.zone() == 2 {
            1.
        } else {
            0.
        };
        self.door = self.open > 0.;
        self.height = 1.62;
        self.pinned = false;
        self.bag = 0.;
        self.just_opened = false;
        self.scare = 0.;
        self.time = 0.;
        self.step = 0.;
        self.hint = 7.;
        self.chase = false;
        self.alarm = 0.;
        self.pulse = 0.;
        self.target = None;
        self.resume = None;
        self.toast = ("", 0.);
        hunt::reset_at(&mut self.world, self.run.pos());
    }
    pub fn save(&mut self, slot: usize) {
        if write(FILES[slot], &self.run) {
            self.slots[slot] = Some(self.run.clone());
            if slot != 0 {
                self.toast = ("Игра сохранена", 2.)
            }
        } else {
            self.toast = ("Не удалось записать сохранение", 4.)
        }
    }
    pub fn enter(&mut self, p: Page) {
        self.just_opened = true;
        self.line = 0;
        self.typed = 0.;
        self.puzzle = Puzzle::default();
        match p {
            Page::Note(..) => self.audio.fx("paper"),
            Page::Photograph => self.audio.fx("photo"),
            Page::Puzzle(_) => self.audio.fx("click"),
            Page::End => self.audio.fx("door"),
            _ => {}
        }
        self.page = p;
    }
    pub fn follow(&mut self, prev: Stage, p: Page) {
        self.enter(p);
        if self.run.stage == prev {
            return;
        }
        self.hint = 6.;
        match self.run.stage {
            Stage::Phone => self.alarm = 0.,
            Stage::Seats | Stage::Case => {
                self.scare = 4.;
                self.audio.fx("knock")
            }
            Stage::Power => {
                self.audio.fx("metal");
                self.scare = 3.4
            }
            Stage::Mic => self.audio.fx("light"),
            Stage::Warn => {
                self.scare = 4.2;
                // Turn toward the screen for the projection. The player can look away immediately after the lines.
                self.run.yaw = (3.75 - self.run.x).atan2(self.run.z + 25.45);
                self.run.pitch = 0.066;
                self.audio.fx("projector")
            }
            Stage::Tape => {
                self.audio.fx("knock");
                hunt::reset_at(&mut self.world, self.run.pos())
            }
            Stage::FindNote => self.audio.fx("breath"),
            Stage::Alarm => {
                self.alarm = 0.;
                self.audio.fx("shock")
            }
            Stage::Escape => self.audio.fx("door"),
            _ => {}
        }
        self.save(0)
    }
    pub fn title(&self) -> bool {
        matches!(self.page, Page::Title | Page::Settings(true))
            || matches!(self.page, Page::Saves(_)) && self.from_menu
    }
    pub fn eye(&self) -> Vec3 {
        vec3(
            self.run.x,
            self.height
                + if self.prefs.reduced {
                    0.
                } else {
                    self.step.sin() * 0.014
                },
            self.run.z,
        )
    }
    pub fn frame(&self) -> Frame {
        let talking = matches!(&self.page,Page::Talk(lines,_) if lines.get(self.line).is_some_and(|(who,text)|*who=="Алиса"&&self.typed<(text.chars().count() as f32)));
        let mut eye = self.eye();
        let mut dir = view::direction(self.run.yaw, self.run.pitch);
        let at_booth =
            self.run.pos().distance(vec2(-1.6, -2.55)) < 2.3 && matches!(self.page, Page::Talk(..));
        if at_booth {
            eye = vec3(-1.45, 1.59, -2.03);
            dir = (vec3(-1.6, 1.46, -3.45) - eye).normalize()
        }
        Frame {
            eye,
            dir,
            time: self.time,
            title: self.title(),
            talking,
            zoom: at_booth,
            open: self.open,
            scare: self.scare,
            danger: *self.world.resource::<Threat>(),
            reduced: self.prefs.reduced,
        }
    }
    pub fn update(&mut self, dt: f32, blocks: &[Block]) {
        let paused = matches!(
            self.page,
            Page::Pause | Page::Saves(_) | Page::Settings(_) | Page::Journal
        );
        let play = matches!(self.page, Page::Play);
        self.just_opened = false;
        if !paused {
            self.time += dt
        }
        if matches!(
            self.page,
            Page::Play | Page::Talk(..) | Page::Note(..) | Page::Puzzle(_) | Page::Photograph
        ) {
            self.run.seconds += get_frame_time().clamp(0., 1.)
        }
        self.toast.1 -= dt;
        let danger = *self.world.resource::<Threat>();
        let dist = if self.run.haunt() {
            self.run.pos().distance(danger.pos)
        } else {
            999.
        };
        let zone = if self.title() {
            0
        } else if self.run.haunt() && danger.chase {
            4
        } else {
            self.run.zone()
        };
        let mut levels = self.prefs.volumes;
        if paused {
            levels[0] *= 0.28
        }
        self.audio.tick(zone, levels, dist, dt);
        let changed = play != self.grab;
        if changed {
            set_cursor_grab(play);
            show_mouse(!play);
            self.grab = play;
        }
        if is_key_pressed(KeyCode::Escape) {
            match self.page {
                Page::Title => {}
                Page::Pause => self.unpause(),
                Page::Settings(main) => self.close_settings(main),
                Page::Saves(_) => self.back(),
                Page::Dead | Page::End => self.page = Page::Title,
                Page::Play
                | Page::Talk(..)
                | Page::Puzzle(_)
                | Page::Photograph
                | Page::Note(..) => {
                    self.resume = Some(std::mem::replace(&mut self.page, Page::Pause));
                    self.from_menu = false;
                }
                Page::Journal => self.page = Page::Play,
            }
            return;
        }
        if !play {
            return;
        }
        if is_key_pressed(KeyCode::J) {
            self.just_opened = true;
            self.page = Page::Journal;
            return;
        }
        self.scare = (self.scare - dt).max(0.);
        self.hint -= dt;

        self.bag -= dt;
        self.pulse -= dt;
        self.alarm -= dt;
        if self.alarm <= 0. {
            if self.run.stage == Stage::Phone {
                self.audio.fx("phone");
                self.alarm = 5.2
            }
            if self.run.stage == Stage::Alarm && self.run.zone() == 3 {
                self.audio.fx("metal");
                self.alarm = 3.4
            }
        }
        {
            if is_key_pressed(KeyCode::Tab) {
                self.pinned = !self.pinned;
                self.bag = 0.
            }
            let wheel = mouse_wheel().1;
            if wheel != 0. {
                self.run.selected = (self.run.selected + if wheel > 0. { 3 } else { 1 }) % 4;
                self.bag = 2.8
            }
            if is_key_pressed(KeyCode::F) && !self.hidden {
                self.run.lamp = !self.run.lamp;
                self.audio.fx("light")
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                let (title, body) = self.run.inventory()[self.run.selected];
                if !title.is_empty() {
                    self.enter(if self.run.selected == 3 {
                        Page::Photograph
                    } else {
                        Page::Note(title, body)
                    });
                    return;
                } else {
                    self.toast = ("Слот пуст", 1.5)
                }
            }
        }
        if !changed {
            let m = mouse_delta_position()
                * vec2(screen_width(), screen_height())
                * (0.00027 + 0.002 * self.prefs.sensitivity);
            self.run.yaw -= m.x;
            self.run.pitch = (self.run.pitch + m.y).clamp(-1.43, 1.43)
        }
        let crouch = is_key_down(KeyCode::LeftControl) || self.hidden;
        let sprint = !crouch && is_key_down(KeyCode::LeftShift);
        let speed = if crouch {
            0.98
        } else if sprint {
            4.25
        } else {
            2.30
        };
        self.height += (if crouch { 1.04 } else { 1.62 } - self.height) * (dt * 10.).min(1.);
        let f = vec2(self.run.yaw.sin(), -self.run.yaw.cos());
        let held = |k| is_key_down(k) as u8 as f32;
        let dir = (f * (held(KeyCode::W) - held(KeyCode::S))
            + f.perp() * (held(KeyCode::D) - held(KeyCode::A)))
        .normalize_or_zero();
        let old = self.run.pos();
        if !self.hidden {
            let mut p = old;
            let n = (dt * speed / 0.07).ceil().max(1.) as i32;
            for _ in 0..n {
                for axis in [Vec2::X, Vec2::Y] {
                    let dst = p + axis * dir * dt * speed / n as f32;
                    if !view::on_door(dst, self.open) && !blocks.iter().any(|s| s.hit(dst, 0.235)) {
                        p = dst
                    }
                }
            }
            self.run.x = p.x;
            self.run.z = p.y;
        }
        let delta = old.distance(self.run.pos());
        let prev = self.step;
        self.step += delta * 4.2;
        if (self.step / std::f32::consts::PI).floor() > (prev / std::f32::consts::PI).floor()
            && !crouch
        {
            self.audio.fx("step")
        }
        if self.door {
            self.open = (self.open + dt * 1.20).min(1.)
        }
        let view = view::direction(self.run.yaw, self.run.pitch);
        let eye = self.eye();
        self.target = aim(eye, view, blocks, self.door);
        let mut lure = None;
        if is_key_pressed(KeyCode::E) {
            if self.hidden {
                self.hidden = false;
                self.audio.fx("door");
                self.hint = 3.
            } else if let Some(Point(id, pos, _)) = self.target {
                match id {
                    Spot::Door if self.run.stage >= Stage::First => {
                        self.door = true;
                        self.run.unlocked = true;
                        self.save(0);
                        self.audio.fx("door")
                    }
                    Spot::Hide => {
                        self.hidden = true;
                        self.run.lamp = false;
                        self.run.yaw = if self.run.z > pos.z {
                            0.
                        } else {
                            std::f32::consts::PI
                        };
                        self.run.pitch = 0.;
                        self.audio.fx("door")
                    }
                    Spot::Lure => {
                        lure = Some(pos.xz());
                        self.audio.fx("metal");
                        self.toast = ("Машина гремит. Иди в обход.", 3.)
                    }
                    _ => {
                        let stage = self.run.stage;
                        let area = self.run.zone();
                        let state = (self.run.seats, self.run.poster, self.run.tea, self.run.log);
                        let p = self.run.interact(id);
                        if state != (self.run.seats, self.run.poster, self.run.tea, self.run.log)
                            && stage == self.run.stage
                        {
                            self.save(0);
                        }
                        if area != self.run.zone() {
                            self.audio.fx("door");
                            hunt::reset_at(&mut self.world, self.run.pos());
                            self.hint = 6.;
                            self.target = None;
                            self.chase = false;
                            if self.run.zone() == 1 {
                                self.run.lamp = false
                            }
                            self.save(0)
                        }
                        if id == Spot::S7 || id == Spot::S14 {
                            self.scare = 3.2;
                            self.audio.fx("breath")
                        }
                        self.follow(stage, p);
                        if !matches!(self.page, Page::Play) {
                            return;
                        }
                    }
                }
            }
        }
        if self.run.haunt() {
            self.world.insert_resource(Sense {
                player: self.run.pos(),
                dt,
                active: true,
                noise: if delta == 0. {
                    0.
                } else if crouch {
                    0.30
                } else if sprint {
                    15.
                } else {
                    4.5
                },
                light: self.run.lamp,
                hidden: self.hidden,
                lure,
                frenzy: self.run.stage >= Stage::Alarm,
            });
            self.schedule.run(&mut self.world);
            let threat = self.world.resource::<Threat>();
            if threat.chase && !self.chase {
                self.audio.fx("shock");
                self.scare = 1.3
            }
            self.chase = threat.chase;
            if dist < 7. && self.pulse < 0. {
                self.audio.fx("heartbeat");
                self.pulse = 0.49 + dist * 0.07
            }
            if threat.caught {
                self.audio.fx("shock");
                self.page = Page::Dead
            }
        }
    }
    pub fn unpause(&mut self) {
        self.page = self.resume.take().unwrap_or(Page::Play)
    }
    pub fn back(&mut self) {
        if matches!(self.resume, Some(Page::Dead)) {
            self.resume = None;
            self.page = Page::Dead;
            return;
        }
        self.page = if self.from_menu {
            Page::Title
        } else {
            Page::Pause
        }
    }
    pub fn close_settings(&mut self, main: bool) {
        if !write("preferences.json", &self.prefs) {
            self.toast = ("Не удалось сохранить настройки", 3.)
        }
        self.page = if main { Page::Title } else { Page::Pause }
    }
}
pub fn aim(eye: Vec3, dir: Vec3, blocks: &[Block], door: bool) -> Option<Point> {
    POINTS
        .iter()
        .copied()
        .filter(|p| {
            if p.0 == Spot::Door && door {
                return false;
            }
            let ray = p.1 - eye;
            let dot = dir.dot(ray.normalize_or_zero());
            let cone = match p.0 {
                Spot::Tea | Spot::Desk | Spot::Radio => 0.968,
                Spot::Door | Spot::Booth | Spot::Return | Spot::Street => 0.68,
                _ => 0.894,
            };
            dot >= cone && scene::visible(blocks, eye, p.1)
        })
        .max_by(|a, b| {
            let score = |t: Vec3| dir.dot((t - eye).normalize_or_zero());
            score(a.1).total_cmp(&score(b.1))
        })
}
