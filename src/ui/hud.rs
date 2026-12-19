use super::*;
impl Game {
    /// The hands are part of the 3D pose. Only fade the image here.
    pub(super) fn draw_grab(g: crate::game::Grab) {
        let a = g.dark();
        if a > 0. {
            draw_rectangle(
                0.,
                0.,
                screen_width(),
                screen_height(),
                Color::new(0., 0., 0., a),
            )
        }
    }
    pub(super) fn hud(&self, u: &Ui) {
        let r = &self.run;
        if self.nook.is_some() {
            u.rect(436., 660., 408., 40., 0x09060a, 0.62);
            u.center(640., 666., "В шкафу     /     E    Выйти", 22., GOLD);
            return;
        }
        if r.zone() == 3 {
            let k = u.scale;
            let y = 589. + r.charge * 13.;
            draw_texture_ex(
                &u.flash,
                u.o.x + 1001. * k,
                u.o.y + y * k,
                Color::from_hex(0xaba9a6),
                DrawTextureParams {
                    dest_size: Some(vec2(284., 167.) * k),
                    ..Default::default()
                },
            );
            let c = if r.charge > 0. { 0xa74e32 } else { 0x89bb8a };
            u.rect(
                1101.,
                628. + r.charge * 13.,
                49. * (1. - r.charge / crate::game::RELOAD).clamp(0., 1.),
                4.,
                c,
                1.,
            );
            u.txt(1037., 664., "ЛКМ   /   Вспышка", 18., CREAM);
            if self.events.jolt > 0. && !self.prefs.reduced {
                let a = (self.events.jolt * 5.).min(1.);
                let w = screen_height() * (1.2 - self.events.jolt);
                draw_texture_ex(
                    &u.negative,
                    screen_width() * 0.5 - w * 0.5,
                    -w * 0.21,
                    Color::new(1., 1., 1., a),
                    DrawTextureParams {
                        dest_size: Some(vec2(w, w * 1.945)),
                        rotation: -0.19,
                        ..Default::default()
                    },
                );
            }
        }
        if self.hint > 0. {
            let s = if r.stage == Stage::Meet {
                "W A S D   Ходьба      E   Действие      J   Блокнот      Tab   Вещи"
            } else if r.zone() == 3 {
                "F   Фонарь      Ctrl   Красться      Shift   Бег      J   Блокнот"
            } else {
                "J   Блокнот      F   Фонарь"
            };
            u.rect(324., 657., 632., 42., 0x0c0609, 0.72);
            u.center(640., 663., s, 20., CREAM)
        }
        if let Some(Point(id, _, label)) = self.target {
            let name = match id {
                Spot::S8 if r.stage == Stage::Stub => "Корешок",
                Spot::S7 | Spot::S8 | Spot::S14 => "Осмотреть",
                Spot::Wall => "Решётка",
                _ => label,
            };
            let span = u.width(name, 23.) + 93.;
            u.rect(640. - span * 0.5, 405., span, 48., 0x120d0f, 0.9);
            u.rect(651. - span * 0.5, 413., 32., 32., GOLD, 1.);
            u.center(667. - span * 0.5, 417., "E", 21., 0x281415);
            u.txt(695. - span * 0.5, 416., name, 23., CREAM);
        }
        draw_circle(
            screen_width() * 0.5,
            screen_height() * 0.5,
            u.scale * if self.target.is_some() { 2.5 } else { 1.4 },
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
}
