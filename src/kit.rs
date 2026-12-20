use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Kit {
    pub hp: u8,
    pub cloth: bool,
    pub spirits: bool,
    pub dressed: bool,
    pub used: bool,
    pub trail: u8,
    pub double_seen: bool,
}
impl Default for Kit {
    fn default() -> Self {
        Self {
            hp: 100,
            cloth: false,
            spirits: false,
            dressed: false,
            used: false,
            trail: 0,
            double_seen: false,
        }
    }
}
impl Kit {
    pub fn combine(&mut self, a: usize, b: usize) -> bool {
        if matches!((a, b), (6, 7) | (7, 6)) && self.cloth && self.spirits && !self.dressed {
            self.dressed = true;
            true
        } else {
            false
        }
    }
    pub fn equip(&mut self, id: usize) -> bool {
        match id {
            4 => {}
            6 if self.dressed && !self.used && self.hp < 100 => {
                self.hp = self.hp.saturating_add(60).min(100);
                self.used = true;
            }
            _ => return false,
        }
        true
    }
}
#[test]
fn dressing_and_empty_slot() {
    let mut k = Kit {
        cloth: true,
        spirits: true,
        hp: 25,
        ..Default::default()
    };
    assert!(k.combine(7, 6));
    assert!(k.equip(6));
    assert_eq!(k.hp, 85);
    assert!(!k.equip(6));
    assert!(!k.equip(5));
    assert!(k.equip(4));
}
