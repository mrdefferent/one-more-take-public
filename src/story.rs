//! Chapter I. All durable progress lives here, independent of sound and graphics.
use crate::bridge::*;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use Stage::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Stage {
    Meet,
    Phone,
    Key,
    First,
    Seats,
    Case,
    Power,
    Mic,
    Show,
    Screen,
    Stub,
    Warn,
    Archive,
    Board,
    Motor,
    Tape,
    FindNote,
    Pipes,
    Safe,
    Edit,
    Alarm,
    Escape,
    Home,
    Finish,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub stage: Stage,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub seconds: f32,
    pub lamp: bool,
    #[serde(default)]
    pub unlocked: bool,
    pub close: bool,
    pub photo: bool,
    pub tea: bool,
    pub radio: bool,
    pub log: bool,
    pub poster: bool,
    pub seats: u8,
    pub ending: u8,
    #[serde(default)]
    pub kit: crate::kit::Kit,
    #[serde(default)]
    pub lab_copy: bool,
    #[serde(default)]
    pub lab_free: bool,
    #[serde(default)]
    pub lab_photo: bool,
    #[serde(default)]
    pub lab_z: f32,
    pub selected: usize,
    #[serde(default = "default_order")]
    pub order: [usize; 8],
    pub deaths: u32,
    #[serde(default)]
    pub usher_gone: bool,
    #[serde(default)]
    pub exposed: u8,
    #[serde(default)]
    pub startled: bool,
    #[serde(default)]
    pub charge: f32,
    #[serde(default)]
    pub usher_hits: u8,
}
fn default_order() -> [usize; 8] {
    [0, 1, 2, 3, 4, 5, 6, 7]
}
impl Default for Run {
    fn default() -> Self {
        Self {
            stage: Meet,
            x: 0.,
            z: 4.35,
            yaw: -0.19,
            pitch: -0.055,
            seconds: 0.,
            lamp: false,
            unlocked: false,
            close: false,
            photo: false,
            tea: false,
            radio: false,
            log: false,
            poster: false,
            seats: 0,
            ending: 0,
            kit: Default::default(),
            lab_copy: false,
            lab_free: false,
            lab_photo: false,
            lab_z: 0.,
            selected: 0,
            order: default_order(),
            deaths: 0,
            usher_gone: false,
            exposed: 0,
            startled: false,
            charge: 0.,
            usher_hits: 0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_brightness")]
    pub brightness: f32,
    pub volumes: [f32; 4],
    pub sensitivity: f32,
    pub fullscreen: bool,
    pub reduced: bool,
    #[serde(default = "default_film")]
    pub film: bool,
    /// Graphics quality: 0 low, 1 medium, 2 high.
    #[serde(default = "default_quality")]
    pub quality: u8,
}
fn default_quality() -> u8 {
    1
}
fn default_film() -> bool {
    true
}
fn default_brightness() -> f32 {
    0.48
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            brightness: default_brightness(),
            volumes: [0.72, 0.68, 0.8, 0.58],
            sensitivity: 0.45,
            fullscreen: false,
            reduced: false,
            film: default_film(),
            quality: default_quality(),
        }
    }
}
fn folder() -> PathBuf {
    let mut dir = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    dir.push("OneMoreTake");
    dir.push("chapter1-bevy");
    dir
}
pub fn read<T: serde::de::DeserializeOwned>(file: &str) -> Option<T> {
    serde_json::from_slice(&fs::read(folder().join(file)).ok()?).ok()
}
pub fn write(file: &str, data: &impl Serialize) -> bool {
    let root = folder();
    (|| -> std::io::Result<()> {
        fs::create_dir_all(&root)?;
        let tmp = root.join("writing.tmp");
        fs::write(&tmp, serde_json::to_vec(data)?)?;
        fs::rename(tmp, root.join(file))
    })()
    .is_ok()
}
pub const FILES: [&str; 4] = ["auto.json", "one.json", "two.json", "three.json"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Bath,
    Duplicate,
    Alice,
    Tea,
    Desk,
    Photo,
    Radio,
    Call,
    Coat,
    Booth,
    Street,
    Door,
    S8,
    S7,
    S14,
    Poster,
    Box,
    Switch,
    Micro,
    Lens,
    Return,
    Ledger,
    Fuse,
    Engine,
    TapeDeck,
    Splice,
    Pressure,
    Locker,
    Wall,
    Siren,
    Hide,
    Lure,
}
use Spot as S;
#[derive(Clone, Copy, Debug)]
pub struct Point(pub Spot, pub Vec3, pub &'static str);
pub const POINTS: &[Point] = &[
    Point(S::Bath, vec3(-11.7, 1.13, -7.63), "Ванночка с фотографией"),
    Point(S::Duplicate, vec3(-11.7, 1.18, -22.38), "Стол для печати"),
    Point(S::Alice, vec3(-1.6, 1.54, -3.32), "Алиса"),
    Point(S::Tea, vec3(-1.04, 1.16, -2.55), "Чай с лимоном"),
    Point(S::Desk, vec3(-2.30, 1.12, -2.59), "Тетрадь Алисы"),
    Point(S::Radio, vec3(-0.55, 1.27, -2.53), "Приёмник"),
    Point(S::Photo, vec3(-5.3, 1.43, 1.), "Фотокабина"),
    Point(S::Call, vec3(5.9, 1.28, 0.8), "Телефон"),
    Point(S::Coat, vec3(-5.8, 1.31, -3.68), "Гардероб"),
    Point(S::Booth, vec3(6.88, 1.42, 3.5), "Служебное крыло"),
    Point(S::Street, vec3(0., 1.46, 5.8), "На улицу"),
    Point(S::Door, vec3(3.75, 1.38, -5.), "Зал № 3"),
    Point(S::S8, vec3(5.36, 1.04, -10.55), "Ряд 8   /   место 8"),
    Point(S::S7, vec3(2.14, 1.04, -14.93), "Ряд 5   /   место 7"),
    Point(S::S14, vec3(10.46, 1.04, -19.31), "Ряд 2   /   место 14"),
    Point(S::Poster, vec3(12.31, 1.55, -16.6), "Афиша"),
    Point(S::Box, vec3(9.1, 0.97, -7.15), "Кофр с плёнкой"),
    Point(S::Switch, vec3(-4.78, 1.42, -12.), "Рубильник"),
    Point(S::Micro, vec3(3.75, 1.48, -22.72), "Микрофон"),
    Point(S::Lens, vec3(0.9, 1.35, -7.75), "Кинопроектор"),
    Point(S::Return, vec3(40., 1.3, 1.92), "Вернуться к Алисе"),
    Point(S::Ledger, vec3(52., 0.93, -4.6), "Архив смен"),
    Point(S::Fuse, vec3(34., 1.4, -4.7), "Щиток"),
    Point(S::Engine, vec3(28., 1.28, -3.), "Дизель"),
    Point(S::TapeDeck, vec3(28., 1.29, -15.5), "Магнитофон"),
    Point(S::Splice, vec3(52., 0.96, -15.5), "Монтажный стол"),
    Point(S::Pressure, vec3(28., 1.26, -25.7), "Коллектор"),
    Point(S::Locker, vec3(52., 1.08, -25.5), "Сейф"),
    Point(S::Wall, vec3(40., 1.45, -31.77), "Письмо за решёткой"),
    Point(S::Siren, vec3(54.6, 1.45, -30.), "Сирена"),
    Point(S::Hide, vec3(35., 1.35, 1.6), "Спрятаться"),
    Point(S::Hide, vec3(45., 1.35, 1.6), "Спрятаться"),
    Point(S::Hide, vec3(37., 1.35, -20.45), "Спрятаться"),
    Point(S::Hide, vec3(47., 1.35, -20.45), "Спрятаться"),
    Point(S::Lure, vec3(37.6, 1.15, -12.), "Включить шумовую машину"),
    Point(S::Lure, vec3(42.4, 1.15, -23.), "Включить шумовую машину"),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Case,
    Switch,
    Mic,
    Projector,
    Fuse,
    Engine,
    Tape,
    Pressure,
    Safe,
    Splice,
    Siren,
    Radio,
}
#[derive(Clone, Debug)]
pub enum Page {
    Title,
    Play,
    Pause,
    Saves(bool),
    Settings(bool),
    Journal,
    Dead,
    End,
    Note(&'static str, &'static str),
    Photograph,
    Talk(Vec<(&'static str, &'static str)>, u8),
    Puzzle(Device),
}
const A: &str = "Алиса";
const M: &str = "Максим";
pub const UNKNOWN: &str = "...";
use Page::{Note, Photograph, Play, Puzzle, Talk};
use UNKNOWN as N;
impl Run {
    pub fn pos(&self) -> Vec2 {
        vec2(self.x, self.z)
    }
    pub fn move_to(&mut self, x: f32, z: f32, yaw: f32) {
        self.x = x;
        self.z = z;
        self.yaw = yaw;
        self.pitch = 0.;
    }
    pub fn zone(&self) -> u8 {
        if self.x > 20. {
            3
        } else if self.z < -5. {
            2
        } else {
            1
        }
    }
    pub fn haunt(&self) -> bool {
        self.zone() == 3 && (Tape..=Escape).contains(&self.stage)
    }
    pub fn job(&self) -> (&'static str, &'static str) {
        match self.stage{
 Meet=>("Я обещал дождаться Алису.","Подойди к кассе. Для разговора наведи взгляд на Алису и нажми E."),
 Phone=>("Кому понадобилось звонить в закрытый кинотеатр?","Телефон в фойе, на столике у окна справа от кассы."),
 Key=>("Алиса сказала, ключ остался в гардеробе.","Осмотри стойку гардероба слева от кассы."),
 First=>("Мой билет. Зал № 3. Восьмой ряд, восьмое место.","Место 8 у прохода. Можно взять другую копию плёнки в проявочной за левой стеной зала."),
 Seats if self.seats&1==0=>("На обрывке две пары чисел. Ряды и места?","5 / 7 — слева у центрального прохода. 2 / 14 — у правой стены, если смотреть на сцену."),
 Seats=>("Осталась вторая пара чисел.","Ищи место 14 во втором ряду у правой стены. Подсвети спинки фонарём."),
 Case if !self.poster=>("Три значка. Я их где-то здесь видел.","На правой стене зала висит афиша. Порядок фильмов подскажет порядок цифр на кофре."),
 Case=>("У кофра три колёсика. По одному на каждый сеанс.","Кофр у задней стены справа от дверей. Сопоставь символы на билетах и порядок картин с афиши."),
 Power if self.lab_copy && !self.lab_free=>("Кто-то идёт между стеллажами.","Удерживай фигуру в луче фонаря (F). Любая из двух дверей ведёт обратно в зал."),
 Power=>("На катушке пометка «Проба голоса». Нет питания.","На левой стене возле седьмого ряда есть рубильник. Переключатели связаны."),
 Mic=>("На сцене горит лампа микрофона.","На сцене включился микрофон. Настрой его по импульсам на шкале."),
 Show=>("На коробке написано «Показ только в пустом зале».","Проектор слева у входа в зал. Соедини фрагменты по стыкам, некоторые нужно развернуть."),
 Screen=>("Проектор работает. Что он показывает?","Вернись к проектору и несколько секунд посмотри на большой экран. Обрати внимание на последний ряд."),
 Stub=>("За спиной щёлкнул компостер.","На спинке кресла 8 в последнем ряду новый билет. Подойди со стороны входа."),
 Warn=>("Кто такой А. Соколов?","Покажи найденный в зале корешок Алисе у кассы."),
 Archive=>("Алиса дала мне связку ключей. Где дежурил Лёша?","Служебный вход за телефоном. В архиве справа от входа открой журнал смен."),
 Board=>("У дизеля пять линий. Нагрузка указана в журнале.","Щиток в генераторной слева от входа. Сверь нагрузку с записями."),
 Motor=>("Теперь можно запустить дизель.","Стартер в генераторной у левой стены. Прочти порядок запуска."),
 Tape=>("Лёша дежурил в студии звукозаписи.","Вторая комната слева. Держи Ctrl, чтобы двигаться тихо. Ищи шкафы и шумовые машины в коридорах."),
 FindNote=>("Лёша говорил о решётке в тоннеле.","Иди до конца центрального коридора. В свете фонаря видна записка."),
 Pipes=>("Солнце, море, кровь. Что он имел в виду?","В насосной, третьей комнате слева, сопоставь образы из письма с цветом труб."),
 Safe=>("Номера на трубах. В хранилище кодовый замок.","Третья комната справа. Введи цифры из насосной в порядке сброса давления."),
 Edit=>("В банке обрывки исходной плёнки.","Монтажная во второй комнате справа. Сопоставь концы фрагментов."),
 Alarm=>("Сирена. Я больше не слышу шагов.","В конце тоннеля за хранилищем отключи сирену. Повтори последовательность в обратном порядке."),
 Escape=>("Два голоса. Один ключ.","Беги к южной двери. Вход по центру, за первым перекрёстком."),
 Home=>("Хочу, чтобы Алиса услышала это сама.","Отнеси запись Алисе в кассу."),
 Finish=>("Я обещал проводить её домой.","Выход на улицу напротив кассы. Можно остаться ещё ненадолго.")
 }
    }
    pub fn valid_bag(&self) -> bool {
        let mut o = self.order;
        o.sort_unstable();
        self.selected < 8 && o == default_order()
    }
    pub fn inventory(&self) -> [(&'static str, &'static str); 8] {
        let mut a=[("Билет","Кинотеатр «Октябрь». 16 октября 1998 года. Зал № 3. Ряд 8. Место 8. На обороте моё имя, выведенное чужой рукой."),("",""),("",""),("",""),("",""),("",""),("",""),("","")];
        if self.stage >= Warn {
            a[0] = ("Два билета", "Один ряд, одно место, один сеанс. На моём билете одно отверстие. На билете А. Соколова дырки идут по краю, одна за другой.")
        }
        if self.stage >= First {
            a[1] = (
                "Ключ",
                "Латунный ключ от зала. Между бороздками застряла мокрая красная нитка.",
            )
        }
        if self.stage >= Archive {
            a[1] = (
                "Связка",
                "Ключи Алисы от служебного крыла. На брелоке выцарапано «М + А».",
            )
        }
        if self.stage >= Power {
            a[2]=("Плёнка","На коробке написано «Проба голоса. Не пускать в зал со зрителями». Внутри пахнет мокрым пальто.")
        }
        if self.stage >= Edit {
            a[2] = (
                "Негатив",
                "Лицо за стеклом будки закрашено на каждом кадре. Звуковая дорожка срезана.",
            )
        }
        if self.stage >= Alarm {
            a[2]=("Запись","Два голоса. Алиса просит охранника открыть дверь. Второй голос отвечает ей моим голосом. Я тогда был в другом городе.")
        }
        if self.photo {
            a[3] = (
                "Фото",
                "Наш единственный снимок. На обороте Алиса написала свой домашний номер.",
            )
        }
        if self.zone() == 3 || self.stage >= Archive {
            a[4] = (
                "Пупуе",
                "Рогатка из женских трусиков. Снаряд — сквирт. Зажми ЛКМ, чтобы натянуть резинку. Отпусти для выстрела. Быстрый клик даёт короткий выстрел.",
            );
            a[5]=("РПГ-7","Реквизит. Из ствола пахнет жжёной киноплёнкой. Два заряда, после выстрела нажми R.");
        }
        if self.kit.cloth && !self.kit.used {
            a[6] = if self.kit.dressed {
                ("Повязка", "E — восстановить 60 здоровья. Одно применение.")
            } else {
                ("Марля", "Из кармана пальто. Перетащи на флакон из архива.")
            };
        }
        if self.kit.spirits && !self.kit.dressed {
            a[7] = ("Антисептик", "Соедини с марлей из гардероба.");
        }
        self.order.map(|i| a[i])
    }
    pub fn clues(&self) -> Vec<&'static str> {
        let mut v = vec!["Кинотеатр «Октябрь». 16 октября 1998. Северин."];
        if self.stage >= Seats && !self.lab_copy {
            v.push("Ряд 8. Билет с луной — 6. На обороте «5 / 7» и «2 / 14».")
        }
        if self.seats & 1 != 0 {
            v.push("Ряд 5. Билет с ключом — 1. На обороте «2 / 14».")
        }
        if self.seats & 2 != 0 {
            v.push("Ряд 2. Билет с глазом — 9.")
        }
        if self.poster {
            v.push("Афиша. «Открытый глаз», «Луна за окном», «Ключ от его комнаты».")
        }
        if self.stage >= Warn {
            v.push("Второй билет. А. Соколов. Звукозапись.")
        }
        if self.stage >= Board {
            v.push("Дизель выдержит 17 А. Линия архива должна быть включена.")
        }
        if self.stage >= FindNote {
            v.push("Копирует голос с плёнки. Даже вдох перед фразой.")
        }
        if self.stage >= Pipes {
            v.push("Клапаны — солнце, море, кровь. Их номера открывают сейф.")
        }
        if self.stage >= Alarm {
            v.push("Отключение сирены — повторить четыре сигнала в обратном порядке.")
        }
        match self.kit.trail {
            1 => v.push("Запасная дорожка. Там, где Алиса слушала музыку."),
            2 => v.push("В зале — билет с глазом. Посмотреть под сиденьем."),
            3 => v.push("Обратный звонок. Снять трубку в фойе."),
            4 => v.push("Проявить след на стекле объектива в зале."),
            5 => v.push("Негатив Лёши. Вложить под общее фото в фотобудке."),
            6 => v.push("На снимке нас трое. Алиса узнала брата."),
            _ => (),
        }
        if self.lab_photo {
            v.push("Проявочная. Пока держу его в луче, он стоит.")
        }
        if self.lab_copy {
            v.push("Вторая копия. Провод тянется к рубильнику в зале.")
        }
        v
    }
    pub fn interact(&mut self, id: Spot) -> Page {
        if id == S::Bath {
            self.lab_photo = true;
            return Note("Снимок ещё мокрый","Я у кассы. За моим плечом видна рука. На запястье часы Алисы с трещиной поперёк циферблата. На полях Лёшиным почерком — «В свете он остаётся на месте. Копию оставил под дальней красной лампой».");
        }
        if id == S::Duplicate {
            if self.lab_copy || self.stage >= Power {
                return Note(
                    "Пустая ванночка",
                    "На дне остался мокрый круг. Пахнет уксусом.",
                );
            }
            if self.stage < First {
                return Note("Катушка", "На крышке номер третьего зала.");
            }
            self.lab_copy = true;
            self.lab_z = -14.5;
            self.stage = Power;
            return Note("Дубль 2","Вместо даты на крышке моё имя. Снимаю катушку со стола. За стойкой кто-то делает такой же вдох, как я. Под крышкой схема питания проектора.");
        }
        if id == S::Alice && self.stage == Warn && self.lab_photo {
            self.stage = Archive;
            return Talk(vec![(M,"Я принёс корешок. И эту фотографию. Узнаёшь его?"),(A,"Лёша. У него на руке мои часы. Он пропал в сентябре, когда закрывал студию."),(M,"А кто тогда держал фотоаппарат?"),(A,"Макс, я сама проявляла этот снимок. Вчера. Мы с тобой тогда ещё не встретились."),(A,"Посиди со мной. Здесь свет останется до утра."),(A,"Когда будешь готов, возьми ключи и реквизит. В архиве остался журнал смен брата.")],0);
        }
        match (self.kit.trail, id) {
            (1, S::Radio) if self.radio => {
                self.kit.trail = 2;
                return Talk(vec![(N,"Проба. Алиска, когда тебе было шесть, ты боялась того глаза на билете."),(A,"Лёша?"),(N,"Я приклеил его снизу, чтобы ты не видела.")],0);
            }
            (2, S::S14) => {
                self.kit.trail = 3;
                return Note("Под сиденьем","Под липкой лентой нашлась телефонная карточка. На ней три слова «Сними трубку, Макс».");
            }
            (3, S::Call) => {
                self.kit.trail = 4;
                return Talk(
                    vec![
                        (N, "Максим? Я в будке. Меня здесь видно?"),
                        (M, "В какой будке?"),
                        (N, "В зале. Дыхни на объектив."),
                    ],
                    0,
                );
            }
            (4, S::Lens) => {
                self.kit.trail = 5;
                return Note("Проявка","На запотевшей линзе отпечатался маленький силуэт. С края стекла отлип негатив. По размеру как раз для фотобудки.");
            }
            (5, S::Photo) if self.photo => {
                self.kit.trail = 6;
                return Talk(
                    vec![
                        (A, "Стой. Не вынимай, пока не погаснет лампа."),
                        (M, "Это он? Между нами?"),
                        (A, "У него на руке мои часы. Даже трещинка на месте."),
                        (A, "Макс, можно я заберу именно этот снимок?"),
                    ],
                    0,
                );
            }
            _ => (),
        }
        match id{
 S::Bath|S::Duplicate=>unreachable!(),
 S::Alice=>match self.stage{
 Meet=>Talk(vec![(A,"Макс! Ты весь мокрый. Чай ещё горячий. Я уже думала, что ты передумал."),(M,"И пропустить прогулку до твоего дома под одним зонтом?"),(A,"Слушай, а ты кому-нибудь говорил, что придёшь?"),(M,"Нет. А что?"),(A,"Минуту назад в кассу просунули твой билет. С той стороны, где сейчас стоишь ты."),(A,"Я подняла глаза… в фойе пусто. Только стекло запотело. Изнутри.")],1),
 Screen=>Talk(vec![(A,"Макс, а кто у тебя там возится?"),(M,"Где?"),(A,"На экране. Я вижу отсюда через двери.")],0),
 Stub=>Talk(vec![(A,"Кто-то погасил билет. Я этот щелчок за стеной слышу всю смену."),(M,"В последнем ряду?"),(A,"Да. Там, где ты нашёл первый конверт.")],0),
 Warn=>{self.stage=Archive;Talk(vec![(M,"Я видел себя на экране. Я ещё стоял у проектора, а на плёнке уже шёл к выходу."),(A,"Макс, у тебя руки ледяные. Сядь рядом."),(M,"Вот. Нашёл под скобой. Знаешь, кто это?"),(A,"Дай сюда. Это же Лёшин почерк."),(M,"Он тоже здесь работает?"),(A,"Мой брат. В сентябре пошёл закрывать студию звукозаписи. С тех пор мы его ищем."),(A,"А вчера он вызвал меня по внутренней связи. Попросил оставить ему восьмое место."),(M,"Ты поэтому осталась на ночную смену?"),(A,"Поэтому осталась. А тебя я позвала, потому что очень хотела увидеть."),(A,"Возьми ключи. В архиве есть журнал смен. Если станет страшно, возвращайся. Я свет не выключу."),(A,"И держи. Это из ящика с реквизитом."),(M,"Алис. Это РПГ и… трусы?"),(A,"В гранатомёте два заряда. А эту штуку натягивай за резинку. Только здесь не пробуй.")],0)},
 Home=>Talk(vec![(M,"Нашёл. Только дослушай до конца."),(N,"Алиса, открой мне. Я промок."),(A,"Этот голос… Я бы открыла. Макс, это же ты."),(M,"В сентябре я ещё жил в общежитии. Мы познакомились только в октябре."),(A,if self.photo{"Смотри на наше фото. Ты помнишь, что я сказала тебе перед вспышкой?"}else{"Скажи что-нибудь, чего он не мог слышать через микрофон."})],2),
 Finish=>Talk(vec![(A,if self.ending==1{"Подожди, я возьму зонт. Давай сегодня длинной дорогой?"}else{"Я забрала кассету. Завтра отнесём её следователю вместе."}),(M,"А свет?"),(A,"Пусть горит.")],0),
 _ if self.stage>=Archive=>Talk(vec![(A,"Садись. Мне легче, когда я слышу, как ты дышишь."),(M,"Тут так тихо. Сколько я могу здесь пробыть?"),(A,"Сколько захочешь. Дай мне вторую руку, эта уже согрелась.")],0),
 _=>Talk(vec![(A,"Здесь всегда так тепло от лампы. Иногда хочется остаться до утра."),(A,"У дверей есть фотокабина. Давай сделаем снимок, пока ещё работает?")],0)},
 S::Tea=>{if !self.tea{self.kit.hp=100;}self.tea=true;Talk(vec![(M,"Ты запомнила, что я пью без сахара?"),(A,"Ты удивишься, сколько я всего запомнила."),(M,"На твоей чашке след помады."),(A,"Макс… это твоя чашка.")],0)},
 S::Desk=>{self.log=true;Note("На полях тетради","«Купить лимон. Забрать из проявки фото Лёши. Спросить Макса, что он делает в субботу». Последняя строчка зачёркнута. Под ней ещё пять точно таких же.")},
 S::Radio if !self.radio=>Puzzle(Device::Radio),
 S::Radio=>Talk(vec![(A,"Слышишь? Эту песню папа ставил по воскресеньям, когда мы ещё жили у моря."),(M,"Покажешь мне как-нибудь, где это?"),(A,"В субботу. После пяти.")],0),
 S::Photo if self.photo=>Photograph,
 S::Photo if self.stage==Meet=>Note("Четыре кадра","Алиса оставила в щели две монеты. Лучше сначала поздороваться."),
 S::Photo=>Talk(vec![(A,"Подвинься чуть ближе, а то не влезем. Ещё чуть-чуть."),(M,"Алис, на лавочке ещё полметра."),(A,"Ну вот. Обязательно было замечать?")],3),
 S::Call if self.stage==Phone=>{self.stage=Key;Talk(vec![(N,"Девушка, у меня на месте кто-то сидит."),(M,"Я не из кассы. Какой у вас ряд?"),(N,"Восьмой. Место восемь."),(M,"У меня в кармане такой же билет."),(N,"Знаю. Вы его сейчас достанете."),(A,"Макс, с кем ты говоришь? Я утром выдернула шнур."),(M,"Мне надо заглянуть в зал."),(A,"Ключ в гардеробе. Только не закрывай за собой.")],0)},
 S::Call=>Note("Внутренняя линия","В трубке тихо шуршит дождь. Чёрный провод обрывается в десяти сантиметрах от розетки."),
 S::Coat if self.stage==Key=>{self.kit.cloth=true;self.stage=First;Note("Номерок 08","Под тяжёлым чужим пальто лежал ключ от третьего зала. Пальто мокрое, а пол под ним совершенно сухой. В кармане свёрток марли. Заберу его.")},
 S::Coat if self.stage>=First && !self.kit.cloth=>{self.kit.cloth=true;Note("Карман","Нашёл марлю.")}, S::Coat=>Note("Гардероб","Одно чёрное пальто. Остальные крючки пусты."),
 S::Street if self.stage==Finish=>Page::End,
 S::Street=>Note("Дождь","Я обещал Алисе проводить её до дома. Без неё не уйду."),
 S::Door if self.stage<First=>Note("Зал закрыт","У Алисы должен быть ключ."),
 S::Door=>Play,
 S::Booth if self.stage>=Archive && self.stage<Home=>{self.move_to(40.,0.,0.);Play},
 S::Booth=>Note("Только для персонала","Служебную дверь открывают ключом от кассы."),
 S::Return=>{self.move_to(5.61,3.5,-1.27);if self.stage==Escape{self.stage=Home}Play},
 S::S8 if self.stage==Screen=>Note("Восьмое место","Под ладонью дрожит спинка. На сиденье падает свет с экрана."),
 S::S8 if self.stage==Stub=>{self.stage=Warn;Note("Контрольный корешок","Под скобой второй билет. Те же дата, ряд и место, что на моём. По краю частые круглые дырки. На обороте «А. Соколов. Звукозапись». Покажу Алисе.")},
 S::S8 if self.stage>=Warn=>Note("Восьмое место","Скоба пуста. Под ней на бархате круглые следы."),
 S::S8=>{if self.stage==First{self.stage=Seats}Note("Луна   /   6","В конверте обрывок билета с луной и цифрой 6. На обороте две пары чисел — 5 / 7 и 2 / 14. Вместо надрыва круглое отверстие.")},
 S::S7|S::S14 if self.stage<Seats=>Note("Конверт","Сургучная печать. Сначала надо проверить место из моего билета."),
 S::S7|S::S14=>{self.seats|=if id==S::S7{1}else{2};if self.seats==3&&self.stage==Seats{self.stage=Case}
 if id==S::S7 {Note("Ключ   /   1","На обороте «2 / 14». К бумаге прилипла длинная красная нитка.")}
 else{Note("Глаз   /   9","Край билета ещё тёплый. Под рисунком мелко набрано «Тройной сеанс».")}},
 S::Poster=>{self.poster=true;Note("Тройной сеанс","Сверху вниз на афише идут три картины. «Открытый глаз». «Луна за окном». «Ключ от его комнаты». Внизу наклеена фотография кофра с тремя колёсиками.")},
 S::Box if self.stage==Case=>Puzzle(Device::Case),
 S::Box=>Note("Кофр","На крышке три прорези для контрольных билетов. К каждой липнет бумажная пыль."),
 S::Switch if self.stage==Power=>Puzzle(Device::Switch),
 S::Switch=>Note("Сеть","Автомат кинозала связан с замком кофра. На крышке надпись «Дождаться катушки»."),
 S::Micro if self.stage==Mic=>Puzzle(Device::Mic),
 S::Micro=>Note("Микрофон","Из сетки пахнет табаком. Кто-то совсем недавно дышал в него."),
 S::Lens if self.stage==Show=>Puzzle(Device::Projector),
 S::Lens if self.stage==Screen=>Note("КПТ-3","Обе катушки неподвижны. Но кадры на экране сменяют друг друга."),
 S::Lens=>Note("КПТ-3","Пахнет перегретой изоляцией. На объективе три глубокие царапины."),
 S::Ledger=>{self.kit.spirits=true;self.kit.trail=self.kit.trail.max(1);if self.stage==Archive{self.stage=Board}Note("Журнал смен   /   14 сентября","«Соколов А. Звукозапись. Смена с 22 до 6. Дизель держит ровно 17 ампер, архив не отключать». На полях другим карандашом «Услышал шаги. Запустил шумовую машинку. Теперь он у неё». Под обложкой флакон и записка «Алиске. Запасная дорожка на твоём радио».")},
 S::Fuse if self.stage==Board=>Puzzle(Device::Fuse),
 S::Engine if self.stage==Motor=>Puzzle(Device::Engine),
 S::TapeDeck if self.stage==Tape=>Puzzle(Device::Tape),
 S::Wall if self.stage>=FindNote=>{if self.stage==FindNote{self.stage=Pipes}Note("Письмо Лёши","«Если найдёшь меня, не открывай дверь, пока не увидишь мои руки. У него пальцы гнутся в обе стороны. Страви давление в порядке солнце, море, кровь. Номера на трубах открывают сейф. Лёша».")},
 S::Pressure if self.stage==Pipes=>Puzzle(Device::Pressure),
 S::Locker if self.stage==Safe=>Puzzle(Device::Safe),
 S::Splice if self.stage==Edit=>Puzzle(Device::Splice),
 S::Siren if self.stage==Alarm=>Puzzle(Device::Siren),
 S::Hide|S::Lure=>Play,
 S::Splice=>Note("Монтажный стол","Рядом пустая банка от негатива. На крышке нацарапано «Оригинал в сейфе»."),
 S::Pressure=>Note("Коллектор","Под манометром надпись «Код шкафа меняют после каждого сброса»."),
 S::Siren=>Note("Сигнальная линия","Четыре канала. Сигнал с монтажного стола записывается в память прибора."),
 S::TapeDeck=>Note("Катушечник","Кнопка пуска западает, на ленте кто-то написал губной помадой «АЛИСЕ»."),
 S::Engine|S::Fuse if self.stage>=Tape=>Note("Дизель","Между ударами поршней слышен скрежет. Как будто по корпусу водят гвоздём."),
 _=>Note("Служебная отметка","Нет питания. На металле остались следы от влажных пальцев.")
 }
    }
    pub fn choose(&mut self, choice: u8, left: bool) -> Page {
        match choice {
            1 => {
                self.stage = Phone;
                self.close = left;
                Talk(
                    if left {
                        vec![
                            (M, "Я пришёл к тебе. И никуда один не уйду."),
                            (A, "Тогда я скажу тебе одну вещь… Чёрт. Телефон. Возьмёшь?"),
                        ]
                    } else {
                        vec![
                            (M, "Давай разберёмся, кто тут остался."),
                            (A, "Опять этот звонок. Макс, ответь, пожалуйста."),
                        ]
                    },
                    0,
                )
            }
            2 => {
                self.stage = Finish;
                self.ending = if left { 1 } else { 2 };
                Talk(
                    if left {
                        vec![
                            (
                                M,
                                if self.tea {
                                    "Ты оставила мне свою чашку с помадой. Я понял намёк."
                                } else {
                                    "Я ношу зонт даже в солнечный день. На случай, если ты согласишься пойти со мной."
                                },
                            ),
                            (A, "Давно согласилась, дурак. Дай руку."),
                        ]
                    } else {
                        vec![
                            (M, "Мы пойдём в милицию вместе. И Лёшу тоже найдём."),
                            (A, "Хорошо. Только не отпускай мою руку."),
                        ]
                    },
                    0,
                )
            }
            3 => {
                if left {
                    self.photo = true;
                    Photograph
                } else {
                    Talk(vec![(M, "Давай после смены."), (A, "Я буду ждать.")], 0)
                }
            }
            _ => Play,
        }
    }
    pub fn solve(&mut self, d: Device) -> Page {
        use Device as D;
        match d {
            D::Radio => {
                self.radio = true;
                self.interact(S::Radio)
            }
            D::Case => {
                self.stage = Power;
                Note("Катушка без названия","На катушке «Проба голоса». К ней примотана схема. От рубильника у левой стены провод идёт к микрофону, оттуда к проектору.")
            }
            D::Switch => {
                self.stage = Mic;
                Note(
                    "Сцена подключена",
                    "Лампа над микрофоном загорелась. Из динамиков идёт тихий гул.",
                )
            }
            D::Mic => {
                self.stage = Show;
                Talk(
                    vec![
                        (M, "Раз, два… Проверка."),
                        (N, "Раз, два…"),
                        (M, "Эхо?"),
                        (N, "…проверка."),
                    ],
                    0,
                )
            }
            D::Projector => {
                self.stage = Screen;
                Play
            }
            D::Fuse => {
                self.stage = Motor;
                Note("Питание подано","Щиток загудел. Теперь можно запустить сам дизель. Инструкцию приклеили к стартеру.")
            }
            D::Engine => {
                self.stage = Tape;
                Play
            }
            D::Tape => {
                self.stage = FindNote;
                Talk(vec![("Лёша","Аля, если папа спросит, скажи, что я вышел на минуту. Ему вредно волноваться."),("Лёша","В конце тоннеля, на стене за решёткой, я оставил письмо. Там написано, как достать оригинал."),(N,"Аля, если папа спросит…")],0)
            }
            D::Pressure => {
                self.stage = Safe;
                Note("Ноль атмосфер","За стеной хранилища щёлкнул замок. На краске под номерами труб остались отпечатки пальцев.")
            }
            D::Safe => {
                self.stage = Edit;
                Note("Оригинал","Внутри вырезанные фрагменты звуковой дорожки. И удостоверение Лёши. От снимка остались только руки на плечах.")
            }
            D::Splice => {
                self.stage = Alarm;
                Note("Сработала сирена","Запись собрана. Грохот идёт из правого конца тоннеля за хранилищем. На крышке пульта схема «Вводить сигналы в обратном порядке».")
            }
            D::Siren => {
                self.stage = Escape;
                Talk(
                    vec![
                        (A, "Макс! Я открыла дверь. На мой голос, скорее!"),
                        (N, "Макс. Я открыла. На мой голос."),
                    ],
                    0,
                )
            }
        }
    }
}
