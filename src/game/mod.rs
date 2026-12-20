//! First person navigation, scheduling, input and checkpoints.
use crate::bridge::*;
use crate::{
    audio::Audio,
    hunt::{self, Sense, Threat},
    negative::Exposure,
    puzzles::Puzzle,
    scene::{self, Block},
    story::*,
    view::{self, Frame},
};
use bevy_ecs::prelude::{Schedule, World};
mod encounters;
mod flight;
pub use flight::Shot;
mod tools;
pub use encounters::RELOAD;
pub struct Game {
    pub events: encounters::Encounters,
    pub run: Run,
    pub page: Page,
    pub prefs: Settings,
    pub slots: [Option<Run>; 4],
    pub puzzle: Puzzle,
    pub world: World,
    pub schedule: Schedule,
    pub audio: Audio,
    /// Camera placement (eye, outward yaw) inside the locker while hiding.
    pub nook: Option<(Vec3, f32)>,
    /// Ambient light preset, toggled with F4.
    pub look: u8,
    /// The usher's grab, played out before the death screen.
    pub catch: Option<Grab>,
    pub tools: tools::Tools,
    before_test: Option<Run>,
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
    pub blackout: f32,
    pub toast: (&'static str, f32),
    pub exit: bool,
    pub grab: bool,
    pub from_menu: bool,
    pub target: Option<Point>,
    pub time: f32,
    pub resume: Option<Page>,
    pub show_hint: bool,
    exposure: Exposure,
    // Delayed room sounds use play time, so a note cannot mask their onset.
    cue: Option<(f32, &'static str)>,
    quiet: f32,
    footfall: f32,
    pub chase: bool,
    pub hint: f32,
}
impl Game {
    pub fn new(blocks: &[Block]) -> Self {
        let mut world = World::new();
        hunt::install(&mut world, blocks);
        let mut schedule = Schedule::default();
        schedule.add_systems(hunt::update);
        let prefs = Self::load_settings();
        let film = prefs.film as u8;
        Self {
            run: Run::default(),
            page: Page::Title,
            prefs,
            slots: FILES.map(|f| {
                read::<Run>(f).filter(|r| r.valid_bag()).map(|mut r| {
                    // Old saves may be inside a moved fixture. Only change the loaded pose.
                    if r.x.abs() < 7.
                        && (-5.0..6.).contains(&r.z)
                        && blocks.iter().any(|b| b.hit(r.pos(), 0.235))
                    {
                        let start = Run::default();
                        r.move_to(start.x, start.z, start.yaw);
                    }
                    r
                })
            }),
            world,
            schedule,
            puzzle: Puzzle::default(),
            audio: Audio::new(),
            nook: None,
            look: film,
            events: Default::default(),
            catch: None,
            tools: Default::default(),
            before_test: None,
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
            blackout: 0.,
            toast: ("", 0.),
            exit: false,
            grab: false,
            from_menu: false,
            target: None,
            time: 0.,
            resume: None,
            show_hint: false,
            exposure: Exposure::default(),
            cue: None,
            quiet: 0.,
            footfall: 0.,
            chase: false,
            hint: 0.,
        }
    }
    pub fn begin(&mut self, r: Run) {
        self.run = r;
        self.events = Default::default();
        self.events.grace = 2.;
        self.page = Page::Play;
        self.nook = None;
        self.catch = None;
        self.open = if self.run.unlocked || self.run.stage > Stage::First || self.run.zone() == 2 {
            1.
        } else {
            0.
        };
        if self.run.stage >= Stage::Stub && !self.run.unlocked && self.run.z < -7. {
            self.open = 0.;
        }
        self.door = self.open > 0.;
        self.height = 1.62;
        self.tools = Default::default();
        self.before_test = None;
        self.bag = 0.;
        self.just_opened = false;
        self.scare = 0.;
        self.blackout = 0.;
        self.time = 0.;
        self.step = 0.;
        self.hint = if self.run.stage == Stage::Meet {
            7.
        } else {
            0.
        };
        self.chase = false;
        self.alarm = 0.;
        self.show_hint = false;
        self.exposure = Exposure::default();
        self.exposure.folds = [
            (self.run.stage >= Stage::Seats) as u8 as f32,
            (self.run.seats & 1) as f32,
            (self.run.seats >> 1 & 1) as f32,
        ];
        self.quiet = 0.;
        self.footfall = 0.;
        self.cue = None;
        self.target = None;
        self.resume = None;
        self.toast = ("", 0.);
        hunt::reset_at(&mut self.world, self.run.pos());
    }
    pub fn save(&mut self, slot: usize) {
        if self.tools.sandbox {
            self.toast = ("Тестовый режим · запись отключена", 2.);
            return;
        }
        if write(FILES[slot], &self.run) {
            self.slots[slot] = Some(self.run.clone());
            if slot != 0 {
                self.toast = ("Игра сохранена", 2.)
            }
        } else {
            self.toast = ("Не удалось записать сохранение", 4.)
        }
    }
    /// Short description of what is on screen, for the frame-time log.
    pub fn label(&self) -> String {
        if self.catch.is_some() {
            return "захват".into();
        }
        match &self.page {
            Page::Title => "титульный экран".into(),
            Page::Play => format!("игра, зона {}", self.run.zone()),
            Page::Pause => "пауза".into(),
            Page::Saves(_) => "сохранения".into(),
            Page::Settings(_) => "настройки".into(),
            Page::Journal => "блокнот".into(),
            Page::Dead => "конец (смерть)".into(),
            Page::End => "финал".into(),
            Page::Note(t, _) => format!("записка «{t}»"),
            Page::Photograph => "фотография".into(),
            Page::Talk(..) => "диалог".into(),
            Page::Puzzle(d) => format!("мини-игра {d:?}"),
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
        match self.run.stage {
            Stage::Phone => self.alarm = 0.,
            Stage::First => self.hint = 4.,
            Stage::Seats => self.cue = Some((0.92, "fold_right")),
            Stage::Power if self.run.lab_copy => self.cue = Some((0.5, "breath")),
            Stage::Power => self.cue = Some((1.85, "drag_left")),
            Stage::Mic => {
                self.audio.fx("light");
                self.cue = Some((1.4, "knock"));
            }
            Stage::Show => self.cue = Some((0.89, "answer")),
            Stage::Screen => {
                self.exposure.age = 0.;
                self.exposure.watched = 0.;
                self.exposure.cut = false;
                self.target = None;
            }
            Stage::Stub => {
                if self.run.z < -7. && self.open > 0. {
                    self.door = false;
                    self.run.unlocked = false;
                }
                self.audio.fx("cut");
                self.scare = 2.7;
                self.cue = Some((1.58, "punch"));
                self.target = None;
            }
            Stage::Warn => self.cue = Some((0.54, "fold_right")),
            Stage::Tape => {
                self.scare = 2.8;
                self.cue = None;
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
        if let Some((cam, _)) = self.nook {
            // Breathing: a very small sway so the cabinet feels occupied.
            let sway = if self.prefs.reduced {
                0.
            } else {
                (self.time * 1.7).sin() * 0.004
            };
            return cam + Vec3::Y * sway;
        }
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
            self.run.pos().distance(vec2(-4.7, -0.25)) < 2.3 && matches!(self.page, Page::Talk(..));
        if at_booth {
            eye = vec3(-4.55, 1.59, 0.47);
            dir = (vec3(-4.7, 1.46, -0.84) - eye).normalize()
        }
        let mut danger = *self.world.resource::<Threat>();
        let mut zoom = at_booth;
        if let Some(g) = self.catch {
            let (e, d, pos, yaw) = g.view(self.prefs.reduced);
            eye = e;
            dir = d;
            danger.pos = pos;
            danger.yaw = yaw;
            danger.chase = true;
            zoom = g.t > 0.28;
        }
        if self.run.usher_gone && self.catch.is_none() {
            danger = Threat::default();
        }
        Frame {
            pull: self.events.trigger.pull,
            cans: self.events.cans.map(|items| items.map(|c| (c.pos, c.roll))),
            shot: self.events.shot,
            double: self.events.double,
            visitors: self.events.visitors,
            flash: if self.prefs.reduced {
                0.
            } else {
                self.events.flash / 0.16
            },
            eye,
            dir,
            time: self.time,
            title: self.title(),
            talking,
            zoom,
            peek: self.nook.is_some(),
            film: self.look,
            quality: self.prefs.quality.min(2),
            grip: self.catch.map(|g| g.hands()),
            puzzle: matches!(self.page, Page::Puzzle(_)),
            open: self.open,
            scare: self.scare,
            exposure: self.exposure,
            danger,
            reduced: self.prefs.reduced,
            brightness: self.prefs.brightness.clamp(0., 1.),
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
        if self.catch.is_some() {
            self.grab_tick(dt);
            return;
        }
        let danger = *self.world.resource::<Threat>();
        let dist = if self.run.haunt() && !self.run.usher_gone {
            self.run.pos().distance(danger.pos)
        } else {
            999.
        };
        let zone = if self.title() {
            0
        } else if self.run.haunt() && !self.run.usher_gone && danger.chase {
            4
        } else {
            self.run.zone()
        };
        let mut levels = self.prefs.volumes;
        if paused {
            levels[0] *= 0.28
        }
        let tension = if self.run.stage == Stage::Screen && zone == 2 {
            0.28 + 0.70 * (self.exposure.watched / 4.).min(1.)
        } else if self.cue.is_some() {
            0.87
        } else {
            self.quiet.min(1.)
        };
        self.audio.tension(tension);
        self.audio.tick(zone, levels, dist, dt);
        let changed = play != self.grab;
        if changed {
            self.events.trigger = Default::default();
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
        if is_key_pressed(KeyCode::KeyJ) {
            self.just_opened = true;
            self.show_hint = false;
            self.page = Page::Journal;
            return;
        }
        self.scare = (self.scare - dt).max(0.);
        self.blackout = (self.blackout - dt).max(0.);
        self.hint -= dt;

        self.bag -= dt;
        self.quiet = (self.quiet - dt).max(0.);
        if let Some((wait, sound)) = self.cue {
            if self.run.zone() == 1 {
                self.cue = None
            } else if wait > dt {
                self.cue = Some((wait - dt, sound))
            } else {
                self.cue = None;
                self.audio.fx(sound);
                self.quiet = 1.8;
            }
        }
        for (i, fold) in self.exposure.folds.iter_mut().enumerate() {
            let found = [
                self.run.stage >= Stage::Seats,
                self.run.seats & 1 != 0,
                self.run.seats & 2 != 0,
            ][i];
            if found && self.cue.is_none() {
                *fold = (*fold + dt * 1.55).min(1.);
            }
        }
        self.alarm -= dt;
        if self.alarm <= 0. {
            if self.run.stage == Stage::Phone {
                self.audio.local(
                    "phone",
                    (1. - self.run.pos().distance(vec2(5.9, 0.8)) / 16.).max(0.18),
                );
                self.alarm = 5.2
            }
            if self.run.stage == Stage::Alarm && self.run.zone() == 3 {
                let source = vec2(54.6, -30.);
                let gain = (1. - self.run.pos().distance(source) / 23.).max(0.);
                let blocked = blocks.iter().any(|b| b.cuts(self.run.pos(), source));
                self.audio
                    .local("metal", gain * if blocked { 0.22 } else { 0.72 });
                self.alarm = 3.4
            }
        }
        {
            let wheel = mouse_wheel().1;
            if wheel != 0. {
                self.run.selected = (self.run.selected + if wheel > 0. { 7 } else { 1 }) % 8;
                self.bag = 2.8
            }
            if is_key_pressed(KeyCode::KeyF) && self.nook.is_none() {
                self.run.lamp = !self.run.lamp;
                self.audio.fx("light")
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                self.inspect();
                return;
            }
        }
        if !changed {
            let m = mouse_delta_position()
                * vec2(screen_width(), screen_height())
                * (0.00027 + 0.002 * self.prefs.sensitivity);
            self.run.yaw -= m.x;
            self.run.pitch = (self.run.pitch + m.y).clamp(-1.43, 1.43);
            self.limit_head();
        }
        let crouch = is_key_down(KeyCode::ControlLeft) || self.nook.is_some();
        let sprint = !crouch && is_key_down(KeyCode::ShiftLeft);
        let speed = if crouch {
            0.98
        } else if sprint {
            4.25
        } else {
            2.30
        };
        if self.tools.fly {
            self.height = (self.height
                + dt * 3.
                    * (is_key_down(KeyCode::Space) as u8 as f32
                        - is_key_down(KeyCode::ControlLeft) as u8 as f32))
                .clamp(0.2, 8.);
        } else {
            self.height += (if crouch { 1.04 } else { 1.62 } - self.height) * (dt * 10.).min(1.);
        }
        let f = vec2(self.run.yaw.sin(), -self.run.yaw.cos());
        let held = |k| is_key_down(k) as u8 as f32;
        let dir = (f * (held(KeyCode::KeyW) - held(KeyCode::KeyS))
            + f.perp() * (held(KeyCode::KeyD) - held(KeyCode::KeyA)))
        .normalize_or_zero();
        let old = self.run.pos();
        if self.nook.is_none() {
            let mut p = old;
            let n = (dt * speed / 0.07).ceil().max(1.) as i32;
            for _ in 0..n {
                for axis in [Vec2::X, Vec2::Y] {
                    let dst = p + axis * dir * dt * speed / n as f32;
                    if self.tools.fly
                        || !view::on_door(dst, self.open)
                            && !blocks.iter().any(|s| s.hit(dst, 0.235))
                    {
                        p = dst
                    }
                }
            }
            self.run.x = p.x;
            self.run.z = p.y;
        }
        let delta = old.distance(self.run.pos());
        self.exposure.stride += delta * 4.4;
        let prev = self.step;
        self.step += delta * if sprint { 2.85 } else { 3.55 };
        if (self.step / std::f32::consts::PI).floor() > (prev / std::f32::consts::PI).floor()
            && !crouch
        {
            self.audio.fx(if self.run.zone() == 2 && self.run.x >= -5. {
                "carpet_step"
            } else {
                "step"
            })
        }
        if self.door {
            self.open = (self.open + dt * 1.20).min(1.)
        } else if self.open > 0. {
            let next = (self.open - dt * 1.8).max(0.);
            if view::on_door(self.run.pos(), next) {
                self.door = true;
                self.run.unlocked = true;
            } else {
                self.open = next;
                if next == 0. {
                    self.audio.fx("door");
                }
            }
        }
        let view = view::direction(self.run.yaw, self.run.pitch);
        if let Some(sound) = self.run.lab_tick(dt, view) {
            self.audio.fx(sound);
            if self.run.lab_free {
                if sound == "shock" {
                    self.scare = 1.9;
                    self.blackout = 0.85;
                    self.toast = ("На миг всё погасло. Я у выхода.", 3.);
                }
                self.save(0);
            }
        }
        let eye = self.eye();
        if self.run.stage == Stage::Screen && self.run.zone() == 2 {
            if let Some(sound) = self.exposure.tick(eye, view, dt) {
                if sound == "cut" {
                    self.run.stage = Stage::Stub;
                    self.follow(Stage::Screen, Page::Play);
                    return;
                } else {
                    self.audio.fx(sound)
                }
            }
        }
        self.target = if self.nook.is_some() {
            None
        } else {
            aim(eye, view, blocks, self.door)
        };
        let mut lure = None;
        if is_key_pressed(KeyCode::KeyE) {
            if self.nook.is_some() {
                self.leave_hide();
            } else if let Some(Point(id, pos, _)) = self.target {
                match id {
                    Spot::Door if self.run.stage >= Stage::First => {
                        self.door = true;
                        self.run.unlocked = true;
                        self.save(0);
                        self.audio.fx("door")
                    }
                    Spot::Hide => {
                        self.enter_hide(pos);
                    }
                    Spot::Lure => {
                        lure = Some(pos.xz());
                        self.audio.fx("metal");
                        self.toast = ("Машина гремит", 1.4)
                    }
                    _ if self.run.haunt()
                        && !self.run.usher_gone
                        && danger.chase
                        && dist < 5.3
                        && !blocks.iter().any(|b| b.cuts(self.run.pos(), danger.pos))
                        && !matches!(id, Spot::Return) =>
                    {
                        self.toast = ("Слишком близко", 0.9);
                    }
                    _ => {
                        let stage = self.run.stage;
                        let area = self.run.zone();
                        let state = (
                            self.run.seats,
                            self.run.poster,
                            self.run.tea,
                            self.run.log,
                            self.run.kit,
                        );
                        let fresh = id == Spot::Bath && !self.run.lab_photo;
                        let p = self.run.interact(id);
                        if fresh {
                            self.audio.fx("photo");
                            self.save(0);
                        }
                        if id == Spot::Duplicate && stage != self.run.stage {
                            self.audio.fx("metal");
                        }
                        if state
                            != (
                                self.run.seats,
                                self.run.poster,
                                self.run.tea,
                                self.run.log,
                                self.run.kit,
                            )
                            && stage == self.run.stage
                        {
                            self.save(0);
                        }
                        if area != self.run.zone() {
                            self.audio.fx("door");
                            hunt::reset_at(&mut self.world, self.run.pos());
                            self.hint = if self.run.stage == Stage::Archive {
                                4.
                            } else {
                                0.
                            };
                            self.quiet = 0.;
                            self.events.visitors = [None; 2];
                            self.events.grace = 2.;
                            self.cue = None;
                            self.footfall = 0.;
                            self.target = None;
                            self.chase = false;
                            if self.run.zone() == 1 {
                                self.run.lamp = false
                            }
                            self.save(0)
                        }
                        if self.run.seats != state.0 {
                            self.cue = Some((
                                0.63,
                                if id == Spot::S7 {
                                    "fold_left"
                                } else {
                                    "fold_right"
                                },
                            ));
                            self.scare = 2.2;
                        }
                        self.follow(stage, p);
                        if !matches!(self.page, Page::Play) {
                            return;
                        }
                    }
                }
            }
        }
        if self.tools.rapid {
            self.run.charge = 0.;
        }
        self.encounter_tick(
            dt,
            blocks,
            !changed && is_mouse_button_pressed(MouseButton::Left),
        );
        lure = lure.or(self.events.lure.take());
        if self.run.kit.hp == 0 {
            return;
        }
        if self.run.haunt() && !self.run.usher_gone && self.events.stun <= 0. && !self.tools.freeze
        {
            self.world.insert_resource(Sense {
                player: self.run.pos(),
                look: view.xz(),
                dt,
                active: true,
                noise: if self.events.jolt > 0. || self.events.flash > 0. {
                    15.
                } else if delta == 0. {
                    0.
                } else if crouch {
                    0.30
                } else if sprint {
                    15.
                } else {
                    4.5
                },
                light: self.run.lamp,
                hidden: self.nook.is_some(),
                lure,
                frenzy: self.run.stage >= Stage::Alarm,
            });
            let before = self.world.resource::<Threat>().pos;
            self.schedule.run(&mut self.world);
            let threat = self.world.resource::<Threat>();
            if threat.chase && !self.chase {
                self.audio.fx("hush");
                self.scare = 1.3
            }
            self.chase = threat.chase;
            self.footfall += threat.pos.distance(before);
            if self.footfall > 1.21 {
                self.footfall %= 1.21;
                let offset = threat.pos - self.run.pos();
                let through_wall = blocks.iter().any(|b| b.cuts(self.run.pos(), threat.pos));
                let gain = (1. - dist / 14.).clamp(0., 1.) * if through_wall { 0.47 } else { 1. };
                self.audio.footfall(offset.dot(f.perp()) > 0., gain);
            }
            if threat.caught && !self.tools.god {
                self.run.kit.hp = self.run.kit.hp.saturating_sub(65);
                if self.run.kit.hp > 0 {
                    self.audio.fx("crack");
                    self.events.jolt = 0.48;
                    self.events.stun = 3.;
                    self.events.grace = 3.;
                    hunt::reset_at(&mut self.world, self.run.pos());
                    self.chase = false;
                    return;
                }
                let face = threat.pos;
                self.catch = Some(Grab::new(self.eye(), view, face));
                self.audio.hush_all();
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
}
mod grab;
mod hide;
mod settings;
pub use grab::Grab;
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
            let reach = match p.0 {
                Spot::Door | Spot::Booth | Spot::Street | Spot::Return | Spot::Alice => 2.24,
                Spot::S7 | Spot::S8 | Spot::S14 | Spot::Wall => 1.48,
                _ => 1.68,
            };
            let cone = match p.0 {
                Spot::Tea | Spot::Desk | Spot::Radio => 0.968,
                Spot::Door | Spot::Booth | Spot::Return | Spot::Street => 0.68,
                Spot::S7 | Spot::S8 | Spot::S14 | Spot::Wall => 0.963,
                _ => 0.925,
            };
            ray.length_squared() <= reach * reach && dot >= cone && scene::visible(blocks, eye, p.1)
        })
        .max_by(|a, b| {
            let score = |t: Vec3| dir.dot((t - eye).normalize_or_zero());
            score(a.1).total_cmp(&score(b.1))
        })
}
