use super::*;
impl Game {
    pub(super) fn puzzle_page(&mut self, u: &Ui, d: Device, dt: f32) {
        u.shade(0.68);
        u.panel(238., 95., 804., 548.);
        let (done, fx) = self.puzzle.show(u, d, &self.run, dt);
        if !fx.is_empty() {
            self.audio.fx(fx)
        }
        if done {
            let stage = self.run.stage;
            let p = self.run.solve(d);
            self.follow(stage, p);
            if stage == self.run.stage {
                self.save(0)
            }
        } else if u.btn(481., 576., 318., 43., "Отойти") {
            self.page = Page::Play
        }
    }
}
