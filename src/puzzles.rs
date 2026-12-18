//! The same input transitions drive the instrument faces and the walkthrough tests.
use crate::{
    story::{Device, Run},
    ui::Ui,
};
use Device::*;

const GOLD: u32 = 0xedb678;
const CREAM: u32 = 0xffeacb;
const HOT: u32 = 0xf27254;
const OK: u32 = 0xa1dac3;
const DARK: u32 = 0x3a2424;
const LOAD: [usize; 5] = [6, 3, 7, 8, 5];
const HEAD: [usize; 3] = [3, 7, 5];
const FLASH: [usize; 4] = [2, 0, 3, 1];
const CUTS: [(usize, usize); 5] = [(4, 1), (3, 6), (5, 4), (1, 3), (2, 5)];
const TIMING: [f32; 3] = [0.67, 0.28, 0.77];
const RESET: usize = 20;
const HINT: usize = 21;
const CHECK: usize = 22;

#[derive(Default)]
pub struct Puzzle {
    clock: f32,
    dials: [usize; 3],
    mask: usize,
    input: Vec<usize>,
    hint: bool,
    miss: bool,
    misses: usize,
}

impl Puzzle {
    fn load(&self) -> usize {
        LOAD.iter()
            .enumerate()
            .filter(|(i, _)| self.mask >> i & 1 == 1)
            .map(|(_, v)| v)
            .sum()
    }
    fn needle(&self) -> f32 {
        let speed = if self.hint || self.misses > 1 {
            0.45
        } else {
            0.78
        };
        1. - ((self.clock * speed) % 2. - 1.).abs()
    }
    fn pulse(&self) -> Option<usize> {
        let frame = self.clock % 5.;
        let i = frame as usize;
        if frame.fract() < 0.7 {
            FLASH.get(i).copied()
        } else {
            None
        }
    }
    fn pressure(&self) -> usize {
        12 - self.input.len() * 4
    }

    fn press(&mut self, d: Device, k: usize) -> (bool, &'static str) {
        self.miss = false;
        if k == RESET {
            *self = Self {
                hint: self.hint,
                misses: self.misses,
                ..Default::default()
            };
            return (false, "click");
        }
        if k == HINT {
            self.hint = !self.hint;
            return (false, "paper");
        }
        let solved = match d {
            Case | Tape => {
                if k != CHECK {
                    let v = &mut self.dials[k % 3];
                    *v = (*v + if k < 3 { 1 } else { 9 }) % 10;
                    return (false, if d == Case { "click" } else { "light" });
                }
                self.dials == if d == Case { [9, 6, 1] } else { HEAD }
            }
            Switch => {
                if k != CHECK {
                    self.mask ^= (7 << k >> 1) & 127;
                    return (false, "light");
                }
                self.mask ^ 0b10101 == 127
            }
            Mic => {
                if (self.needle() - TIMING[self.input.len()]).abs() <= 0.1 {
                    self.input.push(k);
                    if self.input.len() < 3 {
                        return (false, "heartbeat");
                    }
                    true
                } else {
                    false
                }
            }
            Projector | Pressure | Splice | Siren | Safe => {
                let target: &[usize] = match d {
                    Projector => &[4, 2, 0, 3, 1],
                    Pressure => &[2, 0, 1],
                    Splice => &[1, 4, 3, 0, 2],
                    Siren => &[1, 3, 0, 2],
                    _ => &[3, 2, 5],
                };
                if (d == Projector || d == Splice || d == Pressure) && self.input.contains(&k) {
                    return (false, "");
                }
                self.input.push(k);
                if self.input.len() < target.len() {
                    return (false, if d == Pressure { "rewire" } else { "click" });
                }
                if self.input == target {
                    true
                } else {
                    self.input.clear();
                    false
                }
            }
            Fuse => {
                if k != CHECK {
                    self.mask ^= 1 << k;
                    return (false, "light");
                }
                self.load() == 17 && self.mask & 1 != 0
            }
            Engine => {
                let [a, b, _] = self.dials;
                match k {
                    0 => self.dials[0] = 7,
                    1 => {
                        let moved = a.min(4 - b);
                        self.dials = [a - moved, b + moved, 0]
                    }
                    2 => self.dials[1] = 0,
                    _ => {}
                }
                if k != CHECK {
                    return (false, "click");
                }
                a == 2
            }
            Radio => {
                if k != CHECK {
                    self.mask = (self.mask + [190, 199, 1, 10][k]) % 200;
                    return (false, "click");
                }
                self.mask == 73
            }
        };
        if solved {
            (
                true,
                match d {
                    Radio => "radio",
                    Projector | Tape | Splice => "projector",
                    Switch | Fuse | Mic | Siren => "rewire",
                    _ => "metal",
                },
            )
        } else {
            self.miss = true;
            self.misses += 1;
            (false, "knock")
        }
    }

