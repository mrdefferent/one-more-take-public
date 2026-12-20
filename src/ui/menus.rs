use super::*;
fn clock(s: f32) -> String {
    let t = s as u32;
    format!("{:02} мин {:02} сек", t / 60, t % 60)
}
fn where_at(r: &Run) -> &'static str {
    match r.zone() {
        1 => "ФОЙЕ",
        2 if r.x < -5. => "ПРОЯВОЧНАЯ",
        2 => "ЗАЛ № 3",
        _ => "СЛУЖЕБНОЕ КРЫЛО",
    }
}
impl Game {
    pub fn overlay(&mut self, u: &Ui, dt: f32) {
        use Page::*;
        if let Some(g) = self.catch {
            Self::draw_grab(g);
            return;
        }
        let click = is_mouse_button_pressed(MouseButton::Left);
        let next = !self.just_opened && (is_key_pressed(KeyCode::KeyE) || click);
        match self.page.clone() {
            Title => self.title_page(u),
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
                    let row = self.slots[i].as_ref();
                    let enabled = if writing { i != 0 } else { row.is_some() };
                    let clicked = enabled && u.btn(315., y, 650., 62., " ");
                    let color = if enabled { CREAM } else { FADE };
                    u.txt(334., y + 20., &label, 20., color);
                    u.txt(548., y + 20., row.map_or("Пусто", where_at), 20., color);
                    if let Some(run) = row {
                        let time = clock(run.seconds);
                        u.txt(945. - u.width(&time, 20.), y + 20., &time, 20., color);
                    }
                    if clicked {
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
            Settings(main) => self.settings_page(u, main),
            Journal => {
                u.shade(0.58);
                self.journal(u);
                if (!self.just_opened && is_key_pressed(KeyCode::KeyJ))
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
                        && (is_key_pressed(KeyCode::KeyE)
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
                        && (is_key_pressed(KeyCode::KeyE)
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
                            if who == UNKNOWN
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
                u.txt(178., 506., who, 31., GOLD);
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
            Puzzle(d) => self.puzzle_page(u, d, dt),
            Dead => self.dead_page(u),
            End => {
                u.shade(0.9);
                u.center(640., 94., "Г Л А В А    I     /     К О Н Е Ц", 21., GOLD);
                u.center(
                    640.,
                    143.,
                    if self.run.kit.trail == 6 {
                        "Третий в кадре"
                    } else if self.run.ending == 1 {
                        "Один зонт на двоих"
                    } else {
                        "До первого автобуса"
                    },
                    54.,
                    CREAM,
                );
                let end = if self.run.kit.trail == 6 {
                    if self.run.ending == 1 {
                        "Под зонтом Алиса протянула мне снимок. Лёша исчез. На обороте проступил адрес, а ниже — два отпечатка мокрых пальцев."
                    } else {
                        "Утром к остановке подошёл автобус. Из запотевшего окна нам махнул парень с часами Алисы. На фото снова осталось двое."
                    }
                } else if self.run.ending == 1 {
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
}
