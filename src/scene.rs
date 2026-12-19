//! Offline-style vertex light baking, low-resolution sign painter and scene batches.
#![allow(clippy::too_many_arguments)]
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub min: Vec2,
    pub max: Vec2,
}
impl Block {
    pub fn hit(self, p: Vec2, r: f32) -> bool {
        p.distance_squared(p.clamp(self.min, self.max)) < r * r
    }
    pub fn cuts(self, p: Vec2, q: Vec2) -> bool {
        let delta = q - p;
        let d = vec2(
            if delta.x.abs() < 1e-6 { 1e-6 } else { delta.x },
            if delta.y.abs() < 1e-6 { 1e-6 } else { delta.y },
        );
        let a = (self.min - p) / d;
        let b = (self.max - p) / d;
        a.min(b).max_element().max(0.) <= a.max(b).min_element().min(1.)
    }
}
struct Label {
    pos: Vec3,
    width: f32,
    height: f32,
    yaw: f32,
    text: String,
    fg: u32,
    bg: u32,
}
#[derive(Default)]
pub struct Builder {
    pub blocks: Vec<Block>,
    meshes: Vec<Mesh>,
    lights: Vec<(Vec3, f32, Vec3)>,
    labels: Vec<Label>,
    emissive: bool,
}
fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
fn rgba(v: Vec3) -> Color {
    Color::new(v.x, v.y, v.z, 1.)
}
fn mesh() -> Mesh {
    Mesh {
        vertices: vec![],
        indices: vec![],
        texture: None,
    }
}
fn index_quad(m: &mut Mesh) {
    let i = m.vertices.len() as u16;
    m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
impl Builder {
    pub fn block(&mut self, x: f32, z: f32, w: f32, d: f32) {
        let center = vec2(x, z);
        let ext = 0.5 * vec2(w, d);
        self.blocks.push(Block {
            min: center - ext,
            max: center + ext,
        })
    }
    pub fn light(&mut self, x: f32, y: f32, z: f32, r: f32, c: u32, power: f32) {
        self.lights.push((vec3(x, y, z), r, rgb(c) * power))
    }
    pub fn sign(
        &mut self,
        x: f32,
        y: f32,
        z: f32,
        width: f32,
        height: f32,
        yaw: f32,
        text: &str,
        fg: u32,
        bg: u32,
    ) {
        self.labels.push(Label {
            pos: vec3(x, y, z),
            width,
            height,
            yaw,
            text: text.into(),
            fg,
            bg,
        });
    }
    pub fn rug(&mut self, x: f32, z: f32, w: f32, d: f32, c: u32) {
        self.box3(x, 0.009, z, w, 0.012, d, c)
    }
    pub fn wall(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        self.box3(x, y, z, w, h, d, c);
        self.block(x, z, w, d)
    }
    pub fn glow(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        self.emissive = true;
        self.box3(x, y, z, w, h, d, c);
        self.emissive = false
    }
    fn quad(&mut self, p: [Vec3; 4], c: u32, shade: f32) {
        if self.meshes.last().is_none_or(|m| m.vertices.len() >= 9600) {
            self.meshes.push(mesh())
        }
        let m = self.meshes.last_mut().unwrap();
        index_quad(m);
        let color = rgba(rgb(c) * shade);
        for pos in p {
            let mut v = Vertex::new2(pos, Vec2::ZERO, color);
            v.normal.w = self.emissive as u8 as f32;
            m.vertices.push(v);
        }
    }
    fn panel(&mut self, p: Vec3, a: Vec3, b: Vec3, c: u32, shade: f32) {
        let n = (a.length() / 1.12).ceil().max(1.) as i32;
        let m = (b.length() / 1.12).ceil().max(1.) as i32;
        let (u, v) = (a / n as f32, b / m as f32);
        let origin = p - (a + b) * 0.5;
        for i in 0..n {
            for j in 0..m {
                let o = origin + i as f32 * u + j as f32 * v;
                self.quad([o, o + u, o + u + v, o + v], c, shade)
            }
        }
    }
    pub fn box3(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        let p = vec3(x, y, z);
        let (u, v, s) = (Vec3::X * w, Vec3::Y * h, Vec3::Z * d);
        for side in [-0.5, 0.5] {
            self.panel(p + u * side, s, v, c, if side > 0. { 0.81 } else { 0.72 });
            self.panel(p + v * side, u, s, c, if side > 0. { 1.0 } else { 0.67 });
            self.panel(p + s * side, u, v, c, if side > 0. { 0.93 } else { 0.86 });
        }
    }
    pub fn cyl(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32, c: u32) {
        self.rail(x, y - h * 0.5, z, x, y + h * 0.5, z, r, c)
    }
    pub fn rail(&mut self, x: f32, y: f32, z: f32, tx: f32, ty: f32, tz: f32, r: f32, c: u32) {
        let a = vec3(x, y, z);
        let b = vec3(tx, ty, tz);
        let axis = (b - a).normalize_or_zero();
        let u = axis.any_orthonormal_vector() * r;
        let v = u.cross(axis);
        let n = if r < 0.048 { 5 } else { 10 };
        let point = |i: i32| {
            let t = i as f32 * std::f32::consts::TAU / n as f32;
            t.cos() * u + t.sin() * v
        };
        for i in 0..n {
            let s = point(i);
            let e = point(i + 1);
            self.quad(
                [a + s, a + e, b + e, b + s],
                c,
                0.78 + 0.18 * (s.y + s.z * 0.65) / r.max(0.001),
            );
            self.quad([a, a + s, a + e, a], c, 0.77);
            self.quad([b, b + s, b + e, b], c, 0.99)
        }
    }
    pub fn finish(mut self, ambient: f32) -> Vec<Mesh> {
        for m in &mut self.meshes {
            for v in &mut m.vertices {
                let mut light = vec3(0.96, 0.96, 1.16) * ambient;
                for &(p, r, power) in &self.lights {
                    let d = p.distance_squared(v.position);
                    if d < r * r {
                        light += power * (1. - d.sqrt() / r).powi(2);
                    }
                }
                v.normal.x = light.x;
                v.normal.y = light.y;
                v.normal.z = light.z;
            }
        }
        if !self.labels.is_empty() {
            let f = fontdue::Font::from_bytes(
                include_bytes!("../assets/oswald.ttf") as &[u8],
                Default::default(),
            )
            .unwrap();
            self.meshes.extend(self.labels.iter().map(|l| l.paint(&f)));
        }
        self.meshes
    }
}
impl Label {
    fn paint(&self, f: &fontdue::Font) -> Mesh {
        let w = (self.width * 134.).clamp(96., 640.) as usize;
        let h = (self.height * w as f32 / self.width).clamp(24., 512.) as usize;
        let mut pixels = vec![0; w * h * 4];
        let bg = rgb(self.bg);
        let fg = rgb(self.fg);
        for p in pixels.chunks_exact_mut(4) {
            p.copy_from_slice(&Into::<[u8; 4]>::into(rgba(bg)))
        }
        let lines = self.text.lines().count().max(1);
        let row = h as f32 / lines as f32;
        let width = |s: &str, size: f32| {
            s.chars()
                .map(|l| f.metrics(l, size).advance_width)
                .sum::<f32>()
        };
        let size = self
            .text
            .lines()
            .map(|s| row * 0.84 * (0.90 * w as f32 / width(s, row * 0.84).max(1.)).min(1.))
            .fold(row, f32::min);
        for (n, line) in self.text.lines().enumerate() {
            let mut x = (w as f32 - width(line, size)) * 0.5;
            for l in line.chars() {
                let (m, bits) = f.rasterize(l, size);
                for (i, b) in bits.into_iter().enumerate() {
                    let px = x as i32 + m.xmin + (i % m.width) as i32;
                    let py =
                        ((n as f32 + 0.5) * row + size * 0.37) as i32 - m.ymin - m.height as i32
                            + (i / m.width) as i32;
                    if (0..w as i32).contains(&px) && (0..h as i32).contains(&py) {
                        let a = (py as usize * w + px as usize) * 4;
                        pixels[a..a + 4].copy_from_slice(&Into::<[u8; 4]>::into(rgba(
                            bg.lerp(fg, b as f32 / 255.),
                        )));
                    }
                }
                x += m.advance_width;
            }
        }
        let texture = Texture2D::from_rgba8(w as u16, h as u16, &pixels);
        texture.set_filter(FilterMode::Linear);
        let mut m = mesh();
        m.texture = Some(texture);
        index_quad(&mut m);
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let pos = self.pos
                + vec3(self.yaw.cos(), 0., -self.yaw.sin()) * (u - 0.5) * self.width
                + Vec3::Y * (0.5 - v) * self.height;
            let mut vt = Vertex::new2(pos, vec2(u, v), WHITE);
            vt.normal = vec4(0.8, 0.74, 0.68, 0.);
            m.vertices.push(vt)
        }
        m
    }
}
pub fn material() -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
      attribute vec3 position;
      attribute vec2 texcoord;
      attribute vec4 color0;
      attribute vec4 normal;
      uniform mat4 Model, Projection;
      varying mediump vec3 pos, base;
      varying mediump vec2 uv;
      varying mediump vec4 baked;
      void main(){
        vec4 world=Model*vec4(position,1.0);
        pos=world.xyz; uv=texcoord; base=color0.rgb/255.0; baked=normal;
        gl_Position=Projection*world;
      }"#,
            fragment: r#"#version 100
      precision highp float;
      varying vec3 pos,base;
      varying vec2 uv;
      varying vec4 baked;
      uniform vec4 Eye,Beam,Air,Night,Shadow;
      uniform sampler2D Texture;
      float hash(vec3 p){
        p=fract(p*vec3(.1031,.1030,.0973));
        p+=dot(p,p.yxz+33.33);
        return fract((p.x+p.y)*p.z);
      }
      void main(){
        vec3 ray=pos-Eye.xyz;
        float d=max(length(ray),0.01);
        float cosine=dot(Beam.xyz,ray/d);
        // Muted peripheral spill and a narrow hot spot. Neither the throw
        // nor the ambient term is tied to the screen aspect ratio.
        float lamp=(.17*smoothstep(.82,.969,cosine)+.57*smoothstep(.944,.984,cosine)
                    +.32*smoothstep(.978,.999,cosine))*Beam.w;
        vec3 light=mix(baked.rgb,vec3(1.),baked.w)*Eye.w;
        if(Night.x>.5 && pos.x>20.){
            float fade=smoothstep(2.,12.,d);
            vec3 cold=vec3(.46,.57,.68)*Night.w*(1.-.50*fade);
            // A moving pool of darkness in the lamp circuit. Keep the
            // emergency markers along the floor and the torch independent.
            float dark=1.-smoothstep(.4,2.55,distance(pos.xz,Shadow.xy));
            float high=smoothstep(.65,2.60,pos.y);
            light*=mix(cold,vec3(.79,.75,.72),baked.w)*(1.-dark*high*.78);
        }else if(Night.x>.5 && pos.z< -5.23){
            float aisle=1.-smoothstep(.29,1.4,pos.y);
            float warm=1.-smoothstep(0.,2.75,min(abs(pos.x+5.),abs(pos.x-12.5)));
            float exitLight=1.-smoothstep(.1,2.35,abs(pos.z+5.3));
            float screen=step(-25.63,pos.z)*step(pos.z,-25.522)*step(abs(pos.x-3.75),5.92);
            float pool=.27*warm+.32*exitLight+.10*aisle;
            vec3 house=vec3(.25,.32,.43)*(.32+.68*Night.y)+pool*Night.y;
            float bulb=(.29+.46*Night.y)+.09*aisle;
            float mic=1.-smoothstep(.12,1.32,distance(pos,vec3(3.75,1.51,-22.72)));
            light+=vec3(1.7,1.05,.47)*mic*Shadow.w;
            light*=mix(house,vec3(bulb),baked.w);
            light+=vec3(.17,.22,.26)*Night.z*(1.-smoothstep(1.,14.,abs(pos.z+25.5)));
            if(screen>.5 && baked.w>.5) light=vec3(.11,.14,.18)*(.50+.50*Night.y);
        }
        light+=vec3(1.,.943,.806)*lamp*1.31/(1.+.043*d*d);
        vec3 paint=base*texture2D(Texture,uv).rgb;
        float grain=(hash(floor(pos*79.))-.5)*.13+(hash(floor(pos*17.))-.5)*.06;
        vec3 result=paint*light*(1.+grain);
        float fog=1.-exp(-Air.w*d*d);
        gl_FragColor=vec4(mix(result,Air.rgb,fog)+.006,1.);
      }"#,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                ..Default::default()
            },
            uniforms: ["Eye", "Beam", "Air", "Night", "Shadow"]
                .map(|name| UniformDesc::new(name, UniformType::Float4))
                .into(),
            ..Default::default()
        },
    )
    .unwrap()
}