    pub fn show(&mut self, ui: &Ui, d: Device, run: &Run, dt: f32) -> (bool, &'static str) {
        let prev = self.pulse();
        self.clock += dt;
        let fx = if d == Siren && prev.is_none() && self.pulse().is_some() {
            "light"
        } else {
            ""
        };
        let (title, task, hint) = match d {
            Case => (
                "Кофр   /   Контрольные билеты",
                "Поверни три колеса. Порядок сеансов указан на афише.",
                if run.poster {
                    "Афиша сверху вниз — глаз, луна, ключ."
                } else {
                    "Оторванная афиша висит на правой стене кинозала."
                },
            ),
            Switch => (
                "Сцена   /   Реле",
                "Зажги все лампы. Тумблер меняет и обе соседние лампы.",
                "Сбрось схему. Переключи первые три тумблера и последний.",
            ),
            Mic => (
                "Проверка голоса",
                "Лови стрелку в светлом секторе. Нужны три чистых импульса.",
                "Стрелка замедлена. Промах не стирает чистые импульсы.",
            ),
            Projector => (
                "Протяжка плёнки",
                "Выбирай куски по порядку. Соседние метки должны совпадать.",
                "Начни с куска 2 — 5. За ним идёт 5 — 4, затем 4 — 1.",
            ),
            Fuse => (
                "Щитовая   /   380 В",
                "Подключи нужные линии. Проверь журнал смен в архиве.",
                "Архив обязателен. Найди ещё две линии на 11 ампер.",
            ),
            Engine => (
                "Стартер   /   Топливная смесь",
                "Оставь в большом баке ровно 2 л. Перелив идёт до упора.",
                "Перелей 3 л из остатка в пустой малый бак. Снова наполни большой.",
            ),
            Tape => (
                "Магнитофон   /   Дорожка Лёши",
                "Настрой три головки. На чистой записи все шкалы заполнены.",
                "Если полоска укорачивается, поверни регулятор в другую сторону.",
            ),
            Pressure => (
                "Сброс давления",
                "Открой три клапана в порядке из письма. Запомни цвета труб.",
                "Солнце жёлтое. Море синее. Кровь красная.",
            ),
            Safe => (
                "Хранилище   /   Нитратная плёнка",
                "Набери номера труб в том порядке, в котором открывал клапаны.",
                "Смотри таблички над трубами. Сначала жёлтая, затем синяя и красная.",
            ),
            Splice => (
                "Монтаж   /   Сентябрь",
                "Сначала сняли трубку. После стука сразу раздался шёпот.",
                "Лёша сначала снял трубку. Затем услышал звон, стук, шёпот и гудки.",
            ),
            Siren => (
                "Блокировка сирены",
                "Следи за огнями. Повтори четыре сигнала в обратном порядке.",
                "Журнал сигналов слева направо — 3, 1, 4, 2. Начни с последнего.",
            ),
            Radio => (
                "Вечерняя волна",
                "Найди станцию с наклейки на крышке. Лови самый сильный сигнал.",
                "Поверни на семь полных делений, затем на три малых.",
            ),
        };
        ui.center(640., 140., title, 32., CREAM);
        ui.center(640., 190., task, 21., GOLD);
        let mut key = None;
        let mut btn = |x, y, w, h, s: &str, k| {
            if ui.btn(x, y, w, h, s) {
                key = Some(k)
            }
        };
        let bar = |x, y, w, v: f32, c| {
            ui.rect(x, y, w, 8., DARK, 1.);
            ui.rect(x, y, w * v, 8., c, 1.)
        };
        match d {
            Case | Tape => {
                for (i, &target) in HEAD.iter().enumerate() {
                    let x = 434. + 206. * i as f32;
                    btn(x - 63., 238., 126., 41., "+", i);
                    ui.center(x, 282., &self.dials[i].to_string(), 42., CREAM);
                    btn(x - 63., 347., 126., 41., "−", 3 + i);
                    if d == Tape {
                        let err = target.abs_diff(self.dials[i]);
                        bar(
                            x - 63.,
                            406.,
                            126.,
                            1. - err as f32 * 0.12,
                            if err == 0 { OK } else { GOLD },
                        )
                    }
                }
                if d == Case {
                    ui.center(
                        640.,
                        399.,
                        "Луна   6          /          Ключ   1          /          Глаз   9",
                        21.,
                        GOLD,
                    )
                }
            }
            Switch | Fuse => {
                let is_switch = d == Switch;
                let n = if is_switch { 7 } else { 5 };
                let spacing = 644. / n as f32;
                let lit = if is_switch { self.mask ^ 21 } else { self.mask };
                for i in 0..n {
                    let x = 318. + (i as f32 + 0.5) * spacing;
                    let on = lit >> i & 1 != 0;
                    let label = if is_switch {
                        (i + 1).to_string()
                    } else {
                        format!("{} А", LOAD[i])
                    };
                    if !is_switch {
                        ui.center(
                            x,
                            244.,
                            ["Архив", "Фойе", "Зал", "Насос", "Связь"][i],
                            22.,
                            CREAM,
                        )
                    }
                    ui.rect(x - 23., 289., 46., 9., if on { OK } else { DARK }, 1.);
                    btn(x - spacing * 0.44, 315., spacing * 0.88, 55., &label, i);
                }
                let state = if is_switch {
                    format!("Свет   {} / 7", lit.count_ones())
                } else {
                    format!("Нагрузка   {} А    /    17 А", self.load())
                };
                ui.center(640., 389., &state, 22., GOLD)
            }
            Mic => {
                let target = TIMING[self.input.len()];
                ui.center(
                    640.,
                    246.,
                    &format!("Импульс   {} / 3", self.input.len() + 1),
                    25.,
                    CREAM,
                );
                for i in 0..51 {
                    ui.rect(
                        340. + i as f32 * 12.,
                        310.,
                        2.,
                        if i % 5 == 0 { 25. } else { 11. },
                        GOLD,
                        0.75,
                    )
                }
                ui.rect(340. + 600. * (target - 0.1), 296., 120., 55., OK, 0.5);
                ui.rect(337. + 600. * self.needle(), 282., 6., 82., CREAM, 1.);
                btn(512., 381., 256., 56., "Подать голос", 0);
            }
            Engine => {
                for (i, volume) in [7, 4].iter().enumerate() {
                    let x = 484. + 312. * i as f32;
                    ui.center(
                        x,
                        251.,
                        &format!("{} л   /   {} л", self.dials[i], volume),
                        27.,
                        CREAM,
                    );
                    for k in 0..*volume {
                        ui.rect(
                            x - 118. + 34. * k as f32,
                            306.,
                            30.,
                            28.,
                            if k < self.dials[i] { GOLD } else { DARK },
                            1.,
                        )
                    }
                }
                for (i, label) in ["Наполнить 7 л", "Из 7 л в 4 л", "Слить из 4 л"]
                    .iter()
                    .enumerate()
                {
                    btn(333. + 208. * i as f32, 364., 198., 53., label, i)
                }
            }
            Radio => {
                let dist = self.mask.abs_diff(73);
                ui.center(640., 231., "«Море»   /   95,3 МГц", 22., GOLD);
                ui.center(
                    640.,
                    265.,
                    &format!("{},{}  МГц", 88 + self.mask / 10, self.mask % 10),
                    35.,
                    CREAM,
                );
                bar(
                    386.,
                    329.,
                    508.,
                    1. - dist.min(80) as f32 / 80.,
                    if dist == 0 { OK } else { GOLD },
                );
                for (i, label) in ["− 1", "− 0,1", "+ 0,1", "+ 1"].iter().enumerate() {
                    btn(383. + 130. * i as f32, 358., 124., 59., label, i)
                }
            }
            Safe => {
                let mut code = String::new();
                for i in 0..3 {
                    code.push_str(
                        &self
                            .input
                            .get(i)
                            .map(|v| format!("  {}  ", v))
                            .unwrap_or("  —  ".into()),
                    )
                }
                ui.center(640., 238., &code, 32., CREAM);
                for i in 0..10 {
                    btn(
                        395. + 100. * (i % 5) as f32,
                        303. + 69. * (i / 5) as f32,
                        90.,
                        60.,
                        &i.to_string(),
                        i,
                    )
                }
            }
            Pressure | Siren | Splice | Projector => {
                let labels: &[&str] = match d {
                    Pressure => &["Синий", "Красный", "Жёлтый"],
                    Splice => &["Шёпот", "Трубка", "Гудки", "Стук", "Звон"],
                    Siren => &["1", "2", "3", "4"],
                    _ => &[""; 5],
                };
                let state = match d {
                    Splice => "Звон был до стука. Гудки прозвучали последними.".into(),
                    Projector => "Старт   2           /           Конец   6".into(),
                    Pressure => format!("{} атм      /      Солнце, море, кровь", self.pressure()),
                    _ => {
                        if self.clock % 5. >= 4. {
                            "Пауза".into()
                        } else {
                            "Передача сигнала".into()
                        }
                    }
                };
                ui.center(640., 243., &state, 22., GOLD);
                let spacing = 646. / labels.len() as f32;
                for (i, &label) in labels.iter().enumerate() {
                    let x = 317. + (i as f32 + 0.5) * spacing;
                    let c = match d {
                        Pressure => [0x729ac2, HOT, GOLD][i],
                        Siren if self.pulse() == Some(i) => CREAM,
                        Splice | Projector if self.input.contains(&i) => OK,
                        _ => DARK,
                    };
                    ui.rect(x - 32., 292., 64., 16., c, 1.);
                    let frame = format!("{} — {}", CUTS[i].0, CUTS[i].1);
                    btn(
                        x - spacing * 0.465,
                        326.,
                        spacing * 0.93,
                        58.,
                        if d == Projector { &frame } else { label },
                        i,
                    );
                    let item = self
                        .input
                        .get(i)
                        .map(|&k| {
                            if d == Projector {
                                format!("{} — {}", CUTS[k].0, CUTS[k].1)
                            } else {
                                labels[k].into()
                            }
                        })
                        .unwrap_or("…".into());
                    ui.center(x, 400., &item, 24., CREAM)
                }
            }
        }
        if self.hint {
            ui.center(640., 447., hint, 19., OK)
        } else if self.miss {
            ui.center(
                640.,
                447.,
                if d == Mic {
                    "Мимо сектора. Попробуй снова."
                } else {
                    "Не сработало. Можно открыть подсказку."
                },
                20.,
                HOT,
            )
        }
        btn(323., 495., 164., 49., "Сбросить", RESET);
        btn(
            793.,
            495.,
            164.,
            49.,
            if self.hint {
                "Скрыть"
            } else {
                "Подсказка"
            },
            HINT,
        );
        if matches!(d, Case | Fuse | Switch | Engine | Radio | Tape) {
            btn(
                509.,
                495.,
                262.,
                49.,
                match d {
                    Engine => "Пуск",
                    Case => "Открыть",
                    Radio | Tape => "Слушать",
                    _ => "Подать питание",
                },
                CHECK,
            )
        }
        if let Some(k) = key {
            return self.press(d, k);
        }
        (false, fx)
    }
}

