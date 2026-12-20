//! Offline-style vertex light baking, low-resolution sign painter and scene batches.
#![allow(clippy::too_many_arguments)] // Geometry calls keep coordinates, dimensions and pigment together.
use crate::surfaces::{Material as Mat, Tiles};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;
// Below the configured 12k vertex/20k index draw-call caps.
const MAX_VERTS: usize = 9600;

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
// The collision boxes cover whole rows. Use individual furniture volumes for shading.
#[derive(Clone, Copy)]
struct Solid {
    lo: Vec3,
    hi: Vec3,
}
type Grid = std::collections::HashMap<IVec3, Vec<Solid>>;
fn contact_grid(boxes: &[Solid]) -> Grid {
    let mut grid = Grid::new();
    for b in boxes {
        let lo = (b.lo - 0.29).floor().as_ivec3();
        let hi = (b.hi + 0.29).floor().as_ivec3();
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                for z in lo.z..=hi.z {
                    grid.entry(ivec3(x, y, z)).or_default().push(*b);
                }
            }
        }
    }
    grid
}
fn contact(grid: &Grid, p: Vec3) -> u8 {
    let Some(cell) = grid.get(&p.floor().as_ivec3()) else {
        return 255;
    };
    let mut d = 0.29_f32;
    let mut surfaces = 0;
    for b in cell {
        let dist = p.distance_squared(p.clamp(b.lo, b.hi));
        if dist < 0.000001 {
            surfaces += 1;
            if surfaces > 1 {
                return 183;
            }
        } else if dist < d * d {
            d = dist.sqrt()
        }
    }
    (255. - 72. * (1. - d / 0.29)) as u8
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
    solids: Vec<Solid>,
    meshes: std::collections::BTreeMap<Mat, Vec<Mesh>>,
    next: Mat,
    active: Mat,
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
    // Applies to one primitive, including all panels of a box or cylinder.
    pub fn mat(&mut self, m: Mat) -> &mut Self {
        self.next = m;
        self
    }
    fn start(&mut self) {
        self.active = std::mem::take(&mut self.next);
        if self.emissive {
            self.active = Mat::Plain;
        }
    }
    fn quad(&mut self, p: [Vec3; 4], c: u32, shade: f32) {
        let kind = self.active;
        let group = self.meshes.entry(kind).or_default();
        if group.last().is_none_or(|m| m.vertices.len() >= MAX_VERTS) {
            group.push(mesh())
        }
        let m = group.last_mut().unwrap();
        index_quad(m);
        let n = (p[1] - p[0]).cross(p[2] - p[0]).abs();
        for (i, pos) in p.into_iter().enumerate() {
            let uv = if kind == Mat::Stain {
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y][i]
            } else {
                kind.uv(pos, n)
            };
            let mut tint = rgb(c) * shade;
            if matches!(kind, Mat::Plaster | Mat::Brick | Mat::Concrete) && n.y < n.max_element() {
                let ceiling = if pos.x < 20. && pos.z < -5. { 7. } else { 3.6 };
                let edge = pos.y.min(ceiling - pos.y).clamp(0., 1.);
                tint *= 0.74 + 0.26 * edge;
            } else if kind != Mat::Plain && n.y >= n.max_element() && shade == 1. {
                // A thin warm dust coat on upward faces.
                tint = tint.lerp(vec3(0.69, 0.61, 0.48), 0.035);
            }
            let mut v = Vertex::new2(pos, uv, rgba(tint));
            v.normal.w = self.emissive as u8 as f32;
            m.vertices.push(v);
        }
    }
    pub fn stain(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32) {
        self.mat(Mat::Stain).start();
        let p = vec3(x - w * 0.5, y, z - d * 0.5);
        self.quad(
            [p, p + Vec3::X * w, p + vec3(w, 0., d), p + Vec3::Z * d],
            0x362116,
            0.85,
        );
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
        self.start();
        let p = vec3(x, y, z);
        if !self.emissive && w * h * d > 0.036 && (x > 20. || z < -5.) {
            let ext = vec3(w, h, d) * 0.5;
            self.solids.push(Solid {
                lo: p - ext,
                hi: p + ext,
            });
        }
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
        self.start();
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
    pub fn finish(self, ambient: f32) -> Vec<Mesh> {
        self.bake(ambient, None)
    }
    pub fn bake(self, ambient: f32, tiles: Option<&Tiles>) -> Vec<Mesh> {
        let mut meshes = Vec::new();
        let grid = contact_grid(&self.solids);
        for (kind, group) in self.meshes {
            for mut m in group {
                m.texture = tiles.map(|t| t.get(kind));
                for v in &mut m.vertices {
                    let mut light = vec3(0.96, 0.96, 1.16) * ambient;
                    for &(p, r, power) in &self.lights {
                        let d = p.distance_squared(v.position);
                        if d < r * r {
                            light += power * (1. - d.sqrt() / r).powi(2);
                        }
                    }
                    if kind != Mat::Plain {
                        light *= contact(&grid, v.position) as f32 / 255.;
                        v.color[3] = kind as u8; // 255 reserved for Plain, labels and actors.
                    }
                    v.normal.x = light.x;
                    v.normal.y = light.y;
                    v.normal.z = light.z;
                }
                meshes.push(m);
            }
        }
        if !self.labels.is_empty() {
            let f = fontdue::Font::from_bytes(
                include_bytes!("../assets/oswald.ttf") as &[u8],
                Default::default(),
            )
            .unwrap();
            meshes.extend(self.labels.iter().map(|l| l.paint(&f)));
        }
        meshes
    }
}
impl Label {
    fn paint(&self, f: &fontdue::Font) -> Mesh {
        let w = (self.width * 134.).clamp(96., 640.) as usize;
        let h = (self.height * w as f32 / self.width).clamp(24., 512.) as usize;
        let mut pixels = vec![0; w * h * 4];
        let bg = rgb(self.bg);
        let fg = rgb(self.fg);
        for p in pixels.as_chunks_mut::<4>().0 {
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
      varying highp vec3 pos; varying mediump vec3 base;
      varying mediump vec2 uv;
      varying mediump vec4 baked; varying mediump float ao;
      void main(){
        vec4 world=Model*vec4(position,1.0);
        ao=color0.a;pos=world.xyz; uv=texcoord; base=color0.rgb/255.0; baked=normal;
        gl_Position=Projection*world;
      }"#,
            fragment: r#"#version 100
#ifdef GL_OES_standard_derivatives
#extension GL_OES_standard_derivatives : enable
#endif
      precision highp float;
      varying mediump float ao;
      varying highp vec3 pos; varying mediump vec3 base;
      varying mediump vec2 uv;
      varying mediump vec4 baked;
      uniform vec4 Eye,Beam,Air,Night,Shadow,Detail,Guests,Spark;
      uniform sampler2D Texture;
      float tube(vec2 uv,float z){
        vec2 q=max(abs(uv-vec2(40.,z))-vec2(.68,.09),vec2(0.));
        return 1./(1.+dot(q,q)*13.);
      }
      float contact(vec2 center){
         vec2 q=pos.xz-center;
         vec2 axis=normalize(center-Eye.xz+vec2(.0001));
         float along=clamp(dot(q,axis),0.,1.8);
         return (1.-smoothstep(.08,.52+along*.22,length(q-axis*along)))*(1.-along*.46);
      }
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
        float id=ao;
        float extra=step(id,10.5)*(1.-baked.w);
        vec4 texel=texture2D(Texture,uv);
        if(abs(id-254.)<.25 && texel.a<.48) discard;
        vec3 pattern=texel.rgb;
        bool large=id<1.5 || abs(id-4.)<.25 || (id>6.5 && id<9.5);
        if(Detail.x>.5 && large){
            vec3 broad=texture2D(Texture,uv*.379+vec2(.27,.51)).rgb;
            pattern*=mix(vec3(1.),broad*1.18,.33);
        }
        float strength=(pos.x<20. && pos.z> -5.)?.32:1.;
        vec3 albedo=mix(texel.rgb,mix(vec3(1.),pattern*1.18,strength),extra);
        float spec=0.;
        float relief=1.;
        vec3 V=-ray/d;
#ifdef GL_OES_standard_derivatives
        vec3 n=cross(dFdx(pos),dFdy(pos));
        n*=inversesqrt(max(dot(n,n),1.e-14));
        if(dot(n,V)<0.) n=-n;
        if(extra>.5 && Detail.x>.5){
            // Project coordinates onto the dominant plane in world metres.
            vec2 q=abs(n.y)>.6?pos.xz:(abs(n.x)>.6?pos.zy:pos.xy);
            float wood=1.-step(.5,abs(id-2.));
            float velvet=1.-step(.5,abs(id-3.));
            float metal=step(4.5,id)*step(id,6.5);
            float grain=sin(q.y*147.+2.*sin(q.x*4.)+sin(q.y*31.));
            float pit=hash(floor(pos*51.))-.5;
            // Neighbouring height samples add directional surface relief under the torch.
            vec2 dx=vec2(.0078,0.);
            vec2 slope=vec2(texture2D(Texture,uv+dx).g,texture2D(Texture,uv+dx.yx).g)-pattern.gg;
            float bump=(mix(pit,grain*.45,wood)+(pattern.g-.82)*2.)*(1.-smoothstep(2.,7.,d));
            vec3 axis=abs(n.y)>.6?vec3(0.,0.,1.):vec3(0.,1.,0.);
            vec3 tangent=abs(n.x)>.6?vec3(0.,0.,1.):vec3(1.,0.,0.);
            n=normalize(n+axis*(bump*.04-slope.y*.83)-tangent*slope.x*.83);
            float diffuse=max(dot(n,V),0.);
            vec3 H=normalize(V+normalize(V+vec3(.07,-.05,0.)/d));
            spec=pow(max(dot(n,H),0.),mix(15.,64.,metal))*mix(.024,.17,metal)*(1.-velvet);
            spec+=.028*velvet*pow(1.-diffuse,3.);
            relief=1.+bump*.075;
            lamp*=.42+.58*diffuse;
        }
#endif

        light+=vec3(1.,.943,.806)*lamp*1.07/(1.+.043*d*d);
        // The built-in actor has warm baked vertex tint and atlas UVs.
        if(abs(id-253.)<.25){
            float side=smoothstep(-1.88,-1.23,pos.x);
            float hair=1.-smoothstep(.09,.32,base.r);
            light=mix(vec3(1.03,.99,.94),vec3(.87,.93,1.02),side)+vec3(.27,.21,.17)*lamp;
            light+=vec3(.16,.12,.17)*hair*side*smoothstep(1.35,1.65,pos.y);
        }
        vec3 paint=base*albedo;
        float grain=(hash(floor(pos*79.))-.5)*.035;
        vec3 result=paint*light*(1.+grain)*relief+spec*lamp/(1.+.067*d*d);
        if(Detail.y>.5){
            float beam=smoothstep(.974,.999,cosine)*Beam.w;
            result+=vec3(.031,.033,.037)*beam*(1.-exp(-.24*d));
            // Integrate projector haze only as far as the visible surface.
            if(Detail.z>.5){
                float fade=0.;
                vec3 source=vec3(.9,1.56,-7.75);
                vec3 axis=normalize(vec3(3.75,2.7,-25.5)-source);
                for(int j=0;j<8;j++){
                    vec3 p=Eye.xyz+ray*((float(j)+.5)*.125)-source;
                    float along=dot(p,axis);
                    float radius=max(.01,.06+.21*along);
                    float radial=length(p-axis*along);
                    fade+=(1.-smoothstep(radius*.4,radius,radial))*step(.15,along)*step(along,18.)/(1.+along*along*.018);
                }
                result+=vec3(.007,.008,.009)*fade*d*.125;
            }
        }
        result+=paint*vec3(.92,.97,1.)*Detail.w*3.6/(1.+.16*d*d);
        if(Spark.w>0. && Detail.x>.5){
            vec3 delta=pos-Spark.xyz;
            result+=paint*vec3(1.,.43,.24)*Spark.w/(1.+dot(delta,delta)*2.7);
        }
        if(Detail.x>.5 && pos.y<.14 && baked.w<.5){
           float occlusion=max(contact(Guests.xy),contact(Guests.zw));
           occlusion=max(occlusion,contact(Shadow.xy));
           if(pos.x<20.) occlusion=max(occlusion,contact(vec2(-1.6,-3.45)));
           float wet=smoothstep(.22,.85,albedo.r)*pow(1.-abs(ray.y/d),3.);
           result+=vec3(.035,.047,.055)*wet*lamp;
           if(abs(pos.x-40.)<1.94 && abs(Eye.x-40.)<2. && pos.y<.01 && ray.y<-.01){
             // Intersect the reflected view ray with the four fluorescent tubes.
             vec2 hit=pos.xz+ray.xz*(2.968/-ray.y)+.12*(pattern.rg-.8);
             vec3 bulbs=vec3(1.,.62,.31)*tube(hit,-1.)+vec3(.48,.76,.91)*tube(hit,-10.)
               +vec3(1.,.37,.25)*tube(hit,-18.)+vec3(.62,.91,.92)*tube(hit,-24.);
             result+=bulbs*(.045+.19*wet)*Night.w*Eye.w;
           }
           result*=1.-.68*occlusion*(1.-smoothstep(.03,.14,pos.y));
        }
        // Soft shoulder preserves detail on the backlit editing table.
        vec3 over=max(result-.71,vec3(0.));
        result-=over-over/(1.+3.45*over);
        float fog=1.-exp(-Air.w*d*d);
        gl_FragColor=vec4(mix(result,Air.rgb,fog)+.006,abs(id-11.)<.25?texel.a:1.);
      }"#,
        },
        MaterialParams {
            textures:vec![],
            pipeline_params: PipelineParams {
                color_blend:Some(BlendState::new(Equation::Add,BlendFactor::Value(BlendValue::SourceAlpha),BlendFactor::OneMinusValue(BlendValue::SourceAlpha))),
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                ..Default::default()
            },
            uniforms: ["Eye", "Beam", "Air", "Night", "Shadow", "Detail","Guests","Spark"]
                .map(|name| UniformDesc::new(name, UniformType::Float4))
                .into(),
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

// One screen pass for optical fall-off and low-contrast film grain.
pub fn film() -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
        attribute vec3 position;
        attribute vec2 texcoord;
        uniform mat4 Model, Projection;
        varying mediump vec2 uv;
        void main(){uv=texcoord;gl_Position=Projection*Model*vec4(position,1.0);}"#,
            fragment: r#"#version 100
        precision highp float;
        varying mediump vec2 uv;
        uniform sampler2D Texture;
        uniform sampler2D Glow; uniform vec4 Scene;
        uniform vec4 Look;
        uniform vec4 Fx;
        void main(){
            float mode=Scene.w;
            float on=mode>1.5?step(.5,uv.x):step(.5,mode);
            vec2 px=Look.yz;
            vec2 puv=uv;
            vec3 col=texture2D(Texture,uv).rgb;
            vec3 glow=vec3(0.),mist=col;
            if(Fx.x>.5){
                glow=texture2D(Glow,puv).rgb;
                mist=col+glow*.23;
            }
            float lum=dot(col,vec3(.299,.587,.114));
            float w=clamp(Look.x,-1.,1.);
            vec3 tint=mix(vec3(.80,.96,1.12),vec3(1.12,.99,.79),step(0.,w));
            col=mix(col,mist,.13*on);
            col*=mix(vec3(1.),tint,abs(w)*.8*on);
            col=mix(col,col*col*(3.-2.*col),.19*on);
            col=mix(vec3(dot(col,vec3(.299,.587,.114))),col,1.+.10*on);
            col+=on*glow*vec3(1.,.72,.52)*.26;
            col+=on*vec3(.010,.006,.012)*(1.-lum);
            vec2 v=uv-.5;
            float vignette=1.-smoothstep(.05,.47,dot(v,v))*mix(.55,.68,on);
            float mask=1.-smoothstep(.04,.67,uv.x);
            col*=vignette;
            col=pow(max(col,vec3(0.)),vec3(1.0+(.48-Scene.z)*.52));
            col=mix(col,vec3(.035,.014,.019),Scene.y*(.19+.67*mask));
            col=mix(col,vec3(.92),step(abs(uv.x-.5),px.x*.8)*step(1.5,mode));
            gl_FragColor=vec4(col,1.);
        }"#,
        },
        MaterialParams {
            textures: vec!["Glow".into()],
            uniforms: vec![
                UniformDesc::new("Scene", UniformType::Float4),
                UniformDesc::new("Look", UniformType::Float4),
                UniformDesc::new("Fx", UniformType::Float4),
            ],
            ..Default::default()
        },
    )
    .unwrap()
}
#[test]
#[ignore = "local CPU benchmark, no label textures"]
fn time_static_lighting() {
    for make in [crate::hall::build, crate::backrooms::build] {
        let mut times = Vec::new();
        for _ in 0..7 {
            let mut b = Builder::default();
            make(&mut b);
            b.labels.clear();
            let t = std::time::Instant::now();
            let meshes = std::hint::black_box(b.finish(0.31));
            times.push(t.elapsed().as_micros());
            drop(meshes);
        }
        times.sort();
        println!("median {} us", times[3]);
    }
}
pub fn bloom() -> Material {
    load_material(ShaderSource::Glsl{
 vertex:r#"#version 100
 attribute vec3 position;
 attribute vec2 texcoord;
 uniform mat4 Model,Projection;
 varying mediump vec2 uv;
 void main(){uv=texcoord; gl_Position=Projection*Model*vec4(position,1.);}"#,
 fragment:r#"#version 100
 precision highp float;
 varying mediump vec2 uv;
 uniform sampler2D Texture;
 uniform vec4 StepUV;
 vec3 bright(vec2 p){vec3 c=texture2D(Texture,p).rgb;return c*smoothstep(.54,.96,dot(c,vec3(.3,.55,.15)));}
 void main(){
 vec3 c=vec3(0.);
 for(int i=-2;i<=2;i++){
 for(int j=-2;j<=2;j++){
 vec2 o=vec2(float(i),float(j));
 c+=bright(uv+o*StepUV.xy)*(3.-abs(o.x))*(3.-abs(o.y));
 }}
 gl_FragColor=vec4(c/81.,1.);
 }"#},MaterialParams{uniforms:vec![UniformDesc::new("StepUV",UniformType::Float4)],..Default::default()}).unwrap()
}

#[test]
fn room_batches_stay_inside_limits() {
    for build in [crate::hall::build, crate::backrooms::build] {
        let mut b = Builder::default();
        build(&mut b);
        assert!(!b.solids.is_empty());
        let mut count = 0;
        for m in b.meshes.values().flatten() {
            assert!(m.vertices.len() <= 9600 && m.indices.len() <= 20000);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
            count += m.vertices.len();
        }
        println!(
            "{} static vertices, {} batches",
            count,
            b.meshes.values().map(Vec::len).sum::<usize>()
        );
    }
}

#[cfg(test)]
mod tests;
