use bevy::{prelude::*, render::view::Msaa, window::{PrimaryWindow, WindowMode}};

const PRESETS: [(&str, f32, bool, bool); 4] = [
    // nome, distancia, sombras, MSAA
    ("Extremamente Baixo", 80.0, false, false), ("Baixo", 130.0, false, false),
    ("Medio", 220.0, true, true), ("Alto", 400.0, true, true),
];
const BUTTONS: [&str; 5] = ["PULAR", "AGACHAR", "CORRER", "USAR", "GRAFICOS"];

struct Solid { c: Vec3, h: Vec3, on: bool }
#[derive(Resource, Default)] struct Solids(Vec<Solid>);
#[derive(Resource, Default)] struct Input { mv: Vec2, jump: bool, crouch: bool, sprint: bool, using: bool, stick: Option<(u64, Vec2)>, look: Option<u64> }
#[derive(Resource)] struct Quality(usize);
#[derive(Resource, Default)] struct Stats { frames: Vec<f32>, timer: f32, msg: String }
#[derive(Component)] struct Player { feet: Vec3, vy: f32, yaw: f32, pitch: f32, height: f32, ground: bool }
#[derive(Component)] struct Interact { c: Vec3, h: Vec3, kind: Kind }
enum Kind { Door(usize), Switch(u8), Info(&'static str) }
#[derive(Component)] struct Lamp(u8);
#[derive(Component)] struct Decor;
#[derive(Component)] struct Hud;
#[derive(Component)] struct Btn(usize);
#[bevy_main]
   fn main() {
    unsafe { std::env::set_var("WGPU_BACKEND", "gl"); }
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary), ..default() }),
            ..default() }),
        }))
        .insert_resource(ClearColor(Color::srgb(0.85, 0.62, 0.45)))
        .insert_resource(Quality(2))
        .init_resource::<Solids>().init_resource::<Input>().init_resource::<Stats>()
        .add_systems(Startup, (world, ui))
        .add_systems(Update, (touch, interact, quality, camera, hud).chain())
        .add_systems(FixedUpdate, movement)
        .run();
}

struct B<'a, 'w, 's> { cmd: &'a mut Commands<'w, 's>, solids: &'a mut Solids, cube: Handle<Mesh>, mats: Vec<Handle<StandardMaterial>> }
impl B<'_, '_, '_> {
    fn vis(&mut self, p: [f32; 3], s: [f32; 3], m: usize) -> Entity {
        self.cmd.spawn((Mesh3d(self.cube.clone()), MeshMaterial3d(self.mats[m].clone()),
            Transform::from_translation(p.into()).with_scale(s.into()))).id()
    }
    fn solid(&mut self, p: [f32; 3], s: [f32; 3], m: usize) -> Entity {
        self.solids.0.push(Solid { c: p.into(), h: Vec3::from(s) * 0.5, on: true });
        self.vis(p, s, m)
    }
    fn item(&mut self, p: [f32; 3], s: [f32; 3], m: usize, kind: Kind) {
        let e = self.vis(p, s, m);
        self.cmd.entity(e).insert(Interact { c: p.into(), h: Vec3::from(s) * 0.5, kind });
    }
    // Predio oco com porta voltada para +z
    fn house(&mut self, x: f32, z: f32, w: f32, d: f32, m: usize, id: u8) {
        let (t, h) = (0.3, 3.2);
        self.solid([x, h / 2.0, z - d / 2.0], [w, h, t], m);
        for s in [-1.0, 1.0] {
            self.solid([x + s * w / 2.0, h / 2.0, z], [t, h, d], m);
            let side = (w - 1.6) / 2.0;
            self.solid([x + s * (0.8 + side / 2.0), h / 2.0, z + d / 2.0], [side, h, t], m);
        }
        self.solid([x, 2.85, z + d / 2.0], [1.6, 0.7, t], m);
        self.solid([x, h + 0.15, z], [w + 0.4, 0.3, d + 0.4], 5);
        self.vis([x, 0.02, z], [w, 0.04, d], 6);
        let door = self.solids.0.len();
        let p = [x, 1.25, z + d / 2.0];
        let e = self.solid(p, [1.6, 2.5, 0.12], 4);
        self.cmd.entity(e).insert(Interact { c: p.into(), h: Vec3::new(0.8, 1.25, 0.06), kind: Kind::Door(door) });
        self.item([x + 1.3, 1.3, z + d / 2.0 - 0.2], [0.2, 0.3, 0.1], 7, Kind::Switch(id));
        self.cmd.spawn((PointLight { intensity: 120_000.0, range: 12.0, ..default() }, Transform::from_xyz(x, 2.7, z), Lamp(id)));
    }
}