#[cfg(test)]
pub fn enter_solution(d: Device) {
    let mut p = Puzzle::default();
    let seq: &[usize] = match d {
        Case => &[3, 4, 4, 4, 4, 2, CHECK][..],
        Switch => &[0, 1, 2, 6, CHECK],
        Projector => &[4, 2, 0, 3, 1],
        Fuse => &[0, 1, 3, CHECK],
        Engine => &[0, 1, 2, 1, 0, 1, 2, 1, CHECK],
        Tape => &[0, 0, 0, 4, 4, 4, 2, 2, 2, 2, 2, CHECK],
        Pressure => &[2, 0, 1],
        Safe => &[3, 2, 5],
        Splice => &[1, 4, 3, 0, 2],
        Siren => &[1, 3, 0, 2],
        Radio => &[3, 3, 3, 3, 3, 3, 3, 2, 2, 2, CHECK],
        Mic => {
            assert!(!p.press(Mic, 0).0);
            for (i, &center) in TIMING.iter().enumerate() {
                p.clock = center / 0.78;
                assert_eq!(p.press(Mic, 0).0, i == 2);
            }
            return;
        }
    };
    for (i, &k) in seq.iter().enumerate() {
        assert_eq!(p.press(d, k).0, i == seq.len() - 1, "{d:?} input {i}");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_devices_can_be_solved() {
        for d in [
            Case, Switch, Mic, Projector, Fuse, Engine, Tape, Pressure, Safe, Splice, Siren, Radio,
        ] {
            enter_solution(d)
        }
    }
    #[test]
    fn no_accidental_unlock_or_loss_of_retry() {
        let mut p = Puzzle::default();
        for d in [Case, Fuse, Switch, Engine, Tape, Radio] {
            assert!(!p.press(d, CHECK).0)
        }
        for k in [0, 2, 1] {
            assert!(!p.press(Pressure, k).0)
        }
        assert!(p.miss && p.input.is_empty());
        for k in [2, 0] {
            assert!(!p.press(Pressure, k).0)
        }
        assert!(p.press(Pressure, 1).0)
    }
}
