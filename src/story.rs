//! Chapter I. All durable progress lives here, independent of sound and graphics.
use macroquad::prelude::*;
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
    pub selected: usize,
    pub deaths: u32,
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
            selected: 0,
            deaths: 0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub volumes: [f32; 4],
    pub sensitivity: f32,
    pub fullscreen: bool,
    pub reduced: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            volumes: [0.72, 0.68, 0.8, 0.58],
            sensitivity: 0.45,
            fullscreen: false,
            reduced: false,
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
    dir.push("chapter1");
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
const N: &str = "Нечто";
use Page::{Note, Photograph, Play, Puzzle, Talk};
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
 Meet=>("Найди Алису у кассы","Она ждёт под лампочками. Подойди и наведи взгляд на её лицо."),
 Phone=>("Ответь на звонок","Телефон на правой стене у окна. В фойе с тобой ничего не случится."),
 Key=>("Проверь гардероб","Слева от кассы на стойке лежит забытый номерок. Возьми ключ."),
 First=>("Зал № 3   /   проверь место 8 в ряду 8","Двери справа от кассы. Последний ряд ближе всего к входу. Ищи светлый конверт у прохода."),
 Seats if self.seats&1==0=>("Найди конверт в пятом ряду","Седьмое место у центрального прохода слева. Ряды считают от сцены."),
 Seats=>("Проверь дальний край второго ряда","Место 14 у правой стены. Пройди по боковому проходу."),
 Case=>("Восстанови код кофра","У задней стены справа от входа в зал. Прочти обрывок афиши на правой стене. Цифры с билетов записаны ниже."),
 Power=>("Включи питание сцены","На левой стене зала, около седьмого ряда. Переключатели связаны."),
 Mic=>("Настрой микрофон на сцене","С центрального прохода подойди к стойке. Проследи за импульсами на шкале."),
 Show=>("Заправь проектор за последним рядом","Слева у входа в зал. Нужно соединить совпадающие концы плёнки."),
 Warn=>("Уходи из зала к Алисе","Держись центрального прохода. Алиса ждёт у кассы."),
 Archive=>("Найди журнал смен в архиве","Служебный вход за телефоном. В крыле открой блокнот для плана. Архив справа от входа."),
 Board=>("Подай питание на дизель","Щиток в генераторной, слева от входа. Сверь нагрузку с записями."),
 Motor=>("Запусти дизель","В генераторной у левой стены. После пуска Билетёр слышит шаги и видит свет."),
 Tape=>("Найди запись Лёши","Звукозапись, вторая комната слева. Беги с Shift, крадись с Ctrl. Шумовая машина уведёт Билетёра. В шкафу безопасно."),
 FindNote=>("Проверь стену в конце тоннеля","Иди до конца центрального коридора. В свете фонаря видна записка."),
 Pipes=>("Сбрось давление в насосной","Третья комната слева. Сверь письмо из тоннеля с надписями на трубах."),
 Safe=>("Открой сейф в хранилище","Третья комната справа. Порядок клапанов указан в письме. Цифры на стене в насосной."),
 Edit=>("Склей запись в монтажной","Вторая комната справа. Уложи фрагменты так, чтобы шум на стыках исчез."),
 Alarm=>("Заглуши сирену в конце тоннеля","На востоке за хранилищем. Выключи фонарь, отвлеки его шумом и доберись до панели."),
 Escape=>("Возвращайся в фойе","Беги к южной двери. Вход по центру, за первым перекрёстком. Укрытия рядом с дверью."),
 Home=>("Передай запись Алисе","Она у кассы. Рядом с Алисой безопасно."),
 Finish=>("Открой входную дверь","Выход на улицу напротив кассы. Можно остаться ещё ненадолго.")
 }
    }
    pub fn inventory(&self) -> [(&'static str, &'static str); 4] {
        let mut a=[("Билет","Кинотеатр «Октябрь». 16 октября 1998 года. Зал № 3. Ряд 8. Место 8. На обороте моё имя, выведенное чужой рукой."),("",""),("",""),("","")];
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
        a
    }
    pub fn clues(&self) -> Vec<&'static str> {
        let mut v = vec!["Кинотеатр «Октябрь». 16 октября 1998. Северин."];
        if self.stage >= Seats {
            v.push("Ряд 8. Билет с луной — 6. На обороте «5 / 7» и «2 / 14».")
        }
        if self.seats & 1 != 0 {
            v.push("Ряд 5. Билет с ключом — 1. На обороте «2 / 14».")
        }
        if self.seats & 2 != 0 {
            v.push("Ряд 2. Билет с глазом — 9.")
        }
        if self.poster {
            v.push("Порядок с афиши — глаз, луна, ключ.")
        }
        if self.stage >= Board {
            v.push("Дизель выдержит 17 А. Линия архива должна быть включена.")
        }
        if self.stage >= FindNote {
            v.push("Слышит бег. В темноте пройду мимо на корточках.")
        }
        if self.stage >= Pipes {
            v.push("Клапаны — солнце, море, кровь. Их номера открывают сейф.")
        }
        if self.stage >= Alarm {
            v.push("Отключение сирены — повторить четыре сигнала в обратном порядке.")
        }
        v
    }
    pub fn interact(&mut self, id: Spot) -> Page {
        match id{
 S::Alice=>match self.stage{
 Meet=>Talk(vec![(A,"Макс! Ты весь мокрый. Чай ещё горячий. Я уже думала, что ты передумал."),(M,"И пропустить прогулку до твоего дома под одним зонтом?"),(A,"Слушай, а ты кому-нибудь говорил, что придёшь?"),(M,"Нет. А что?"),(A,"Минуту назад в кассу просунули твой билет. С той стороны, где сейчас стоишь ты."),(A,"Я подняла глаза… в фойе пусто. Только стекло запотело. Изнутри.")],1),
 Warn=>{self.stage=Archive;Talk(vec![(A,"Тише. Дай руку. Здесь он тебя не тронет."),(M,"Ты его видела? Он открывает рот, а голос идёт из динамиков."),(A,"За неделю до закрытия пропал мой брат Лёша. Он работал в комнате звукозаписи. Вчера я услышала его по внутренней связи."),(M,"Ты поэтому осталась на ночную смену?"),(A,"Поэтому осталась. А тебя я позвала, потому что очень хотела увидеть."),(A,"Возьми ключи. Сперва загляни в архив. Если станет страшно, возвращайся. Я свет не выключу.")],0)},
 Home=>Talk(vec![(M,"Нашёл. Только дослушай до конца."),(N,"Алиса, открой мне. Я промок."),(A,"Этот голос… Я бы открыла. Макс, это же ты."),(M,"В сентябре я ещё жил в общежитии. Мы познакомились только в октябре."),(A,if self.photo{"Смотри на наше фото. Ты помнишь, что я сказала тебе перед вспышкой?"}else{"Скажи что-нибудь, чего он не мог слышать через микрофон."})],2),
 Finish=>Talk(vec![(A,if self.ending==1{"Подожди, я возьму зонт. Давай сегодня длинной дорогой?"}else{"Я забрала кассету. Завтра отнесём её следователю вместе."}),(M,"А свет?"),(A,"Пусть горит.")],0),
 _ if self.stage>=Archive=>Talk(vec![(A,"Садись. Мне легче, когда я слышу, как ты дышишь."),(M,"Тут так тихо. Сколько я могу здесь пробыть?"),(A,"Сколько захочешь. Нажми красную кнопку на машинке, если надо будет его отвлечь. А сам иди в обход.")],0),
 _=>Talk(vec![(A,"Здесь всегда так тепло от лампы. Иногда хочется остаться до утра."),(A,"У дверей есть фотокабина. Давай сделаем снимок, пока ещё работает?")],0)},
 S::Tea=>{self.tea=true;Talk(vec![(M,"Ты запомнила, что я пью без сахара?"),(A,"Ты удивишься, сколько я всего запомнила."),(M,"На твоей чашке след помады."),(A,"Макс… это твоя чашка.")],0)},
 S::Desk=>{self.log=true;Note("На полях тетради","«Купить лимон. Забрать из проявки фото Лёши. Спросить Макса, что он делает в субботу». Последняя строчка зачёркнута. Под ней ещё пять точно таких же.")},
 S::Radio if !self.radio=>Puzzle(Device::Radio),
 S::Radio=>Talk(vec![(A,"Слышишь? Эту песню папа ставил по воскресеньям, когда мы ещё жили у моря."),(M,"Покажешь мне как-нибудь, где это?"),(A,"В субботу. После пяти.")],0),
 S::Photo if self.photo=>Photograph,
 S::Photo if self.stage==Meet=>Note("Четыре кадра","Алиса оставила в щели две монеты. Лучше сначала поздороваться."),
 S::Photo=>Talk(vec![(A,"Подвинься чуть ближе, а то не влезем. Ещё чуть-чуть."),(M,"Алис, на лавочке ещё полметра."),(A,"Ну вот. Обязательно было замечать?")],3),
 S::Call if self.stage==Phone=>{self.stage=Key;Talk(vec![(N,"Из восьмого ряда плохо видно. Попросите женщину впереди сесть."),(M,"Кто говорит? Зал закрыт."),(N,"Она стоит у кассы. Смотрит на вас."),(A,"Макс… у этого телефона с утра выдернут провод. Ключ от зала в гардеробе.")],0)},
 S::Call=>Note("Внутренняя линия","В трубке тихо шуршит дождь. Чёрный провод обрывается в десяти сантиметрах от розетки."),
 S::Coat if self.stage==Key=>{self.stage=First;Note("Номерок 08","Под тяжёлым чужим пальто лежал ключ от третьего зала. Пальто мокрое, а пол под ним совершенно сухой. На подкладке пришита бирка «БИЛЕТЁР».")},
 S::Coat=>Note("Гардероб","Одно чёрное пальто. Остальные крючки пусты."),
 S::Street if self.stage==Finish=>Page::End,
 S::Street=>Note("Дождь","Я обещал Алисе проводить её до дома. Без неё не уйду."),
 S::Door if self.stage<First=>Note("Зал закрыт","У Алисы должен быть ключ."),
 S::Door=>Play,
 S::Booth if self.stage>=Archive && self.stage<Home=>{self.move_to(40.,0.,0.);Play},
 S::Booth=>Note("Только для персонала","Служебную дверь открывают ключом от кассы."),
 S::Return=>{self.move_to(5.61,3.5,-1.27);if self.stage==Escape{self.stage=Home}Play},
 S::S8=>{if self.stage==First{self.stage=Seats}Note("Луна   /   6","В конверте обрывок билета с луной и цифрой 6. На обороте две пары чисел — 5 / 7 и 2 / 14. Внутри ещё лежит молочный зуб.")},
 S::S7|S::S14 if self.stage<Seats=>Note("Конверт","Сургучная печать. Сначала надо проверить место из моего билета."),
 S::S7|S::S14=>{self.seats|=if id==S::S7{1}else{2};if self.seats==3&&self.stage==Seats{self.stage=Case}
 if id==S::S7 {Note("Ключ   /   1","На обороте «2 / 14». Пока я читал, за моей спиной скрипнуло кресло. Кто-то тихонько втянул носом воздух.")}
 else{Note("Глаз   /   9","Край билета ещё тёплый. Надорванная афиша на правой стене — те же рисунки, что на билетах.")}},
 S::Poster=>{self.poster=true;Note("Тройной сеанс","Сверху вниз на афише идут три картины. «Открытый глаз». «Луна за окном». «Ключ от его комнаты». Внизу наклеена фотография кофра с тремя колёсиками.")},
 S::Box if self.stage==Case=>Puzzle(Device::Case),
 S::Box=>Note("Кофр","На крышке три прорези для контрольных билетов. К каждой липнет бумажная пыль."),
 S::Switch if self.stage==Power=>Puzzle(Device::Switch),
 S::Switch=>Note("Сеть","Автомат кинозала связан с замком кофра. На крышке надпись «Дождаться катушки»."),
 S::Micro if self.stage==Mic=>Puzzle(Device::Mic),
 S::Micro=>Note("Микрофон","Из сетки пахнет табаком. Кто-то совсем недавно дышал в него."),
 S::Lens if self.stage==Show=>Puzzle(Device::Projector),
 S::Lens=>Note("КПТ-3","Пахнет перегретой изоляцией. На объективе три глубокие царапины."),
 S::Ledger=>{if self.stage==Archive{self.stage=Board}Note("Журнал смен   /   14 сентября","«Дизель держит ровно 17 ампер. Не отключай линию архива, там под замком люди». Ниже рукой Лёши дописано «Машинки в коридорах гремят громче шагов. Включи одну и обойди его».")},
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
 _=>Note("Служебная отметка","Сейчас здесь больше ничего не сделать. Я записал следующую задачу в блокнот.")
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
                Note("Катушка без названия","В кофре один рулон и записка «Подключить питание у левой стены. Настроить микрофон. Вернуться к проектору». За занавесом кто-то уронил что-то тяжёлое.")
            }
            D::Switch => {
                self.stage = Mic;
                Note("Сцена подключена","Свет ударил в пустой зал. Одно из кресел всё ещё медленно складывается. На сцене включился микрофон.")
            }
            D::Mic => {
                self.stage = Show;
                Talk(
                    vec![
                        (M, "Раз, два… Проверка."),
                        (N, "Три."),
                        (M, "Кто здесь?"),
                        (N, "Покажи, как я выгляжу."),
                    ],
                    0,
                )
            }
            D::Projector => {
                self.stage = Warn;
                Talk(
                    vec![
                        (N, "Тише. Идут титры."),
                        (M, "На экране моё имя. Откуда ты его знаешь?"),
                        (N, "А теперь обернись."),
                    ],
                    0,
                )
            }
            D::Fuse => {
                self.stage = Motor;
                Note("Питание подано","Щиток загудел. Теперь можно запустить сам дизель. Инструкцию приклеили к стартеру.")
            }
            D::Engine => {
                self.stage = Tape;
                Note("В темноте","За стеной волочится что-то тяжёлое. Билетёр слышит бег и идёт на свет. Ctrl — красться. F — погасить фонарь. У шкафа нажми E, чтобы спрятаться. Машинки с красной кнопкой отвлекут его.")
            }
            D::Tape => {
                self.stage = FindNote;
                Talk(vec![("Лёша","Аля, если папа спросит, скажи, что я вышел на минуту. Ему вредно волноваться."),("Лёша","В конце тоннеля, на стене за решёткой, я оставил письмо. Там написано, как достать оригинал."),(N,"Аля, если папа спросит…")],0)
            }
            D::Pressure => {
                self.stage = Safe;
                Note("Ноль атмосфер","Щёлкнул замок в соседней комнате. На стене над цветными трубами висят номера. Порядок тот же, что при сбросе давления.")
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
