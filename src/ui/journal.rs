use super::*;
impl Game {
    pub(super) fn journal(&mut self, u: &Ui) {
        u.panel(91., 51., 1098., 620.);
        u.txt(143., 92., "Записи Максима", 40., GOLD);
        u.rect(145., 148., 490., 1., GOLD, 0.4);
        u.wrap(145., 171., 510., self.run.job().0, 21., CREAM);
        for (i, text) in self.run.clues().iter().rev().take(6).enumerate() {
            let y = 246. + i as f32 * 36.;
            u.rect(145., y + 8., 4., 4., GOLD, 0.75);
            let mut size = 18.;
            while size > 12. && u.width(text, size) > 485. {
                size -= 0.5;
            }
            u.txt(161., y, text, size, GOLD)
        }
        if u.btn(
            145.,
            470.,
            233.,
            42.,
            if self.show_hint {
                "Скрыть подсказку"
            } else {
                "Нужна подсказка"
            },
        ) {
            self.show_hint = !self.show_hint;
            self.audio.fx("paper");
        }
        if self.show_hint {
            u.wrap(145., 526., 494., self.run.job().1, 16., CREAM);
        }
        if self.run.stage >= Stage::Board {
            u.center(912., 102., "СХЕМА ИЗ ЖУРНАЛА СМЕН", 21., GOLD);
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
            u.center(909., 155., "Тоннель", 18., CREAM);
            u.center(910., 550., "Вход из фойе", 19., GOLD);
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
                ("Ctrl", "Красться"),
                ("Shift", "Бег"),
                ("Esc", "Пауза"),
            ]
            .iter()
            .enumerate()
            {
                let y = 120. + i as f32 * 41.;
                u.txt(750., y, key, 21., GOLD);
                u.txt(884., y, act, 21., CREAM)
            }
        }
    }
}