fn world(mut cmd: Commands, mut solids: ResMut<Solids>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let colors = [(0.35, 0.37, 0.28), (0.14, 0.14, 0.15), (0.55, 0.53, 0.5), (0.78, 0.45, 0.3), (0.35, 0.2, 0.1),
        (0.4, 0.15, 0.12), (0.6, 0.55, 0.45), (0.95, 0.85, 0.2), (0.3, 0.5, 0.6), (0.2, 0.42, 0.2)];
    let mats = colors.iter().map(|&(r, g, b)| materials.add(StandardMaterial { base_color: Color::srgb(r, g, b), perceptual_roughness: 1.0, reflectance: 0.1, ..default() })).collect();
    let mut b = B { cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)), mats, cmd: &mut cmd, solids: &mut solids };
    b.solid([0.0, -0.5, 0.0], [250.0, 1.0, 250.0], 0);
    b.vis([0.0, 0.01, 0.0], [250.0, 0.02, 10.0], 1);
    b.vis([0.0, 0.015, 0.0], [10.0, 0.02, 250.0], 1);
    for sx in [-1.0, 1.0] { for sz in [-1.0, 1.0] {
        b.solid([sx * 65.0, 0.075, sz * 6.5], [114.0, 0.15, 3.0], 2);
        b.solid([sx * 6.5, 0.075, sz * 66.5], [3.0, 0.15, 117.0], 2);
    }}
    for i in -4..=4 {
        let o = i as f32;
        for s in [-7.0, 7.0] { b.vis([o, 0.04, s], [0.5, 0.02, 2.5], 2); b.vis([s, 0.04, o], [2.5, 0.02, 0.5], 2); }
    }
    // 2 predios acessiveis
    b.house(-18.0, -16.0, 14.0, 12.0, 3, 0); // mercadinho
    b.house(18.0, -15.0, 9.0, 9.0, 8, 1);    // casa
    for i in 0..3 { let x = -22.0 + i as f32 * 3.5; b.solid([x, 0.8, -18.0], [1.0, 1.6, 5.0], 8); }
    b.solid([-14.0, 0.5, -12.5], [3.0, 1.0, 0.8], 4);
    b.solid([15.5, 0.3, -17.5], [2.2, 0.6, 3.0], 5);
    b.solid([20.5, 0.4, -15.0], [1.4, 0.8, 1.4], 4);
    // 3 predios fechados
    for (x, z, w, h, d, m) in [(-24.0, 22.0, 22.0, 7.0, 16.0, 2), (20.0, 18.0, 12.0, 14.0, 12.0, 6), (38.0, 19.0, 10.0, 5.0, 10.0, 3)] {
        b.solid([x, h / 2.0, z], [w, h, d], m);
        b.vis([x, 1.1, z - d / 2.0 - 0.05], [1.8, 2.2, 0.1], 4);
        let mut wx = -w / 2.0 + 1.5;
        while wx < w / 2.0 - 1.0 { let e = b.vis([x + wx, h - 1.6, z - d / 2.0 - 0.05], [1.2, 1.4, 0.1], 1); b.cmd.entity(e).insert(Decor); wx += 2.8; }
    }
    b.item([7.0, 1.6, 8.5], [1.4, 0.6, 0.15], 7, Kind::Info("Santa Aurora - Rua das Acacias"));
    b.solid([7.0, 0.65, 8.5], [0.12, 1.3, 0.12], 1);
    for i in 0..12 {
        let z = -90.0 + i as f32 * 16.0 + 3.0;
        b.solid([7.6, 2.5, z], [0.2, 5.0, 0.2], 1);
        let e = b.vis([-9.5, 2.6, z], [2.0, 2.0, 2.0], 9); b.cmd.entity(e).insert(Decor);
        let e = b.vis([-9.5, 0.9, z], [0.3, 1.8, 0.3], 4); b.cmd.entity(e).insert(Decor);
    }
    cmd.insert_resource(GlobalAmbientLight { brightness: 350.0, ..default() });
    cmd.spawn((DirectionalLight { illuminance: 7000.0, color: Color::srgb(1.0, 0.82, 0.6), ..default() },
        Transform::from_xyz(40.0, 25.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y)));
    let feet = Vec3::new(0.0, 0.0, 14.0);
    cmd.spawn((Camera3d::default(), Projection::Perspective(PerspectiveProjection { fov: 1.1, ..default() }), Msaa::Off,
        Transform::from_translation(feet + Vec3::Y * 1.6), Player { feet, vy: 0.0, yaw: 0.0, pitch: 0.0, height: 1.75, ground: true }));
}

