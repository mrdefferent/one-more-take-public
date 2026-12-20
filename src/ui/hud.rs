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
        if self.blackout > 0. {
            u.shade((self.blackout * 1.8).min(1.));
        }
        let r = &self.run;
        if self.nook.is_some() {
            u.rect(436., 660., 408., 40., 0x09060a, 0.62);
            u.center(640., 666., "В шкафу     /     E    Выйти", 22., GOLD);
            return;
        }
        if r.zone() == 3 {
            let status = if r.kit.heavy {
                format!(
                    "2   РПГ-7     × {}    {}",
                    r.kit.rockets,
                    if !r.kit.loaded && r.kit.rockets > 0 {
                        "R  зарядить"
                    } else {
                        ""
                    }
                )
            } else if self.events.trigger.pull > 0. {
                format!("Натяжение    {:.0}%", self.events.trigger.pull * 100.)
            } else {
                "1   ПУПУЕ    /   зажми ЛКМ".to_string()
            };
            u.rect(30., 639., 275., 59., 0x09060a, 0.69);
            u.txt(
                43.,
                646.,
                &format!("{}   ·   {}", r.kit.hp, status),
                19.,
                CREAM,
            );
            u.rect(43., 680., 2.45 * r.kit.hp as f32, 4., 0xc05038, 1.);
            u.rect(
                43.,
                688.,
                245. * if self.events.trigger.pull > 0. {
                    self.events.trigger.pull
                } else {
                    (1. - r.charge / crate::game::RELOAD).clamp(0., 1.)
                },
                2.,
                GOLD,
                1.,
            );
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
        if self.bag > 0. {
            for (i, (name, _)) in r.inventory().iter().enumerate() {
                let x = 52. + i as f32 * 147.;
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
