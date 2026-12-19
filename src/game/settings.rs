use super::*;
impl Game {
    pub(super) fn load_settings() -> Settings {
        let prefs: Settings = read("preferences.json").unwrap_or_default();
        if prefs.fullscreen {
            set_fullscreen(true)
        }
        prefs
    }
    pub fn cycle_quality(&mut self) {
        self.prefs.quality = (self.prefs.quality + 1) % 3;
    }
    /// F4: film look on -> off -> side-by-side comparison -> on.
    pub fn cycle_look(&mut self) {
        self.look = match self.look {
            1 => 0,
            0 => 2,
            _ => 1,
        };
        self.toast = (
            match self.look {
                0 => "Цветокоррекция: выкл",
                2 => "Сравнение: слева без фильтра, справа с ним",
                _ => "Цветокоррекция: вкл",
            },
            2.2,
        )
    }
    pub fn close_settings(&mut self, main: bool) {
        if !write("preferences.json", &self.prefs) {
            self.toast = ("Не удалось сохранить настройки", 3.)
        }
        self.page = if main { Page::Title } else { Page::Pause }
    }
}

#[test]
fn legacy_preferences_keep_controls_and_default_new_fields() {
    let old: Settings = serde_json::from_str(
        r#"{"volumes":[0.1,0.2,0.3,0.4],"sensitivity":0.33,"fullscreen":true,"reduced":true}"#,
    )
    .unwrap();
    let defaults = Settings::default();
    assert_eq!(
        (old.quality, old.brightness, old.film),
        (defaults.quality, defaults.brightness, defaults.film)
    );
    assert!(old.fullscreen && old.reduced);
    assert_eq!(old.sensitivity, 0.33);
    assert_eq!(old.volumes, [0.1, 0.2, 0.3, 0.4]);
}