// Posicoes em pixels logicos, relativas ao tamanho da tela
fn button_pos(i: usize, s: Vec2) -> Vec2 {
    [vec2(s.x - 80.0, s.y - 90.0), vec2(s.x - 175.0, s.y - 60.0), vec2(150.0, s.y - 210.0), vec2(s.x - 80.0, s.y - 190.0), vec2(s.x - 80.0, 50.0)][i]
}

fn ui(mut cmd: Commands) {
    for (i, name) in BUTTONS.iter().enumerate() {
        cmd.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(80.0), height: Val::Px(56.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.4)), Btn(i), children![Text::new(*name)]));
    }
    cmd.spawn((Text::new(""), Node { position_type: PositionType::Absolute, left: Val::Px(40.0), top: Val::Px(16.0), ..default() }, Hud));
}

fn touch(touches: Res<Touches>, win: Single<&Window, With<PrimaryWindow>>, mut inp: ResMut<Input>, mut q: ResMut<Quality>,
    mut player: Single<&mut Player>, mut btns: Query<(&Btn, &mut Node)>) {
    let s = vec2(win.width(), win.height());
    for (b, mut n) in &mut btns { let p = button_pos(b.0, s) - vec2(40.0, 28.0); n.left = Val::Px(p.x); n.top = Val::Px(p.y); }
    for t in touches.iter_just_pressed() {
        let p = t.position();
        if let Some(i) = (0..5).find(|&i| button_pos(i, s).distance(p) < 48.0) {
            match i { 0 => inp.jump = true, 1 => inp.crouch = !inp.crouch, 2 => inp.sprint = !inp.sprint, 3 => inp.using = true, _ => q.0 = (q.0 + 1) % 4 }
        } else if p.x < s.x / 2.0 { if inp.stick.is_none() { inp.stick = Some((t.id(), p)); } }
        else if inp.look.is_none() { inp.look = Some(t.id()); }
    }
    inp.mv = Vec2::ZERO;
    if let Some((id, origin)) = inp.stick {
        match touches.get_pressed(id) { Some(t) => inp.mv = ((t.position() - origin) / 60.0).clamp_length_max(1.0), None => inp.stick = None }
    }
    if let Some(id) = inp.look {
        match touches.get_pressed(id) {
            Some(t) => { let d = t.delta() * 0.005; player.yaw -= d.x; player.pitch = (player.pitch - d.y).clamp(-1.4, 1.4); }
            None => inp.look = None,
        }
    }
}

fn hit(solids: &Solids, feet: Vec3, height: f32) -> Option<f32> {
    let (c, h) = (feet + Vec3::Y * height / 2.0, vec3(0.3, height / 2.0, 0.3));
    solids.0.iter().filter(|s| s.on && (c - s.c).abs().cmplt(h + s.h - Vec3::splat(0.001)).all())
        .map(|s| s.c.y + s.h.y).reduce(f32::max)
}

fn movement(time: Res<Time>, solids: Res<Solids>, mut inp: ResMut<Input>, mut p: Single<&mut Player>) {
    let dt = time.delta_secs();
    let want = if inp.crouch { 1.1 } else { 1.75 };
    if want < p.height || hit(&solids, p.feet, want).is_none() { p.height = want; }
    let speed = if p.height < 1.5 { 1.6 } else if inp.sprint { 6.0 } else { 3.2 };
    let dir = Quat::from_rotation_y(p.yaw) * vec3(inp.mv.x, 0.0, inp.mv.y) * speed * dt;
    for step in [vec3(dir.x, 0.0, 0.0), vec3(0.0, 0.0, dir.z)] {
        let next = p.feet + step;
        match hit(&solids, next, p.height) {
            None => p.feet = next,
            Some(top) => {
                let up = vec3(next.x, top, next.z);
                if p.ground && top - p.feet.y <= 0.35 && hit(&solids, up, p.height).is_none() { p.feet = up; }
            }
        }
    }
    if std::mem::take(&mut inp.jump) && p.ground { p.vy = 4.5; }
    p.vy -= 12.0 * dt;
    let next = p.feet + Vec3::Y * p.vy * dt;
    p.ground = false;
    match hit(&solids, next, p.height) {
        None => p.feet = next,
        Some(top) => { if p.vy < 0.0 { p.feet.y = top; p.ground = true; } p.vy = 0.0; }
    }
}

