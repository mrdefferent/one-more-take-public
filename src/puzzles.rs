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
const SIGNAL_START: f32 = 0.5;
const SIGNAL_END: f32 = SIGNAL_START + FLASH.len() as f32;
const CUTS: [(usize, usize); 5] = [(4, 1), (3, 6), (4, 5), (3, 1), (2, 5)];
const FLIP: usize = CUTS.len();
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
    fn assisted(&self) -> bool {
        self.hint || self.misses >= 2
    }
    fn needle(&self) -> f32 {
        1. - ((self.clock * 0.78) % 2. - 1.).abs()
    }
    fn tolerance(&self) -> f32 {
        if self.assisted() {
            0.1
        } else {
            [0.085, 0.073, 0.061][self.input.len()]
        }
    }
    fn signal(&self, i: usize) -> usize {
        // The line changes after a bad reply. Playback always matches the expected input.
        (FLASH[i] + self.misses) % FLASH.len()
    }
    fn pulse(&self) -> Option<usize> {
        let frame = self.clock - SIGNAL_START;
        let i = frame as usize;
        if self.input.is_empty() && frame >= 0. && i < FLASH.len() && frame.fract() < 0.62 {
            Some(self.signal(i))
        } else {
            None
        }
    }
    fn ends(&self, i: usize) -> (usize, usize) {
        let (a, b) = CUTS[i];
        if self.mask & (1 << i) == 0 {
            (a, b)
        } else {
            (b, a)
        }
    }
    fn film_ready(&self) -> bool {
        let mut edge = 2;
        for &piece in &self.input {
            let (a, b) = self.ends(piece);
            if a != edge {
                return false;
            }
            edge = b;
        }
        self.input.len() == CUTS.len() && edge == 6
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
                    let index = k % 3;
                    let delta = if k < 3 { 1 } else { 9 };
                    self.dials[index] = (self.dials[index] + delta) % 10;
                    if d == Tape && index + 1 < self.dials.len() {
                        self.dials[index + 1] = (self.dials[index + 1] + delta) % 10;
                    }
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
                if (self.needle() - TIMING[self.input.len()]).abs() <= self.tolerance() {
                    self.input.push(k);
                    if self.input.len() < 3 {
                        return (false, "click");
                    }
                    true
                } else {
                    if !self.assisted() {
                        self.input.clear()
                    }
                    false
                }
            }
            Projector => {
                if k >= FLIP {
                    self.mask ^= 1 << (k - FLIP);
                } else if let Some(slot) = self.input.iter().position(|&piece| piece == k) {
                    self.input.remove(slot);
                } else {
                    self.input.push(k);
                }
                if self.input.len() < CUTS.len() {
                    return (false, "click");
                }
                // Leave a failed splice in the gate so the player can inspect and repair it.
                self.film_ready()
            }
            Siren => {
                if self.clock < SIGNAL_END {
                    return (false, "");
                }
                self.input.push(k);
                if self.input.len() < FLASH.len() {
                    return (false, "click");
                }
                let ok =
                    (0..FLASH.len()).all(|i| self.input[FLASH.len() - 1 - i] == self.signal(i));
                if !ok {
                    self.clock = 0.;
                    self.input.clear()
                }
                ok
            }
            Pressure | Splice | Safe => {
                let target: &[usize] = match d {
                    Pressure => &[2, 0, 1],
                    Splice => &[1, 4, 3, 0, 2],
                    _ => &[3, 2, 5],
                };
                if d != Safe && self.input.contains(&k) {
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
        self.clock += dt
            * if d == Mic && self.assisted() {
                0.55
            } else {
                1.
            };
        let fx = if d == Siren && prev.is_none() && self.pulse().is_some() {
            "light"
        } else {
            ""
        };
        let (title, task, hint) = match d {
            Case => (
                "Кофр   /   Контрольные билеты",
                "На крышке три пустых окошка. Под ними выцарапано «По порядку сеансов».",
                if run.poster {
                    "Афиша сверху вниз — глаз, луна, ключ."
                } else {
                    "Оторванная афиша висит на правой стене кинозала."
                },
            ),
            Switch => (
                "Сцена   /   Реле",
                "Зажги все лампы. Тумблер меняет и обе соседние лампы.",
                "Начни с левого края. Если лампа погасла, переключи тумблер справа от неё.",
            ),
            Mic => (
                "Проверка голоса",
                "Подай три импульса подряд, когда стрелка в зелёном секторе.",
                "Стрелка замедлена. Промах не стирает чистые импульсы.",
            ),
            Projector => (
                "Протяжка плёнки",
                "Состыкуй одинаковые метки. Повторный щелчок вынимает отрезок.",
                "Сверяй конец отрезка с началом следующего. Ленту можно развернуть и на месте.",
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
                "Совмести по две волны на каждом экране. Головки связаны ремнями.",
                "Каждая ручка сдвигает и соседнюю справа. Начни с левой головки.",
            ),
            Pressure => (
                "Сброс давления",
                "На вентилях остались пятна краски. Лёша описал порядок в письме.",
                "Солнце жёлтое. Море синее. Кровь красная.",
            ),
            Safe => (
                "Хранилище   /   Нитратная плёнка",
                "Вместо инструкции под стеклом выцветший чертёж насосной.",
                "Найди номера над трубами. Порядок тот же, что при сбросе давления.",
            ),
            Splice => (
                "Монтаж   /   Сентябрь",
                "Сначала сняли трубку. После стука сразу раздался шёпот.",
                "Считай стук и шёпот одним фрагментом. Куда поместится звон?",
            ),
            Siren => (
                "Блокировка сирены",
                "Дождись четырёх вспышек. Кнопка «Сбросить» повторит сигнал.",
                "Нажми кнопки от последней вспышки к первой. После ошибки сигнал изменится.",
            ),
            Radio => (
                "Вечерняя волна",
                "Найди станцию с наклейки на крышке. Лови самый сильный сигнал.",
                "Крайние кнопки меняют частоту на 1 МГц, внутренние — на одну десятую.",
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
                        let shift =
                            (self.dials[i] as f32 - target as f32) * std::f32::consts::TAU / 10.;
                        ui.rect(x - 80., 395., 160., 45., 0x100c0b, 1.);
                        for j in 0..78 {
                            let left = x - 78. + j as f32 * 2.;
                            let phase = j as f32 * 0.17;
                            ui.rect(left, 415. + phase.sin() * 15., 2., 4., GOLD, 0.9);
                            ui.rect(left, 415. + (phase + shift).sin() * 15., 2., 4., OK, 0.9)
                        }
                    }
                }
                if d == Case {
                    ui.center(
                        640.,
                        399.,
                        "ЗАЛ   № 3      •      КОНТРОЛЬНЫЕ КОРЕШКИ",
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
                    format!("Нагрузка   {} А", self.load())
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
                let margin = self.tolerance();
                ui.rect(
                    340. + 600. * (target - margin),
                    296.,
                    margin * 1200.,
                    55.,
                    OK,
                    0.5,
                );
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
                    Projector => "Начало   2           /           Конец   6".into(),
                    Pressure => format!("{} атм", self.pressure()),
                    _ => {
                        if self.clock >= SIGNAL_END {
                            "Приём ответа".into()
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
                    if d == Projector {
                        btn(x - 60., 276., 120., 40., "Развернуть", FLIP + i);
                    } else {
                        ui.rect(x - 32., 292., 64., 16., c, 1.);
                    }
                    let cut = |i| {
                        let (a, b) = self.ends(i);
                        format!("{a} — {b}")
                    };
                    let frame = if d == Projector { cut(i) } else { label.into() };
                    btn(x - spacing * 0.465, 326., spacing * 0.93, 58., &frame, i);
                    if d == Projector {
                        for y in [331., 375.] {
                            for hole in 0..11 {
                                ui.rect(x - 52. + hole as f32 * 10., y, 5., 4., c, 1.)
                            }
                        }
                    }
                    let item = self
                        .input
                        .get(i)
                        .map(|&k| {
                            if d == Projector {
                                cut(k)
                            } else {
                                labels[k].into()
                            }
                        })
                        .unwrap_or("…".into());
                    ui.center(x, 400., &item, 24., CREAM)
                }
            }
        }
        if self.miss {
            ui.center(
                640.,
                447.,
                match d {
                    Mic if !self.assisted() => "Запись сорвалась. Начни заново.",
                    Mic => "Стрелка замедлена. Промахи больше не сбрасывают запись.",
                    Projector => "Плёнку закусило. Проверь стыки.",
                    Siren => "Сигнал изменился.",
                    _ => "Не сработало.",
                },
                20.,
                HOT,
            )
        } else if self.hint {
            ui.center(640., 447., hint, 19., OK)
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
        Projector => &[FLIP + 2, FLIP + 3, 4, 2, 0, 3, 1],
        Fuse => &[0, 1, 3, CHECK],
        Engine => &[0, 1, 2, 1, 0, 1, 2, 1, CHECK],
        Tape => &[0, 0, 0, 1, 1, 1, 1, 2, CHECK],
        Pressure => &[2, 0, 1],
        Safe => &[3, 2, 5],
        Splice => &[1, 4, 3, 0, 2],
        Siren => {
            p.clock = SIGNAL_END;
            &[1, 3, 0, 2]
        }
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
    fn projector_rejects_backwards_cuts_and_can_be_fixed_in_place() {
        let mut p = Puzzle::default();
        for k in [4, 2, 0, 3, 1] {
            assert!(!p.press(Projector, k).0)
        }
        assert!(p.miss);
        p.press(Projector, 1);
        assert_eq!(p.input, [4, 2, 0, 3]);
        assert!(!p.press(Projector, 1).0);
        assert!(!p.press(Projector, FLIP + 2).0);
        assert!(p.press(Projector, FLIP + 3).0);
    }
    #[test]
    fn changed_siren_can_be_replayed_and_answered() {
        let mut p = Puzzle::default();
        p.press(Siren, 3);
        assert!(p.input.is_empty());
        p.clock = SIGNAL_END;
        for k in FLASH {
            assert!(!p.press(Siren, k).0)
        }
        assert!(p.miss);
        let replay = |p: &mut Puzzle| {
            let mut code = [0; 4];
            for (i, k) in code.iter_mut().enumerate() {
                p.clock = 0.75 + i as f32;
                *k = p.pulse().unwrap();
            }
            code
        };
        let code = replay(&mut p);
        assert_ne!(code, FLASH);
        p.press(Siren, RESET);
        assert_eq!(code, replay(&mut p));
        p.clock = SIGNAL_END;
        for (i, k) in code.into_iter().rev().enumerate() {
            assert_eq!(p.press(Siren, k).0, i == 3)
        }
    }
    #[test]
    fn microphone_accepts_assistance_without_losing_progress() {
        let mut p = Puzzle {
            clock: TIMING[0] / 0.78,
            ..Default::default()
        };
        p.press(Mic, 0);
        p.press(Mic, 0);
        assert!(p.input.is_empty() && p.miss);
        p.press(Mic, HINT);
        p.press(Mic, 0);
        p.press(Mic, 0);
        assert!(p.miss);
        assert_eq!(p.input.len(), 1);
    }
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
