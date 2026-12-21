//! Native Bevy runtime. The story, hunt schedule and saves remain independent.
use crate::{bridge as b, game::Game, perf::Perf, ui::Ui, view::View};
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    render::{
        camera::RenderTarget,
        render_resource::{TextureFormat, TextureUsages},
        view::RenderLayers,
    },
    window::{CursorGrabMode, MonitorSelection, WindowMode},
};
mod geometry;
mod overlay;
mod sound;
pub fn start() {
    let view = View::new();
    let game = Game::new(&view.blocks);
    App::new()
        .insert_non_send_resource(Chapter {
            game,
            view,
            ui: Ui::new(),
            perf: Perf::new(),
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: crate::TITLE.into(),
                resolution: (1280_f32, 720_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb_u8(7, 6, 10)))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (play, cameras, geometry::sync, overlay::paint, sound::mix).chain(),
        )
        .run();
}
struct Chapter {
    game: Game,
    view: View,
    ui: Ui,
    perf: Perf,
}
#[derive(Component)]
struct Lens(usize);
#[derive(Resource)]
struct Film(Handle<Image>);
fn setup(mut cmds: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: 708,
            height: 300,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Bgra8UnormSrgb,
        default(),
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    let target = images.add(image);
    cmds.insert_resource(Film(target.clone()));
    cmds.spawn((
        Camera3d::default(),
        Lens(1),
        Camera {
            order: -1,
            target: RenderTarget::Image(target.into()),
            is_active: false,
            ..default()
        },
        RenderLayers::layer(1),
        Tonemapping::None,
        Msaa::Off,
    ));
    cmds.spawn((
        Camera3d::default(),
        Lens(0),
        Tonemapping::None,
        Msaa::Off,
        bevy::core_pipeline::fxaa::Fxaa::default(),
    ));
    cmds.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        RenderLayers::layer(2),
        Msaa::Off,
    ));
    // Practical lights at the booth, projector and the foot of the stage.
    for (pos, rgb, power, range) in [
        (vec3(-11.7, 2.35, -8.1), 0xff4334, 14600., 5.2),
        (vec3(-11.7, 2.35, -21.94), 0xff4935, 15200., 5.4),
        (vec3(-7.1, 2.58, -9.02), 0x9fe8ce, 6400., 4.8),
        (vec3(-7.1, 2.58, -21.7), 0x9fe8ce, 6500., 4.8),
        (vec3(-1.2, 2.65, -0.16), 0xffd194, 12100., 5.6),
        (vec3(3.75, 2.68, 2.62), 0xffcc93, 9600., 4.8),
        (vec3(0., 1.95, 5.36), 0x8abbef, 16800., 5.2),
        (vec3(-5.3, 2.28, 4.8), 0x83baf7, 12200., 4.5),
        (vec3(5.55, 2.3, 4.97), 0x8cb7ff, 10900., 4.6),
        (vec3(-0.45, 2.27, -4.22), 0xffc17e, 5600., 2.3),
        (vec3(-5.07, 2.11, -0.05), 0xffdfbc, 19600., 3.8),
        (vec3(-5.83, 1.42, -0.31), 0xffbd62, 1150., 1.1),
        (vec3(-4.26, 2.02, -1.88), 0xff8248, 4900., 1.86),
        (vec3(-4.7, 2.56, 0.89), 0xffbe76, 19800., 3.65),
        (vec3(-3.17, 2.04, -4.05), 0x70bcff, 49300., 6.3),
        (vec3(-0.37, 2.21, -3.2), 0xffb874, 8700., 3.1),
        (vec3(3.75, 0.68, -4.62), 0xff2712, 3100., 2.2),
        (vec3(6.41, 2.06, 1.78), 0x86beff, 28000., 5.1),
        (vec3(3.75, 2.52, -3.7), 0xffac68, 4600., 3.8),
        (vec3(-1.2, 2.72, 2.62), 0xffda9b, 5300., 4.1),
        (vec3(3.75, 3.8, -22.), 0xb1d6ff, 28500., 9.),
        (vec3(3.75, 3.2, -7.), 0xffb373, 7100., 5.),
    ] {
        let [r, g, b, _] = b::Color::from_hex(rgb).0;
        cmds.spawn((
            PointLight {
                color: Color::srgb_u8(r, g, b),
                intensity: power,
                range,
                radius: 0.14,
                ..default()
            },
            Transform::from_translation(pos),
            RenderLayers::from_layers(&[0, 1]),
        ));
    }
    cmds.spawn(SpotLight {
        range: 20.,
        radius: 0.035,
        inner_angle: 0.145,
        outer_angle: 0.46,
        ..default()
    });
}
// Input snapshot is consumed by existing modal UI and the chapter in one tick.
#[allow(clippy::too_many_arguments)]
fn play(
    mut chapter: NonSendMut<Chapter>,
    time: Res<Time<Real>>,
    mut win: Single<&mut Window>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut exit: EventWriter<AppExit>,
) {
    let raw = time.delta_secs();
    let dt = raw.clamp(0.0001, 0.08);
    b::FRAME.with_borrow_mut(|f| {
        f.size = win.size().max(Vec2::ONE);
        f.dt = raw;
        f.time = time.elapsed_secs_f64();
        f.cursor = win.cursor_position().unwrap_or(Vec2::splat(-1.));
        f.delta = motion.delta;
        f.wheel = scroll.delta.y;
        f.keys = keys.clone();
        f.buttons = buttons.clone();
        f.lenses = [None; 2];
    });
    let Chapter {
        game,
        view,
        ui,
        perf,
    } = &mut *chapter;
    ui.resize();
    perf.tick(raw, &game.label());
    if keys.just_pressed(KeyCode::F4) {
        game.cycle_look()
    }
    game.tick(dt, &view.blocks);
    view.render(&game.run, game.frame());
    game.panels(ui, view, perf, dt);
    perf.draw(ui);
    b::FRAME.with_borrow_mut(|f| {
        if let Some(v) = f.fullscreen.take() {
            win.mode = if v {
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            } else {
                WindowMode::Windowed
            }
        }
        if let Some(v) = f.visible.take() {
            win.cursor_options.visible = v
        }
        if let Some(v) = f.grab.take() {
            win.cursor_options.grab_mode = if v {
                CursorGrabMode::Confined
            } else {
                CursorGrabMode::None
            }
        }
        if win.cursor_options.grab_mode != CursorGrabMode::None && win.focused {
            let p = win.size() * 0.5;
            win.set_cursor_position(Some(p));
        }
    });
    if game.exit {
        exit.write(AppExit::Success);
    }
}
fn cameras(
    _thread: NonSend<Chapter>,
    mut cams: Query<(
        &Lens,
        &mut Camera,
        &mut Transform,
        &mut Projection,
        Option<&mut bevy::core_pipeline::fxaa::Fxaa>,
    )>,
    mut lamp: Single<(&mut SpotLight, &mut Transform), Without<Lens>>,
    mut ambient: ResMut<AmbientLight>,
) {
    b::FRAME.with_borrow(|f| {
        let (brightness, grade, q, on, flash, scare, puzzle) = f.light;
        let intensity = (0.54 + brightness) * (1. + flash * 1.6 - 0.3 * scare.clamp(0., 1.));
        ambient.brightness = 960. * intensity;
        ambient.color = if grade == 1 {
            Color::srgb(1., 0.935, 0.85)
        } else {
            Color::WHITE
        };
        for (l, mut cam, mut t, mut proj, fxaa) in &mut cams {
            let lens = f.lenses[l.0];
            cam.is_active = lens.is_some();
            if let Some(v) = lens {
                *t = Transform::from_translation(v.position).looking_at(v.target, Vec3::Y);
                if let Projection::Perspective(p) = &mut *proj {
                    p.fov = v.fovy;
                    p.near = 0.025;
                    p.far = 75.;
                }
                // Keep the overlay and world at one sample even during live preset changes.
                if let Some(mut aa) = fxaa {
                    aa.enabled = q == 2;
                }
                if l.0 == 0 {
                    *lamp.1 = *t;
                    lamp.0.intensity = if on {
                        if puzzle {
                            19000.
                        } else {
                            145000.
                        }
                    } else {
                        0.
                    };
                    lamp.0.shadows_enabled = on && q > 0;
                }
            }
        }
    })
}
