//! Only the projected image has a second spectator. Watch time advances
//! during live play, never while reading, in the foyer, or in the pause menu.
use crate::{scene::Builder, story::Run};
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;

pub const SCREEN: Vec3 = vec3(3.75, 3.17, -25.48);
const RISE: f32 = 2.0;
const SPLICE: f32 = 4.7;
const END: f32 = 7.2;

#[derive(Clone, Copy, Default)]
pub struct Exposure {
    pub watched: f32,
    pub age: f32,
    pub cut: bool,
    pub stride: f32,
    pub folds: [f32; 3],
}

impl Exposure {
    pub fn tick(&mut self, eye: Vec3, dir: Vec3, dt: f32) -> Option<&'static str> {
        let centered = (SCREEN - eye).normalize_or_zero().dot(dir) > 0.893;
        self.age += dt;
        let old = self.watched;
        if centered || (self.cut && self.watched >= SPLICE + 0.50) {
            self.watched += dt;
        }
        // Splice two shots on a glance away. A player who never turns
        // still sees the same cut. There is no forced camera movement.
        if !self.cut && (self.watched >= SPLICE || (!centered && self.watched >= RISE + 0.8)) {
            self.watched = SPLICE;
            self.cut = true;
            return Some("punch");
        }
        if old < RISE && self.watched >= RISE {
            return Some("fold_left");
        }
        if old < SPLICE + 0.42 && self.watched >= SPLICE + 0.42 {
            return Some("behind");
        }
        if old < END && self.watched >= END {
            return Some("cut");
        }
        None
    }
    pub fn fade(self) -> f32 {
        smooth(self.age * 1.2) * (1. - smooth((self.watched - END + 0.26) * 4.))
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub struct Reel {
    target: RenderTarget,
    screen: Mesh,
    stock: Material,
}
impl Reel {
    pub fn new() -> Self {
        let target = render_target_ex(
            472,
            200,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        target.texture.set_filter(FilterMode::Nearest);
        let screen = Mesh {
            vertices: [(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
                .map(|(u, v)| {
                    Vertex::new2(
                        SCREEN + vec3((u - 0.5) * 11.76, (v - 0.5) * 4.98, 0.),
                        vec2(u, v),
                        WHITE,
                    )
                })
                .into(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: Some(target.texture.clone()),
        };
        let stock=load_material(ShaderSource::Glsl{
            vertex:r#"#version 100
            attribute vec3 position;
            attribute vec2 texcoord;
            uniform mat4 Model, Projection;
            varying mediump vec2 uv;
            void main() { uv=texcoord; gl_Position=Projection*Model*vec4(position,1.0); }"#,
            fragment:r#"#version 100
            precision highp float;
            varying vec2 uv;
            uniform vec4 Reel;
            uniform sampler2D Texture;
            float noise(vec2 p) {return fract(52.982*fract(dot(p,vec2(.06711056,.00583715))));}
            void main(){
                float frame=floor(Reel.x*16.);
                vec2 p=uv;
                p.y+=.004*(noise(vec2(4.,frame))-.5)*Reel.z;
                vec3 rgb=texture2D(Texture,p).rgb;
                float light=dot(rgb,vec3(.38,.46,.16));
                float halo=clamp(1.09-1.46*dot(uv-.5,uv-.5),.0,1.);
                float grit=noise(floor(p*vec2(472.,200.))+frame);
                float scratch=step(.994,noise(vec2(floor(p.x*472.),floor(frame*.14))));
                float grey=smoothstep(.02,.42,light)*.62+.045+.21*light;
                grey+=.115*(grit-.5)+.135*scratch;
                grey*=halo*(1.-.045*noise(vec2(frame,3.)));
                gl_FragColor=vec4(mix(vec3(.022,.028,.032),clamp(grey,.018,1.)*vec3(.85,.93,.93),Reel.y),1.);
            }"#},
            MaterialParams{pipeline_params:PipelineParams{depth_write:true,depth_test:Comparison::LessOrEqual,..Default::default()},
            uniforms:vec![UniformDesc::new("Reel",UniformType::Float4)],..Default::default()}).unwrap();
        Self {
            screen,
            target,
            stock,
        }
    }
    /// The reverse angle shows the stage-facing side of the last row.
    /// A slight pan keeps both the visitor and seat eight in frame.
    pub fn expose(&self, r: &Run, eye: Vec3, film: Exposure, hall: &[Mesh]) {
        let z = eye.z.min(-9.8) - 6.35;
        let x = (eye.x * 0.53 + 5.36 * 0.47).clamp(0.2, 8.2);
        let camera = Camera3D {
            position: vec3(x, 2.82, z.max(-25.)),
            target: vec3(x, 1.23, eye.z.min(-9.8)),
            aspect: Some(2.36),
            // Widen the lens when the player crosses to a side aisle.
            fovy: 0.54 + ((eye.x - 3.75).abs() - 4.).max(0.) * 0.043,
            z_near: 0.05,
            z_far: 40.,
            render_target: Some(self.target.clone()),
            ..Default::default()
        };
        set_camera(&camera);
        clear_background(Color::from_hex(0x969083));
        // The stock sees unlit geometry; no screen mesh in its own source.
        for m in hall {
            draw_mesh(m)
        }
        let mut b = Builder::default();
        let crouch = ((1.62 - eye.y) / 0.58).clamp(0., 1.);
        let base = vec3(eye.x, 0., eye.z);
        player(&mut b, base, r.yaw, crouch, film.stride, r.lamp);
        if film.cut {
            // Only on the negative, in the gap over his shoulder.
            let shift = (eye.x - 3.75).signum();
            viewer(
                &mut b,
                base + vec3(if shift > 0. { -0.37 } else { 0.37 }, 0., 0.42),
                1.,
                film.watched - SPLICE,
            );
        } else {
            viewer(
                &mut b,
                vec3(5.36, 0., -10.78),
                smooth((film.watched - RISE - 0.22) / 1.65),
                0.,
            );
        }
        for m in b.finish(1.) {
            draw_mesh(&m)
        }
    }
    pub fn project(&self, film: Exposure, reduced: bool) {
        self.stock.set_uniform(
            "Reel",
            vec4(
                if reduced { 0. } else { film.age },
                film.fade(),
                if reduced { 0. } else { 1. },
                0.,
            ),
        );
        gl_use_material(&self.stock);
        draw_mesh(&self.screen);
        gl_use_default_material();
    }
}

fn player(b: &mut Builder, base: Vec3, yaw: f32, crouch: f32, step: f32, lamp: bool) {
    let rot = Quat::from_rotation_y(-yaw);
    let local = |x, y, z| base + rot * vec3(x, y, z);
    let mut line = |p: Vec3, q: Vec3, w, c| b.rail(p.x, p.y, p.z, q.x, q.y, q.z, w, c);
    let walk = step.sin() * (1. - crouch);
    let hip = 0.88 - 0.51 * crouch;
    let shoulders = hip + 0.56;
    let lean = -0.18 * crouch;
    let coat = 0x262225;
    line(
        local(0., hip - 0.08, 0.),
        local(0., shoulders, lean),
        0.18,
        coat,
    );
    line(
        local(-0.16, shoulders, lean),
        local(0.16, shoulders, lean),
        0.11,
        coat,
    );
    for s in [-1., 1.] {
        let knee = local(0.106 * s, 0.46, -0.27 * crouch + s * walk * 0.156);
        let foot = local(0.117 * s, 0.086, 0.095 + s * walk * 0.29);
        line(local(s * 0.10, hip, 0.), knee, 0.089, 0x181616);
        line(knee, foot, 0.075, 0x161516);
        line(foot, foot + rot * vec3(0., -0.03, -0.169), 0.062, 0x101015);
        let elbow = local(s * 0.224, shoulders - 0.273, lean - 0.067 * s * walk);
        let up = lamp && s > 0.;
        let hand = local(
            0.231 * s,
            shoulders - if up { 0.1 } else { 0.53 },
            lean - if up { 0.43 } else { 0.14 + 0.19 * s * walk },
        );
        line(local(s * 0.186, shoulders, lean), elbow, 0.078, coat);
        line(elbow, hand, 0.067, coat);
        line(
            hand,
            hand + rot * vec3(0., -0.05, -0.06),
            0.043,
            if up { 0xffffdc } else { 0xc99778 },
        );
    }
    let chin = local(0., shoulders + 0.09, lean - 0.037);
    line(chin, chin + Vec3::Y * 0.19, 0.103, 0xc28c71);
    line(
        chin + Vec3::Y * 0.131,
        chin + Vec3::Y * 0.243,
        0.122,
        0x2b2021,
    );
    line(
        local(0., shoulders + 0.121, lean + 0.024),
        local(0., shoulders + 0.266, lean + 0.024),
        0.101,
        0x271f20,
    );
}

fn viewer(b: &mut Builder, p: Vec3, standing: f32, bend: f32) {
    let h = 1.19 + standing * 0.78;
    let head = p + vec3(-0.112 - 0.178 * smooth(bend), h + 0.21, -0.177);
    let c = 0x090809;
    let mut line = |p: Vec3, q: Vec3, w| b.rail(p.x, p.y, p.z, q.x, q.y, q.z, w, c);
    let chest = p + vec3(0., h, -0.085);
    line(chest, p + vec3(0., 0.54, -0.01), 0.194);
    line(chest, head, 0.08);
    line(head - Vec3::Y * 0.013, head + Vec3::Y * 0.212, 0.13);
    line(head + Vec3::Y * 0.193, head + Vec3::Y * 0.252, 0.097);
    for s in [-1., 1.] {
        let shoulder = chest + vec3(0.225 * s, -0.047 * s, 0.);
        let elbow = shoulder + vec3(0.07 * s, -0.449, -0.132);
        line(chest, shoulder, 0.111);
        line(shoulder, elbow, 0.086);
        line(
            elbow,
            elbow + vec3(-s * 0.11, -0.52 * standing, -0.25),
            0.051,
        );
        line(
            p + vec3(0.106 * s, 0.59, 0.),
            p + vec3(0.123 * s, 0., -0.159),
            0.087,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn film_waits_for_gaze_and_splices_once() {
        let mut film = Exposure::default();
        let p = vec3(2.3, 1.6, -7.7);
        let look = (SCREEN - p).normalize();
        for _ in 0..1000 {
            assert!(film.tick(p, -look, 0.05).is_none());
        }
        assert_eq!(film.watched, 0.);
        let play = |film: &mut Exposure, dir: Vec3, n: usize| {
            (0..n)
                .filter_map(|_| film.tick(p, dir, 0.05))
                .collect::<Vec<_>>()
        };
        assert_eq!(play(&mut film, look, 66), ["fold_left"]);
        assert_eq!(play(&mut film, -look, 1), ["punch"]);
        assert!(play(&mut film, -look, 100).is_empty());
        assert_eq!(play(&mut film, look, 51), ["behind", "cut"]);
    }
    #[test]
    fn watching_without_turning_also_advances() {
        let mut film = Exposure::default();
        let p = vec3(3.75, 1.62, -8.12);
        let events = (0..180)
            .filter_map(|_| film.tick(p, -Vec3::Z, 0.05))
            .take(4)
            .collect::<Vec<_>>();
        assert_eq!(events, ["fold_left", "punch", "behind", "cut"]);
    }
}
