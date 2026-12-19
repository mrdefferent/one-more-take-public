use super::*;
// Radians of head movement allowed by the locker slit.
const MAX_TURN: f32 = 0.62;
impl Game {
    pub(super) fn enter_hide(&mut self, pos: Vec3) {
        let nook = nook(pos);
        self.nook = Some(nook);
        self.run.lamp = false;
        self.run.yaw = nook.1;
        self.run.pitch = 0.;
        self.audio.fx("locker_close")
    }
    pub(super) fn leave_hide(&mut self) {
        self.nook = None;
        self.audio.fx("locker_open");
        self.hint = 0.
    }
    pub(super) fn limit_head(&mut self) {
        if let Some((_, out)) = self.nook {
            // Inside the cabinet the head can only turn a little.
            self.run.yaw = out + (self.run.yaw - out).clamp(-MAX_TURN, MAX_TURN);
            self.run.pitch = self.run.pitch.clamp(-0.3, 0.24)
        }
    }
}
/// Camera placement inside a cabinet: eye position and the yaw that faces its doors.
/// Cabinet centre line and door side mirror `backrooms::lockers`.
pub fn nook(spot: Vec3) -> (Vec3, f32) {
    // Both banks back onto the north wall. The room is towards negative Z.
    let cz = if spot.z > 0. { 1.53 } else { -20.45 };
    (vec3(spot.x, 1.78, cz - 0.10), 0.)
}
#[cfg(test)]
mod nook_tests {
    use super::*;

    #[test]
    fn camera_sits_inside_every_cabinet_and_faces_its_doors() {
        let mut seen = 0;
        for Point(id, pos, _) in POINTS.iter().copied() {
            if id != Spot::Hide {
                continue;
            }
            seen += 1;
            let (cam, yaw) = nook(pos);
            let (cz, side) = if pos.z > 0. {
                (1.53_f32, -1.0_f32)
            } else {
                (-20.45, -1.0)
            };
            // Between the back panel and the inner face of the door, inside one compartment.
            let depth = (cam.z - cz) * side;
            assert!(depth > -0.29 && depth < 0.30, "depth {depth}");
            assert!((cam.x - pos.x).abs() < 0.25);
            assert!(
                cam.y > 1.6 && cam.y < 1.9,
                "eye must line up with the slits"
            );
            // Looking along the view direction must go out through the doors.
            let look = view::direction(yaw, 0.);
            assert!(look.z * side > 0.99, "yaw {yaw} faces {look}");
        }
        assert_eq!(seen, 4);
    }
}