pub fn visible(blocks: &[Block], eye: Vec3, target: Vec3) -> bool {
    let a = eye.xz();
    let b = target.xz();
    if eye.distance(target) > 2.24 {
        return false;
    }
    // Markers sit slightly inside their props. Stop the view ray at the surface.
    let end = b + (a - b).normalize_or_zero() * 0.16;
    !blocks.iter().any(|s| !s.hit(b, 0.18) && s.cuts(a, end))
}

// One screen pass: optical fall-off, grain and, when switched on, a late-90s 35 mm print look.
// Scene = (time, title wash, brightness, film mode 0 off / 1 on / 2 split compare)
// Look  = (warmth -1 cold .. +1 warm, texel x, texel y, motion 0/1)
pub fn film() -> Material {
    load_material(ShaderSource::Glsl{
        vertex:r#"#version 100
        attribute vec3 position;
        attribute vec2 texcoord;
        uniform mat4 Model, Projection;
        varying mediump vec2 uv;
        void main(){uv=texcoord;gl_Position=Projection*Model*vec4(position,1.0);}"#,
        fragment:r#"#version 100
        precision highp float;
        varying vec2 uv;
        uniform sampler2D Texture;
        uniform vec4 Scene;
        uniform vec4 Look;
        uniform vec4 Fx;
        float h11(float p){p=fract(p*.1031);p*=p+33.33;p*=p+p;return fract(p);}
        void main(){
            float mode=Scene.w;
            float on=mode>1.5?step(.5,uv.x):step(.5,mode);
            float live=Look.w*on;
            float fr=floor(Scene.x*24.);
            vec2 px=Look.yz;
            // gate weave: the print never sits perfectly still in the projector
            vec2 puv=uv+live*vec2(h11(fr)-.5,h11(fr+7.)-.5)*vec2(.0014,.0018);
            // lens fringing, only towards the edges
            vec2 c=puv-.5;
            vec2 ca=c*dot(c,c)*.011*on;
            vec3 col=vec3(texture2D(Texture,puv+ca).r,texture2D(Texture,puv).g,texture2D(Texture,puv-ca).b);
            vec3 glow=vec3(0.),mist=col;
            if(Fx.x>.5){
                mist=vec3(0.);
                for(int i=0;i<8;i++){
                    float a=float(i)*.785398+.3927;
                    vec2 d=vec2(cos(a),sin(a))*px;
                    vec3 s1=texture2D(Texture,puv+d*3.).rgb;
                    vec3 s2=texture2D(Texture,puv+d*9.).rgb;
                    glow+=max(s1-.46,0.)*.55+max(s2-.38,0.)*.45;
                    mist+=s1+s2;
                }
                glow*=.125;
                mist*=.0625;
            }
            float lum=dot(col,vec3(.299,.587,.114));
            float w=clamp(Look.x,-1.,1.);
            vec3 tint=mix(vec3(.80,.96,1.12),vec3(1.12,.99,.79),step(0.,w));
            col=mix(col,mist,.13*on);
            col*=mix(vec3(1.),tint,abs(w)*.8*on);
            col=mix(col,col*col*(3.-2.*col),.4*on);
            col=mix(vec3(dot(col,vec3(.299,.587,.114))),col,1.+.10*on);
            col+=on*glow*vec3(1.,.62,.42)*1.1;
            col+=on*vec3(.010,.006,.012)*(1.-lum);
            vec2 v=uv-.5;
            float vignette=1.-smoothstep(.05,.47,dot(v,v))*mix(.55,.68,on);
            float mask=1.-smoothstep(.04,.67,uv.x);
            float g1=fract(52.982*fract(dot(floor(gl_FragCoord.xy)+floor(Scene.x*12.),vec2(.06711056,.00583715))))-.5;
            float g2=fract(52.982*fract(dot(floor(gl_FragCoord.xy*.7)+fr*17.,vec2(.06711056,.00583715))))-.5;
            float grain=mix(g1*.021,g2*(.030+.040*(1.-abs(lum*2.-1.))),on);
            col*=vignette;
            col=pow(max(col,vec3(0.)),vec3(1.0+(.48-Scene.z)*.52));
            col=mix(col,vec3(.035,.014,.019),Scene.y*(.19+.67*mask));
            col*=1.+live*(h11(fr+11.)-.5)*.035;
            col+=live*step(.94,h11(fr*1.7))*step(.5,h11(fr+9.))*.07*(1.-smoothstep(0.,.0014,abs(uv.x-h11(fr+3.))));
            col+=live*step(.9992,h11(dot(floor(uv*vec2(192.,108.)),vec2(12.9898,78.233))+fr*5.3))*.16;
            col+=grain;
            col=mix(col,vec3(.92),step(abs(uv.x-.5),px.x*.8)*step(1.5,mode));
            gl_FragColor=vec4(col,1.);
        }"#},MaterialParams{uniforms:vec![UniformDesc::new("Scene",UniformType::Float4),UniformDesc::new("Look",UniformType::Float4),UniformDesc::new("Fx",UniformType::Float4)],..Default::default()}).unwrap()
}