fn camera(cam: Single<(&Player, &mut Transform)>) {
    let (p, mut t) = cam.into_inner();
    t.translation = p.feet + Vec3::Y * (p.height - 0.15);
    t.rotation = Quat::from_euler(EulerRot::YXZ, p.yaw, p.pitch, 0.0);
}

fn ray(o: Vec3, d: Vec3, c: Vec3, h: Vec3) -> Option<f32> {
    let (a, b) = ((c - h - o) / d, (c + h - o) / d);
    let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
    (near <= far && far > 0.0).then_some(near.max(0.0))
}

fn interact(mut inp: ResMut<Input>, mut solids: ResMut<Solids>, mut stats: ResMut<Stats>, cam: Single<&Transform, With<Player>>,
    player: Single<&Player>, mut items: Query<(&Interact, &mut Visibility)>, mut lamps: Query<(&Lamp, &mut Visibility), Without<Interact>>) {
    if !std::mem::take(&mut inp.using) { return; }
    let (o, d) = (cam.translation, *cam.forward());
    let best = items.iter_mut().filter_map(|(i, v)| ray(o, d, i.c, i.h).filter(|&t| t < 3.0).map(|t| (t, i, v)))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((dist, item, mut vis)) = best else { stats.msg = "Nada para usar aqui".into(); return };
    let blocked = solids.0.iter().any(|s| s.on && s.c != item.c && ray(o, d, s.c, s.h).is_some_and(|t| t < dist - 0.05));
    if blocked { return; }
    match item.kind {
        Kind::Door(n) => {
            let open = solids.0[n].on;
            solids.0[n].on = !open;
            if !open && hit(&solids, player.feet, player.height).is_some() { solids.0[n].on = false; return; }
            *vis = if open { Visibility::Hidden } else { Visibility::Inherited };
            stats.msg = if open { "Porta aberta (mire no vao para fechar)" } else { "Porta fechada" }.into();
        }
        Kind::Switch(id) => for (l, mut v) in &mut lamps {
            if l.0 == id { *v = if *v == Visibility::Hidden { Visibility::Inherited } else { Visibility::Hidden }; }
        },
        Kind::Info(text) => stats.msg = text.into(),
    }
}

fn quality(q: Res<Quality>, cam: Single<(&mut Projection, &mut Msaa)>, mut sun: Single<&mut DirectionalLight>, mut decor: Query<&mut Visibility, With<Decor>>) {
    if !q.is_changed() { return; }
    let (_, far, shadows, aa) = PRESETS[q.0];
    let (mut proj, mut msaa) = cam.into_inner();
    if let Projection::Perspective(p) = &mut *proj { p.far = far; }
    *msaa = if aa { Msaa::Sample4 } else { Msaa::Off };
    sun.shadow_maps_enabled = shadows;
    for mut v in &mut decor { *v = if q.0 == 0 { Visibility::Hidden } else { Visibility::Inherited }; }
}

fn hud(time: Res<Time<Real>>, q: Res<Quality>, mut s: ResMut<Stats>, mut text: Single<&mut Text, With<Hud>>) {
    let dt = time.delta_secs();
    s.frames.push(dt * 1000.0);
    if s.frames.len() > 600 { s.frames.remove(0); }
    s.timer += dt;
    if s.timer < 0.5 { return; }
    s.timer = 0.0;
    let mut v = s.frames.clone();
    v.sort_by(f32::total_cmp);
    let avg = v.iter().sum::<f32>() / v.len() as f32;
    let pct = |p: f32| v[((v.len() - 1) as f32 * p) as usize];
    text.0 = format!("{:.0} FPS | p95 {:.1} ms | p99 {:.1} ms\n{}\n{}", 1000.0 / avg, pct(0.95), pct(0.99), PRESETS[q.0].0, s.msg);
}
