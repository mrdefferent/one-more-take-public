use super::*;
use crate::TITLE;
use Page::*;
impl Game {
    pub(super) fn title_page(&mut self, u: &Ui) {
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
        u.txt(
            1060.,
            665.,
            concat!("ВЕРСИЯ   ", env!("CARGO_PKG_VERSION")),
            16.,
            FADE,
        );
    }
}
