use crate::ui::GOLD;
use crate::{game::Game, story::*, ui::*, TITLE};
use macroquad::prelude::*;
fn clock(s: f32) -> String {
    let t = s as u32;
    format!("{:02} мин {:02} сек", t / 60, t % 60)
}
fn where_at(r: &Run) -> &'static str {
    match r.zone() {
        1 => "ФОЙЕ",
        2 => "ЗАЛ № 3",
        _ => "СЛУЖЕБНОЕ КРЫЛО",
    }
}
impl Game {
    pub fn overlay(&mut self, u: &Ui, dt: f32) {
        use Page::*;
        let click = is_mouse_button_pressed(MouseButton::Left);
        let next = !self.just_opened && (is_key_pressed(KeyCode::E) || click);
        match self.page.clone() {
            Title => {
                u.rect(90., 99., 41., 2., GOLD, 1.);
                u.txt(
                    144.,
                    87.,
                    "К И Н О Т Е А Т Р    « О К Т Я Б Р Ь »",
                    19.,
                    GOLD,
                );
                u.txt(86., 126., TITLE, 89., CREAM);
                u.txt(93., 241., "ГЛАВА  I     /     ЛИШНИЙ БИЛЕТ", 24., GOLD);
                let mut y = 326.;
                if let Some(saved) = self.slots[0].clone() {
                    if u.btn(92., y, 336., 53., "Продолжить") {
                        self.begin(saved)
                    }
                    y += 63.;
                }
                for (n, label) in ["Новая игра", "Загрузить", "Настройки", "Выход"]
                    .iter()
                    .enumerate()
                {
                    if u.btn(92., y, 336., 53., label) {
                        self.audio.fx("click");
                        self.from_menu = true;
                        match n {
                            0 => {
                                self.begin(Run::default());
                                self.save(0)
                            }
                            1 => self.page = Saves(false),
                            2 => self.page = Settings(true),
                            _ => self.exit = true,
                        }
                    }
                    y += 63.;
                }
                u.txt(
                    93.,
                    665.,
                    "С Е В Е Р И Н     /     1 6 . 1 0 . 1 9 9 8",
                    16.,
                    FADE,
                );
                u.txt(1118., 665., "ВЕРСИЯ   0.3", 16., FADE);
            }
            Play => self.hud(u),
            Pause => {
                u.shade(0.70);
                u.panel(382., 73., 516., 572.);
                u.center(640., 104., "Г Л А В А    I", 17., GOLD);
                u.center(640., 130., "Пауза", 48., CREAM);
                for (i, label) in [
                    "Продолжить",
                    "Сохранить",
                    "Загрузить",
                    "Настройки",
                    "Выход в главное меню",
                    "Выход на рабочий стол",
                ]
                .iter()
                .enumerate()
                {
                    if u.btn(426., 207. + i as f32 * 67., 428., 55., label) {
                        self.audio.fx("click");
                        self.from_menu = false;
                        match i {
                            0 => self.unpause(),
                            1 => self.page = Saves(true),
                            2 => self.page = Saves(false),
                            3 => self.page = Settings(false),
                            4 => {
                                self.page = Title;
                                self.resume = None
                            }
                            _ => self.exit = true,
                        }
                    }
                }
            }
            Saves(writing) => {
                u.shade(0.68);
                u.panel(260., 90., 760., 539.);
                u.center(
                    640.,
                    125.,
                    if writing {
                        "Сохранить"
                    } else {
                        "Загрузить"
                    },
                    42.,
                    CREAM,
                );
                for i in 0..4 {
                    let label = if i == 0 {
                        "Автосохранение".into()
                    } else {
                        format!("Слот {i}")
                    };
                    let y = 207. + i as f32 * 77.;
                    let info = match &self.slots[i] {
                        Some(r) => format!(
                            "{label}     /     {}     /     {}",
                            where_at(r),
                            clock(r.seconds)
                        ),
                        None => format!("{label}     /     Пусто"),
                    };
                    if (i == 0 && writing) || (!writing && self.slots[i].is_none()) {
                        u.center(640., y + 14., &info, 22., FADE);
                        continue;
                    }
                    if u.btn(315., y, 650., 62., &info) {
                        self.audio.fx("click");
                        if writing {
                            self.save(i);
                            self.back()
                        } else if let Some(r) = self.slots[i].clone() {
                            self.begin(r);
                            self.save(0);
                        }
                    }
                }
                if u.btn(485., 540., 310., 50., "Назад") {
                    self.back()
                }
            }
            Settings(main) => {
                u.shade(0.69);
                u.panel(341., 61., 598., 598.);
                u.center(640., 94., "Настройки", 44., CREAM);
                for (i, name) in ["Общая громкость", "Музыка", "Звуки", "Голоса"]
                    .iter()
                    .enumerate()
                {
                    u.slider(180. + i as f32 * 49., name, &mut self.prefs.volumes[i]);
                }
                u.slider(382., "Чувствительность", &mut self.prefs.sensitivity);
                if u.btn(
                    403.,
                    443.,
                    474.,
                    46.,
                    if self.prefs.fullscreen {
                        "Полный экран   /   Вкл"
                    } else {
                        "Полный экран   /   Выкл"
                    },
                ) {
                    self.prefs.fullscreen = !self.prefs.fullscreen;
                    set_fullscreen(self.prefs.fullscreen)
                }
                if u.btn(
                    403.,
                    500.,
                    474.,
                    46.,
                    if self.prefs.reduced {
                        "Меньше вспышек и качания   /   Вкл"
                    } else {
                        "Меньше вспышек и качания   /   Выкл"
                    },
                ) {
                    self.prefs.reduced = !self.prefs.reduced
                }
                if u.btn(403., 581., 474., 47., "Назад") {
                    self.close_settings(main)
                }
            }
            Journal => {
                u.shade(0.58);
                self.journal(u);
                if (!self.just_opened && is_key_pressed(KeyCode::J))
                    || u.btn(494., 592., 292., 47., "Закрыть")
                {
                    self.page = Play
                }
            }
            Note(title, text) => {
                u.shade(0.59);
                u.panel(272., 177., 736., 369.);
                u.center(640., 213., title, 34., GOLD);
                u.wrap(333., 292., 616., text, 20., CREAM);
                if u.btn(521., 459., 238., 48., "Убрать")
                    || (!self.just_opened
                        && (is_key_pressed(KeyCode::E)
                            || is_mouse_button_pressed(MouseButton::Right)))
                {
                    self.page = Play
                }
            }
            Photograph => {
                u.shade(0.78);
                u.image();
                if u.btn(480., 614., 320., 53., "Положить в карман")
                    || (!self.just_opened
                        && (is_key_pressed(KeyCode::E)
                            || is_mouse_button_pressed(MouseButton::Right)))
                {
                    self.page = Play
                }
            }
            Talk(lines, choice) => {
                let choices = self.line >= lines.len();
                let (who, text) = lines[self.line.min(lines.len() - 1)];
                let len = text.chars().count();
                let before = self.typed as usize;
                self.typed = (self.typed + dt * 34.).min(len as f32);
                if !choices && self.typed as usize > before {
                    if let Some(letter) = text.chars().skip(before).find(|c| c.is_alphabetic()) {
                        self.audio.blip(
                            who,
                            letter,
                            if who == "Нечто"
                                || (self.run.stage >= Stage::Warn && self.run.stage < Stage::Finish)
                            {
                                2
                            } else if self.run.close || self.run.tea {
                                1
                            } else {
                                0
                            },
                        );
                    }
                }
                u.rect(-640., 476., 2560., 700., 0x0e090b, 0.902);
                u.rect(-640., 476., 2560., 1., GOLD, 0.56);
                u.txt(
                    178.,
                    506.,
                    who,
                    31.,
                    if who == "Нечто" { 0xf06a55 } else { GOLD },
                );
                u.wrap(
                    178.,
                    562.,
                    934.,
                    &text.chars().take(self.typed as usize).collect::<String>(),
                    23.,
                    CREAM,
                );
                if choices {
                    let options = match choice {
                        1 => ["Я пришёл к тебе.", "Давай проверим зал."],
                        2 => [
                            "Сказать, что я чувствую.",
                            "Предложить помощь с поисками Лёши.",
                        ],
                        _ => ["Подвинуться ближе.", "Давай после смены."],
                    };
                    for (i, label) in options.iter().enumerate() {
                        if u.btn(312., 328. + 64. * i as f32, 656., 54., label) {
                            let prev = self.run.stage;
                            let p = self.run.choose(choice, i == 0);
                            self.follow(prev, p);
                            if self.run.stage == prev {
                                self.save(0)
                            }
                        }
                    }
                } else if next {
                    if self.typed < len as f32 {
                        self.typed = len as f32
                    } else if self.line + 1 < lines.len() {
                        self.line += 1;
                        self.typed = 0.
                    } else if choice != 0 {
                        self.line = lines.len()
                    } else {
                        self.page = Play
                    }
                }
            }
            Puzzle(d) => {
                u.shade(0.68);
                u.panel(238., 95., 804., 548.);
                let (done, fx) = self.puzzle.show(u, d, &self.run, dt);
                if !fx.is_empty() {
                    self.audio.fx(fx)
                }
                if done {
                    let stage = self.run.stage;
                    let p = self.run.solve(d);
                    self.follow(stage, p);
                    if stage == self.run.stage {
                        self.save(0)
                    }
                } else if u.btn(481., 576., 318., 43., "Отойти") {
                    self.page = Play
                }
            }
            Dead => {
                u.shade(0.95);
                u.center(640., 144., "Билет погашен", 62., 0xd87d65);
                u.center(
                    640.,
                    245.,
                    "Он слышит бег и замечает свет. За углом выключи фонарь и присядь.",
                    23.,
                    CREAM,
                );
                if u.btn(429., 353., 422., 58., "От последней отметки") {
                    let mut r = self.slots[0].clone().unwrap_or_else(|| self.run.clone());
                    r.deaths = self.run.deaths + 1;
                    r.seconds = self.run.seconds;
                    r.lamp = false;
                    self.begin(r);
                    self.save(0)
                }
                if u.btn(429., 426., 422., 58., "Загрузить") {
                    self.from_menu = false;
                    self.page = Saves(false);
                    self.resume = Some(Dead)
                }
                if u.btn(429., 499., 422., 58., "В главное меню") {
                    self.page = Title
                }
            }
            End => {
                u.shade(0.9);
                u.center(640., 94., "Г Л А В А    I     /     К О Н Е Ц", 21., GOLD);
                u.center(
                    640.,
                    143.,
                    if self.run.ending == 1 {
                        "Один зонт на двоих"
                    } else {
                        "До первого автобуса"
                    },
                    54.,
                    CREAM,
                );
                let end = if self.run.ending == 1 {
                    if self.run.close {
                        "Она переплела наши пальцы ещё на ступеньках. По дороге я узнал, что второй зонт всё это время лежал у неё в сумке."
                    } else {
                        "На переходе Алиса поцеловала меня в щёку. До её дома мы шли молча, под одним зонтом."
                    }
                } else {
                    "До рассвета мы просидели на остановке. Алиса уснула у меня на плече, так и не выпустив из рук кассету."
                };
                let y = u.wrap(298., 266., 684., end, 21., CREAM);
                u.wrap(298.,y+24.,684.,if self.run.photo{"Наутро в кармане я нашёл второй снимок. В кабине сидел Лёша. Он держал наш снимок."}else{"В семь утра позвонил Лёша. «Макс, в следующий раз не оставляй меня в зале одного»."},21.,GOLD);
                u.center(
                    640.,
                    497.,
                    &format!(
                        "В игре    {}        /        Поимок    {}",
                        clock(self.run.seconds),
                        self.run.deaths
                    ),
                    20.,
                    FADE,
                );
                if u.btn(459., 568., 362., 54., "В главное меню") {
                    self.page = Title
                }
            }
        }
        if self.toast.1 > 0. {
            let y = if matches!(self.page, Play) {
                128.
            } else {
                656.
            };
            u.rect(420., y, 440., 47., 0x09060a, 0.90);
            u.center(640., y + 9., self.toast.0, 22., CREAM)
        }
    }
    fn hud(&self, u: &Ui) {
        let r = &self.run;
        if self.hidden {
            for (top, h) in [(-500., 766.), (442., 820.)] {
                u.rect(-800., top, 3000., h, 0x040307, 0.97)
            }
            u.center(640., 515., "В шкафу     /     E    Выйти", 25., GOLD);
            if self.chase {
                u.center(640., 559., "Он ещё рядом", 20., CREAM)
            }
            return;
        }
        if self.chase && r.haunt() {
            u.rect(
                -1000.,
                -800.,
                3400.,
                2300.,
                0x630310,
                0.10 + 0.06 * (self.time * 6.).cos(),
            );
            u.center(640., 51., "НАЙДИ УКРЫТИЕ", 24., 0xff9370)
        }
        let w = u.width(r.job().0, 24.) + 54.;
        u.rect(36., 34., w, 79., 0x0c0609, 0.78);
        u.rect(36., 34., 2., 79., GOLD, 1.);
        u.txt(
            56.,
            43.,
            &format!("I    /    {}       ·       J   БЛОКНОТ", where_at(r)),
            15.,
            GOLD,
        );
        u.txt(56., 72., r.job().0, 24., CREAM);
        if self.hint > 0. {
            let s = if r.stage == Stage::Meet {
                "W A S D   Ходьба      Мышь   Обзор      E   Действие      Tab   Вещи"
            } else if r.zone() == 3 {
                "F   Фонарь      Ctrl   Красться      Shift   Бег      J   План"
            } else {
                "J   Подсказки и улики      F   Фонарь"
            };
            u.rect(324., 657., 632., 42., 0x0c0609, 0.72);
            u.center(640., 663., s, 20., CREAM)
        }
        if let Some(Point(_, _, name)) = self.target {
            let span = u.width(name, 23.) + 93.;
            u.rect(640. - span * 0.5, 405., span, 48., 0x120d0f, 0.9);
            u.rect(651. - span * 0.5, 413., 32., 32., GOLD, 1.);
            u.center(667. - span * 0.5, 417., "E", 21., 0x281415);
            u.txt(695. - span * 0.5, 416., name, 23., CREAM);
        }
        draw_circle(
            screen_width() * 0.5,
            screen_height() * 0.5,
            u.scale * if self.target.is_some() { 3.5 } else { 2. },
            tint(CREAM, 0.95),
        );
        if self.pinned || self.bag > 0. {
            for (i, (name, _)) in r.inventory().iter().enumerate() {
                let x = 350. + i as f32 * 147.;
                let sel = i == r.selected;
                u.rect(x, 545., 138., 68., if sel { GOLD } else { 0x886652 }, 0.92);
                u.rect(
                    x + 2.,
                    547.,
                    134.,
                    64.,
                    if sel { 0x57251e } else { 0x120d0d },
                    0.98,
                );
                u.txt(x + 10., 551., &(i + 1).to_string(), 15., GOLD);
                u.center(
                    x + 69.,
                    568.,
                    if name.is_empty() { "—" } else { name },
                    22.,
                    CREAM,
                )
            }
            u.center(640., 619., "ПКМ    Осмотреть", 19., CREAM)
        }
    }
    fn journal(&self, u: &Ui) {
        u.panel(91., 51., 1098., 620.);
        u.txt(143., 92., "Записи Максима", 40., GOLD);
        u.txt(145., 161., self.run.job().0, 24., CREAM);
        let y = u.wrap(145., 204., 497., self.run.job().1, 17., CREAM);
        for (i, text) in self.run.clues().iter().rev().take(6).enumerate() {
            u.txt(145., y + 25. + i as f32 * 32., text, 18., GOLD)
        }
        if self.run.stage >= Stage::Archive {
            u.center(912., 102., "СЛУЖЕБНОЕ КРЫЛО", 21., GOLD);
            let map = |p: Vec2| vec2(912. + (p.x - 40.) * 13.4, 520. + p.y * 11.6);
            u.rect(711., 149., 402., 394., 0x523436, 0.83);
            for (i, (z, h, names)) in [
                (-5., 7., ["Генераторная", "Архив"]),
                (-16., 7., ["Запись", "Монтажная"]),
                (-26., 6., ["Насосная", "Хранилище"]),
            ]
            .iter()
            .enumerate()
            {
                for (j, x) in [25., 42.].iter().enumerate() {
                    let p = map(vec2(*x, *z));
                    u.rect(p.x + 2., p.y, 170., h * 11.6, 0x26191a, 1.);
                    u.center(
                        p.x + 85.,
                        p.y + if i == 2 { 19. } else { 25. },
                        names[j],
                        18.,
                        CREAM,
                    );
                }
            }
            for Point(id, loc, _) in POINTS
                .iter()
                .filter(|p| matches!(p.0, Spot::Hide | Spot::Lure))
            {
                let p = map(loc.xz());
                u.rect(
                    p.x - 4.,
                    p.y - 4.,
                    8.,
                    8.,
                    if *id == Spot::Hide {
                        0x7ad9cd
                    } else {
                        0xec845a
                    },
                    1.,
                )
            }
            u.center(
                909.,
                155.,
                "Тоннель                         Сирена",
                18.,
                CREAM,
            );
            u.center(910., 550., "Вход из фойе", 19., GOLD);
            if self.run.zone() == 3 {
                let p = map(self.run.pos());
                let a = self.run.yaw;
                let d = vec2(a.sin(), -a.cos());
                let dot = |v| u.o + (p + v) * u.scale;
                draw_triangle(
                    dot(d * 12.),
                    dot(-d * 7. + d.perp() * 7.),
                    dot(-d * 7. - d.perp() * 7.),
                    YELLOW,
                );
            }
            u.txt(847., 599., "Шкаф", 18., 0x7ad9cd);
            u.txt(922., 599., "Шумовая машина", 18., 0xec845a)
        } else {
            for (i, (key, act)) in [
                ("W A S D", "Ходьба"),
                ("Мышь", "Обзор"),
                ("E", "Действие"),
                ("ЛКМ", "Выбор реплики"),
                ("F", "Фонарь"),
                ("Tab", "Инвентарь"),
                ("Колесо", "Сменить предмет"),
                ("ПКМ", "Осмотреть предмет"),
                ("Esc", "Пауза"),
            ]
            .iter()
            .enumerate()
            {
                let y = 138. + i as f32 * 45.;
                u.txt(750., y, key, 21., GOLD);
                u.txt(884., y, act, 21., CREAM)
            }
        }
    }
}
