use super::*;
fn toggle(u: &Ui, y: f32, name: &str, value: &mut bool) -> bool {
    let state = if *value { "Вкл" } else { "Выкл" };
    let clicked = u.btn(403., y, 474., 42., &format!("{name}   /   {state}"));
    if clicked {
        *value = !*value
    }
    clicked
}

impl Game {
    pub(super) fn settings_page(&mut self, u: &Ui, main: bool) {
        u.shade(0.69);
        u.panel(341., 61., 598., 598.);
        u.center(640., 94., "Настройки", 44., CREAM);
        for (i, name) in ["Общая громкость", "Музыка", "Звуки", "Голоса"]
            .iter()
            .enumerate()
        {
            u.slider(165. + i as f32 * 43., name, &mut self.prefs.volumes[i]);
        }
        u.slider(337., "Чувствительность", &mut self.prefs.sensitivity);
        u.slider(380., "Яркость", &mut self.prefs.brightness);

        if toggle(u, 418., "Полный экран", &mut self.prefs.fullscreen) {
            set_fullscreen(self.prefs.fullscreen)
        }
        toggle(u, 464., "Меньше вспышек и качания", &mut self.prefs.reduced);
        if toggle(u, 510., "Киноплёнка 35 мм", &mut self.prefs.film) {
            self.look = self.prefs.film as u8
        }
        if u.btn(
            403.,
            556.,
            474.,
            42.,
            [
                "Качество   /   Низкое",
                "Качество   /   Среднее",
                "Качество   /   Высокое",
            ][self.prefs.quality.min(2) as usize],
        ) {
            self.cycle_quality()
        }
        if u.btn(403., 612., 474., 47., "Назад") {
            self.close_settings(main)
        }
    }
}
