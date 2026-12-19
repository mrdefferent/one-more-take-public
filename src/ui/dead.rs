use super::*;
use Page::*;
impl Game {
    pub(super) fn dead_page(&mut self, u: &Ui) {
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
            if let Some(r) = self.before_test_run() {
                self.begin(r);
                return;
            }
            let mut r = self.slots[0].clone().unwrap_or_else(|| self.run.clone());
            r.kit.hp = r.kit.hp.max(65);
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
}
