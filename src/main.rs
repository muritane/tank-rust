mod ai;
mod campaign;
mod game;
mod map;
mod tank;
use campaign::Session;
use game::{Ai, Dir, Game, Input, Status, STEP};
use macroquad::prelude::*;
use map::{Map, Shape, Segment, Tile, CELL, FOOTPRINT, H, HULL, W};
use rfd::FileDialog;
use tank::TankKind;

const OX: f32 = 16.;
const OY: f32 = 64.;
const SX: f32 = 760.;
const BG: Color = Color::new(0.055, 0.07, 0.075, 1.);
const PANEL: Color = Color::new(0.105, 0.13, 0.14, 1.);
const INK: Color = Color::new(0.88, 0.90, 0.84, 1.);
const MUTED: Color = Color::new(0.56, 0.64, 0.62, 1.);
const ACCENT: Color = Color::new(0.89, 0.75, 0.37, 1.);
fn conf() -> Conf {
    Conf {
        window_title: "Tank Rust | Arcade + Map Editor".into(),
        window_width: 1000,
        window_height: 680,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    }
}
fn txt(s: &str, x: f32, y: f32, size: f32, c: Color) {
    draw_text(s, x, y, size, c);
}
fn tile_graphic(t: Tile, x: f32, y: f32, s: f32, editor: bool) {
    let r = |a: f32, b: f32, w: f32, h: f32, c: Color| {
        draw_rectangle(x + a * s, y + b * s, w * s, h * s, c)
    };
    r(0., 0., 1., 1., Color::from_rgba(27, 34, 32, 255));
    if let Some((reinforced,hp))=t.wall_stage(){
        // Three visible states, with progressively deeper cracks and missing fragments.
        let (body,light,mortar)=if reinforced{
            (Color::from_rgba(115,132,147,255),Color::from_rgba(183,200,208,255),Color::from_rgba(48,58,66,255))
        }else{
            (Color::from_rgba(166,88,57,255),Color::from_rgba(219,133,88,255),Color::from_rgba(83,46,34,255))
        };
        r(0.02,0.02,0.96,0.96,mortar);
        for row in 0..3{
            let yy=0.035+row as f32*0.32;
            for col in 0..2{
                if hp==1&&((row==0&&col==1)||(row==2&&col==0)){continue;}
                let xx=0.035+col as f32*0.47;
                r(xx,yy,0.44,0.28,body);
                r(xx,yy,0.44,0.055,light);
            }
        }
        if reinforced{
            r(0.07,0.12,0.10,0.76,light);r(0.83,0.12,0.10,0.76,light);
        }
        if hp<=2{
            let crack=|a:f32,b:f32,c:f32,d:f32|draw_line(x+a*s,y+b*s,x+c*s,y+d*s,(s*0.075).max(1.),BG);
            crack(0.55,0.02,0.40,0.28);crack(0.40,0.28,0.62,0.53);crack(0.62,0.53,0.46,0.80);
            if hp==1{crack(0.46,0.80,0.56,0.99);crack(0.40,0.28,0.05,0.43);crack(0.62,0.53,0.98,0.40);}
        }
        return;
    }
    match t {
        Tile::Steel => {
            r(0.04, 0.04, 0.92, 0.92, Color::from_rgba(83, 101, 108, 255));
            r(0.11, 0.11, 0.78, 0.13, Color::from_rgba(163, 180, 181, 255));
            r(0.11, 0.25, 0.13, 0.64, Color::from_rgba(124, 145, 151, 255));
            r(0.29, 0.29, 0.59, 0.59, Color::from_rgba(103, 125, 133, 255));
        }
        Tile::Water => {
            r(0., 0., 1., 1., Color::from_rgba(29, 70, 94, 255));
            for i in 0..3 {
                let yy = 0.15 + i as f32 * 0.29;
                let xx = if i % 2 == 0 { 0.07 } else { 0.3 };
                r(xx, yy, 0.59, 0.06, Color::from_rgba(67, 137, 156, 255));
            }
        }
        Tile::Forest => {
            r(0., 0., 1., 1., Color::from_rgba(37, 71, 44, 255));
            for (a, b) in [(0.23, 0.23), (0.73, 0.31), (0.38, 0.72), (0.82, 0.83)] {
                draw_circle(
                    x + a * s,
                    y + b * s,
                    s * 0.22,
                    Color::from_rgba(64, 112, 62, 255),
                );
                draw_circle(
                    x + a * s - s * 0.04,
                    y + b * s - s * 0.06,
                    s * 0.11,
                    Color::from_rgba(89, 138, 70, 255),
                );
            }
        }
        Tile::Base => {
            r(0.1, 0.1, 0.8, 0.8, Color::from_rgba(103, 95, 60, 255));
            r(0.18, 0.18, 0.64, 0.64, ACCENT);
            r(0.25, 0.25, 0.50, 0.50, BG);
            draw_circle(x + s * 0.5, y + s * 0.5, s * 0.17, ACCENT);
        }
        Tile::Player | Tile::Enemy if editor => {
            let c = if t == Tile::Player {
                ACCENT
            } else {
                Color::from_rgba(215, 103, 84, 255)
            };
            draw_rectangle_lines(x + 2., y + 2., s - 4., s - 4., 2., c);
            txt(
                if t == Tile::Player { "P" } else { "E" },
                x + s * 0.28,
                y + s * 0.73,
                s * 0.72,
                c,
            );
        }
        _ => {}
    }
}
fn map_draw(m: &Map, editor: bool) {
    for y in 0..H {
        for x in 0..W {
            let t = m.raw((x, y));
            let xx = OX + x as f32 * CELL;
            let yy = OY + y as f32 * CELL;
            tile_graphic(
                if matches!(t, Tile::Base | Tile::Player | Tile::Enemy) {
                    Tile::Floor
                } else {
                    t
                },
                xx,
                yy,
                CELL,
                false,
            );
            if editor {
                draw_rectangle_lines(xx, yy, CELL, CELL, 0.65, Color::from_rgba(65, 77, 70, 110));
            }
        }
    }
    for segment in &m.segments{
        let (x,y)=segment.origin;let (w,h)=segment.shape.size();
        let tile=m.raw(segment.origin);
        if editor||tile.is_wall(){
            draw_rectangle_lines(OX+x as f32*CELL+0.5,OY+y as f32*CELL+0.5,w as f32*CELL-1.,h as f32*CELL-1.,if editor{1.5}else{1.},Color::from_rgba(12,18,19,200));
        }
    }
    for (x, y) in m.find(Tile::Base) {
        tile_graphic(
            Tile::Base,
            OX + x as f32 * CELL,
            OY + y as f32 * CELL,
            FOOTPRINT as f32 * CELL,
            false,
        );
    }
    for t in [Tile::Player, Tile::Enemy] {
        for (x, y) in m.find(t) {
            let px = OX + x as f32 * CELL;
            let py = OY + y as f32 * CELL;
            if editor {
                tile_graphic(t, px, py, FOOTPRINT as f32 * CELL, true);
            } else {
                draw_rectangle_lines(
                    px + 1.,
                    py + 1.,
                    FOOTPRINT as f32 * CELL - 2.,
                    FOOTPRINT as f32 * CELL - 2.,
                    1.,
                    Color::from_rgba(82, 96, 88, 145),
                );
            }
        }
    }
    draw_rectangle_lines(
        OX - 1.,
        OY - 1.,
        W as f32 * CELL + 2.,
        H as f32 * CELL + 2.,
        1.,
        MUTED,
    );
}
fn tank_sprite(p:Vec2,dir:Dir,kind:TankKind,friendly:bool,scale:f32)->Color{
    let d=dir.vec();let side=vec2(-d.y,d.x);
    let c = match (kind, friendly) {
        (TankKind::Standard, true) => ACCENT,
        (TankKind::Scout, true) => Color::from_rgba(111, 194, 181, 255),
        (TankKind::Heavy, true) => Color::from_rgba(154, 176, 107, 255),
        (TankKind::Assault, true) => Color::from_rgba(229, 161, 75, 255),
        (TankKind::Standard, false) => Color::from_rgba(190, 92, 76, 255),
        (TankKind::Scout, false) => Color::from_rgba(227, 151, 107, 255),
        (TankKind::Heavy, false) => Color::from_rgba(150, 124, 159, 255),
        (TankKind::Assault, false) => Color::from_rgba(214, 74, 95, 255),
    };

    for a in [-12.,12.] {
        let q=p+side*(a*scale);
        let(w,h)=if d.x==0.{(8.*scale,32.*scale)}else{(32.*scale,8.*scale)};
        draw_rectangle(q.x-w/2.,q.y-h/2.,w,h,Color::from_rgba(13,17,16,255));
        for b in [-12.,-7.,-2.,3.,8.,13.] {
            let q=q+d*(b*scale);
            draw_line(q.x-side.x*3.*scale,q.y-side.y*3.*scale,q.x+side.x*3.*scale,q.y+side.y*3.*scale,scale,MUTED);
        }
    }
    let(w,h)=if d.x==0.{(17.*scale,29.*scale)}else{(29.*scale,17.*scale)};
    draw_rectangle(p.x-w/2.,p.y-h/2.,w,h,c);
    draw_rectangle_lines(p.x-w/2.,p.y-h/2.,w,h,scale,BG);
    let radius=if kind==TankKind::Heavy{8.*scale}else{6.5*scale};
    draw_circle(p.x,p.y,radius,c);draw_circle_lines(p.x,p.y,radius,scale,BG);
    let barrel=if kind.specs().siege{6.5*scale}else{4.*scale};
    draw_line(p.x,p.y,p.x+d.x*16.*scale,p.y+d.y*16.*scale,barrel,c);
    // Distinct double muzzle marking for siege tanks, independent of hull armor.
    if kind.specs().siege {
        let q=p+d*13.*scale;
        draw_line(q.x-side.x*4.*scale,q.y-side.y*4.*scale,q.x+side.x*4.*scale,q.y+side.y*4.*scale,2.*scale,BG);
    }
    draw_circle(p.x,p.y,2.*scale,BG);
    c
}
fn tank_draw(t:&game::Tank,friendly:bool){
    let p=t.center()+vec2(OX,OY);
    let c=tank_sprite(p,t.dir,t.kind,friendly,HULL as f32/32.);
    if t.shield>0{draw_circle_lines(p.x,p.y,HULL as f32*0.67,1.5,SKYBLUE);}
    if t.hp<t.kind.specs().hp||t.kind==TankKind::Heavy{
        let width=HULL as f32-5.;let y=p.y-HULL as f32/2.-5.;
        draw_rectangle(p.x-width/2.,y,width,4.,BG);
        draw_rectangle(p.x-width/2.,y,width*t.hp as f32/t.kind.specs().hp as f32,4.,c);
    }
}
fn button(label: &str, x: f32, y: f32, w: f32, h: f32, selected: bool) -> bool {
    let r = Rect::new(x, y, w, h);
    let (mx, my) = mouse_position();
    let hot = r.contains(vec2(mx, my));
    draw_rectangle(
        x,
        y,
        w,
        h,
        if selected {
            Color::from_rgba(75, 70, 44, 255)
        } else if hot {
            Color::from_rgba(54, 66, 66, 255)
        } else {
            Color::from_rgba(37, 48, 48, 255)
        },
    );
    draw_rectangle_lines(
        x,
        y,
        w,
        h,
        1.,
        if selected {
            ACCENT
        } else {
            Color::from_rgba(72, 88, 84, 255)
        },
    );
    txt(label, x + 9., y + h / 2. + 6., 18., INK);
    hot && is_mouse_button_pressed(MouseButton::Left)
}
fn input() -> Input {
    let dir = if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
        Some(Dir::Up)
    } else if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        Some(Dir::Right)
    } else if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
        Some(Dir::Down)
    } else if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
        Some(Dir::Left)
    } else {
        None
    };
    Input {
        dir,
        fire: is_key_down(KeyCode::Space),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Play,
    Editor,
    Garage,
    Settings,
    Roster,
}
#[derive(Clone, Copy)]
struct Settings {
    ai: Ai,
    speed: f32,
    debug: bool,
    friendly_fire: bool,
    allies: u8,
    allied_view: bool,
    show_all_tanks: bool,
    reveal_pickups: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            ai: Ai::Sweep,
            speed: 1.,
            debug: false,
            friendly_fire: false,
            allies: 0,
            allied_view: false,
            show_all_tanks: true,
            reveal_pickups: true,
        }
    }
}
fn pick_map(save: bool) -> Option<std::path::PathBuf> {
    let d = FileDialog::new().add_filter("Tank Rust map", &["map"]);
    if save {
        d.set_file_name("level.map").save_file()
    } else {
        d.pick_file()
    }
}
fn pick_save(save: bool) -> Option<std::path::PathBuf> {
    let d = FileDialog::new().add_filter("Tank Rust campaign save", &["json"]);
    if save {
        d.set_file_name("campaign-save.json").save_file()
    } else {
        d.pick_file()
    }
}
fn save_session(session: &mut Option<Session>, settings: Settings, msg: &mut String) {
    if let Some(s) = session.as_mut() {
        s.set_defaults(settings.ai, settings.speed, settings.debug);
        s.allied_view = settings.allied_view;
        s.show_all_tanks = settings.show_all_tanks;
        s.reveal_pickups = settings.reveal_pickups;
        s.game.friendly_fire = settings.friendly_fire;
        s.game.set_allies(settings.allies);
        if let Some(path) = pick_save(true) {
            *msg = match s.save(&path) {
                Ok(()) => format!("Saved {}", path.display()),
                Err(e) => e,
            };
        }
    } else {
        *msg = "No campaign to save".into();
    }
}
fn load_session(session: &mut Option<Session>, settings: &mut Settings, msg: &mut String) -> bool {
    let Some(path) = pick_save(false) else {
        return false;
    };
    match Session::load(&path) {
        Ok(s) => {
            *settings = Settings {
                ai: s.game.ai,
                speed: s.speed,
                debug: s.debug,
                friendly_fire: s.game.friendly_fire,
                allies: s.game.ally_count,
                allied_view: s.allied_view,
                show_all_tanks: s.show_all_tanks,
                reveal_pickups: s.reveal_pickups,
            };
            *session = Some(s);
            *msg = "Campaign restored (paused)".into();
            true
        }
        Err(e) => {
            *msg = e;
            false
        }
    }
}
fn new_session(
    s: Result<Session, String>,
    session: &mut Option<Session>,
    settings: Settings,
    msg: &mut String,
) -> bool {
    match s {
        Ok(mut s) => {
            s.set_defaults(settings.ai, settings.speed, settings.debug);
            s.allied_view = settings.allied_view;
            s.show_all_tanks = settings.show_all_tanks;
            s.reveal_pickups = settings.reveal_pickups;
            s.game.friendly_fire = settings.friendly_fire;
            s.game.set_allies(settings.allies);
            *session = Some(s);
            *msg = "New campaign ready (paused)".into();
            true
        }
        Err(e) => {
            *msg = e;
            false
        }
    }
}
fn active<'a>(
    session: &'a mut Option<Session>,
    practice: &'a mut Option<Game>,
    is_practice: bool,
) -> Option<&'a mut Game> {
    if is_practice {
        practice.as_mut()
    } else {
        session.as_mut().map(|s| &mut s.game)
    }
}
fn slider(x: f32, y: f32, w: f32, value: &mut f32) {
    let (mx, my) = mouse_position();
    if Rect::new(x - 8., y - 15., w + 16., 30.).contains(vec2(mx, my))
        && is_mouse_button_down(MouseButton::Left)
    {
        *value = ((0.25 + (mx - x).clamp(0., w) / w * 2.75) * 4.).round() / 4.;
    }
    draw_rectangle(x, y - 2., w, 4., MUTED);
    let p = x + (*value - 0.25) / 2.75 * w;
    draw_circle(p, y, 8., ACCENT);
}
/// A dropdown with reserved space below it, so choices never overlap other controls.
fn dropdown(
    id: &'static str,
    open: &mut Option<&'static str>,
    labels: &[&str],
    selected: usize,
    x: f32,
    y: f32,
    w: f32,
) -> Option<usize> {
    if button(
        &format!("{}  v", labels[selected]),
        x,
        y,
        w,
        34.,
        *open == Some(id),
    ) {
        *open = if *open == Some(id) { None } else { Some(id) };
        return None;
    }
    if *open == Some(id) {
        for (i, label) in labels.iter().enumerate() {
            if button(label, x, y + 36. + i as f32 * 32., w, 30., i == selected) {
                *open = None;
                return Some(i);
            }
        }
    }
    None
}
fn adjust(value: &mut u32, step: u32, min: u32, max: u32, x: f32, y: f32) {
    if button("-", x, y, 36., 32., false) {
        *value = value.saturating_sub(step).max(min);
    }
    txt(&value.to_string(), x + 48., y + 23., 22., INK);
    if button("+", x + 154., y, 36., 32., false) {
        *value = value.saturating_add(step).min(max);
    }
}
fn garage_draw(g: &mut Game, msg: &mut String) {
    txt("TANK GARAGE", OX + 12., 104., 32., ACCENT);
    txt(
        &format!("Credits: {}    Active tank: {}", g.credits, g.kind.name()),
        OX + 12.,
        139.,
        25.,
        INK,
    );
    txt(
        if g.can_buy() {
            "Buy a replacement before deployment or after destruction."
        } else {
            "Tank purchases locked during battle."
        },
        OX + 12.,
        167.,
        19.,
        MUTED,
    );
    for (i, k) in TankKind::ALL.into_iter().enumerate() {
        let x = OX + 12. + (i % 2) as f32 * 360.;
        let y = 186. + (i / 2) as f32 * 174.;
        let spec = k.specs();
        draw_rectangle(x, y, 344., 160., PANEL);
        draw_rectangle_lines(
            x,
            y,
            344.,
            160.,
            1.,
            if g.kind == k { ACCENT } else { MUTED },
        );
        txt(k.name(), x + 12., y + 30., 26., INK);
        txt(
            &format!("Armor {} / Dmg {} / {}",spec.hp,spec.damage,if spec.siege{"Siege"}else{"Standard cannon"}),
            x + 12.,
            y + 56.,
            19.,
            MUTED,
        );
        txt(
            &format!(
                "Move {}  /  Shell {} px/s",
                spec.speed, spec.projectile_speed
            ),
            x + 12.,
            y + 80.,
            19.,
            MUTED,
        );
        txt(
            &format!(
                "Reload {:.2}s  /  Bounty {}",
                spec.reload as f32 / 120.,
                spec.bounty
            ),
            x + 12.,
            y + 104.,
            18.,
            MUTED,
        );
        let label = if g.kind == k {
            "ACTIVE".into()
        } else if k == TankKind::Standard {
            "FREE REPLACEMENT".into()
        } else {
            format!("BUY  /  {}", spec.price)
        };
        if button(&label, x + 12., y + 116., 240., 32., g.kind == k) && g.can_buy() {
            *msg = match g.buy(k) {
                Ok(()) => format!("Active tank: {}", k.name()),
                Err(e) => e,
            };
        }
    }
}
#[macroquad::main(conf)]
async fn main() {
    let mut m = Map::default_map();
    let mut session: Option<Session> = None;
    let mut practice: Option<Game> = None;
    let mut screen = Screen::Menu;
    let mut is_practice = false;
    let mut settings = Settings::default();
    let mut settings_back = Screen::Menu;
    let mut brush = Tile::Brick;
    let mut brush_shape = Shape::Horizontal;
    let mut msg = String::new();
    let mut accumulator = 0.;
    let mut paused = true;
    let mut open = None;
    let mut roster_kind = 0usize;
    let mut roster_count = 1u32;
    loop {
        let previous_screen = screen;
        if is_key_pressed(KeyCode::Escape) {
            screen = match screen {
                Screen::Play => {
                    if is_practice {
                        Screen::Editor
                    } else {
                        Screen::Menu
                    }
                }
                Screen::Garage => Screen::Play,
                Screen::Settings => settings_back,
                Screen::Roster => Screen::Editor,
                _ => Screen::Menu,
            };
            paused = true;
            open = None;
        }
        clear_background(BG);
        txt("TANK / RUST", OX, 37., 34., ACCENT);
        txt("ARCADE ENGINE   /   PROTOTYPE 05", 266., 35., 18., MUTED);
        draw_rectangle(SX, OY, 224., 560., PANEL);
        match screen {
            Screen::Menu => {
                txt("CAMPAIGN COMMAND", 48., 121., 34., ACCENT);
                txt(
                    "Defend the headquarters. Earn credits. Replace your tank.",
                    48.,
                    156.,
                    22.,
                    MUTED,
                );
                if button("CONTINUE", 48., 194., 340., 48., false)
                    && (session.is_some() || load_session(&mut session, &mut settings, &mut msg))
                {
                    screen = Screen::Play;
                    is_practice = false;
                    paused = true;
                }
                if button(
                    "NEW GAME  /  BUILT-IN CAMPAIGN",
                    48.,
                    252.,
                    340.,
                    48.,
                    false,
                ) && new_session(Session::bundled(), &mut session, settings, &mut msg)
                {
                    screen = Screen::Play;
                    is_practice = false;
                    paused = true;
                }
                if button("OPEN CAMPAIGN FILE", 48., 310., 340., 48., false) {
                    if let Some(path) = FileDialog::new()
                        .add_filter("Campaign manifest", &["json"])
                        .pick_file()
                    {
                        if new_session(
                            Session::from_manifest(&path),
                            &mut session,
                            settings,
                            &mut msg,
                        ) {
                            screen = Screen::Play;
                            is_practice = false;
                            paused = true;
                        }
                    }
                }
                if button("LOAD SAVED GAME", 48., 368., 340., 48., false)
                    && load_session(&mut session, &mut settings, &mut msg)
                {
                    screen = Screen::Play;
                    is_practice = false;
                    paused = true;
                }
                if button("SETTINGS", 48., 426., 340., 48., false) {
                    settings_back = Screen::Menu;
                    screen = Screen::Settings;
                }
                if button("MAP EDITOR", 48., 484., 340., 48., false) {
                    screen = Screen::Editor;
                }
                if button("EXIT", 48., 542., 340., 48., false) {
                    break;
                }
                if let Some(s) = session.as_ref() {
                    txt("CURRENT CAMPAIGN", 432., 222., 23., ACCENT);
                    txt(&s.name, 432., 254., 22., INK);
                    txt(
                        &format!("Mission {} / {}", s.index + 1, s.count()),
                        432.,
                        282.,
                        20.,
                        MUTED,
                    );
                    txt(
                        &format!("Credits: {}", s.game.credits),
                        432.,
                        310.,
                        20.,
                        MUTED,
                    );
                    if button("SAVE CURRENT GAME", 432., 344., 270., 38., false) {
                        save_session(&mut session, settings, &mut msg);
                    }
                    txt(
                        "New game replaces the current session.",
                        432.,
                        410.,
                        17.,
                        MUTED,
                    );
                    txt("Save first if you want to keep it.", 432., 435., 17., MUTED);
                }
            }
            Screen::Settings => {
                txt("SETTINGS", 48., 115., 32., ACCENT);
                txt("Enemy behavior", 48., 156., 22., INK);
                let labels = Ai::ALL.map(Ai::name);
                let ix = Ai::ALL.iter().position(|&a| a == settings.ai).unwrap_or(0);
                if let Some(i) = dropdown("ai", &mut open, &labels, ix, 48., 170., 280.) {
                    settings.ai = Ai::ALL[i];
                }
                txt("HQ assault: locate and attack HQ.", 370., 192., 20., MUTED);
                txt("Sweep: explore unknown terrain.", 370., 225., 20., MUTED);
                txt(
                    "Hunt: pursue last observed hostile.",
                    370.,
                    258.,
                    20.,
                    MUTED,
                );
                txt(
                    &format!("Simulation speed: {:.2}x", settings.speed),
                    48.,
                    348.,
                    23.,
                    INK,
                );
                slider(60., 380., 320., &mut settings.speed);
                if button(
                    if settings.debug {
                        "AI overlay: ON"
                    } else {
                        "AI overlay: OFF"
                    },
                    48.,
                    420.,
                    280.,
                    38.,
                    settings.debug,
                ) {
                    settings.debug = !settings.debug;
                }
                txt(
                    "Fog, remembered terrain, contacts and movement targets.",
                    370.,
                    443.,
                    18.,
                    MUTED,
                );
                if button(
                    if settings.allied_view {
                        "Overlay: ALLIED TEAM"
                    } else {
                        "Overlay: ENEMY TEAM"
                    },
                    48.,
                    464.,
                    280.,
                    34.,
                    settings.allied_view,
                ) {
                    settings.allied_view = !settings.allied_view;
                }
                if button(
                    if settings.friendly_fire {
                        "Friendly damage: ON"
                    } else {
                        "Friendly damage: OFF"
                    },
                    370.,
                    310.,
                    290.,
                    36.,
                    settings.friendly_fire,
                ) {
                    settings.friendly_fire = !settings.friendly_fire;
                }
                txt(
                    "Friendly tanks always block shells.",
                    370.,
                    371.,
                    17.,
                    MUTED,
                );
                txt("AI allies (next deployment)", 370., 402., 20., INK);
                let ally_labels = ["Solo", "1 allied tank", "2 allied tanks"];
                if let Some(i) = dropdown(
                    "allies",
                    &mut open,
                    &ally_labels,
                    settings.allies as usize,
                    370.,
                    455.,
                    290.,
                ) {
                    settings.allies = i as u8;
                }
                if button(
                    if settings.show_all_tanks {
                        "Fog tanks: SHOW ALL"
                    } else {
                        "Fog tanks: VISIBLE ONLY"
                    },
                    48.,
                    506.,
                    280.,
                    34.,
                    settings.show_all_tanks,
                ) {
                    settings.show_all_tanks = !settings.show_all_tanks;
                }
                if button(
                    if settings.reveal_pickups {"Pickups: REVEALED"} else {"Pickups: HIDDEN"},
                    682., 310., 286., 36., settings.reveal_pickups,
                ) {
                    settings.reveal_pickups = !settings.reveal_pickups;
                }
                txt("Show the replacement tank", 682., 369., 17., MUTED);
                if button("BACK", 48., 570., 200., 42., false) {
                    screen = settings_back;
                    open = None;
                }
            }
            Screen::Play => {
                if is_key_pressed(KeyCode::P) {
                    paused = !paused;
                }
                let garage_key = is_key_pressed(KeyCode::F3);
                if is_key_pressed(KeyCode::F4) {
                    settings_back = Screen::Play;
                    screen = Screen::Settings;
                    paused = true;
                }
                let mut save = false;
                let mut advance = false;
                let campaign_title = session
                    .as_ref()
                    .map(|s| format!("MISSION {} / {}", s.index + 1, s.count()))
                    .unwrap_or_default();
                let has_next = session.as_ref().is_some_and(|s| s.index + 1 < s.count());
                if let Some(g) = active(&mut session, &mut practice, is_practice) {
                    g.ai = settings.ai;
                    g.friendly_fire = settings.friendly_fire;
                    g.set_allies(settings.allies);
                    if garage_key {
                        if g.can_buy() {
                            screen = Screen::Garage;
                            paused = true;
                        } else {
                            msg = "Garage locked until death or mission end".into();
                        }
                    }
                    if !paused && screen == Screen::Play {
                        accumulator =
                            (accumulator + get_frame_time().min(0.1) * settings.speed).min(0.35);
                        let controls = input();
                        while accumulator >= STEP {
                            let alive = g.player.is_some();
                            g.update(controls, STEP);
                            accumulator -= STEP;
                            if alive && g.player.is_none() {
                                paused = true;
                                accumulator = 0.;
                                msg = if g.lives > 0 {
                                    "Tank destroyed. F3 to buy, P to deploy."
                                } else {
                                    "No lives remaining."
                                }
                                .into();
                                break;
                            }
                            if g.status != Status::Playing {
                                paused = true;
                                accumulator = 0.;
                                break;
                            }
                        }
                    } else {
                        accumulator = 0.;
                    }
                    map_draw(&g.map, false);
                    if settings.debug {
                        let k = if settings.allied_view {
                            &g.allied_knowledge
                        } else {
                            &g.enemy_knowledge
                        };
                        for y in 0..H {
                            for x in 0..W {
                                let i = y * W + x;
                                let px = OX + x as f32 * CELL;
                                let py = OY + y as f32 * CELL;
                                if let Some(tile) = k.tile((x, y)) {
                                    tile_graphic(tile, px, py, CELL, false);
                                    let col =
                                        if g.tick().saturating_add(1).saturating_sub(k.seen[i])
                                            <= 12
                                        {
                                            Color::from_rgba(73, 175, 215, 60)
                                        } else {
                                            Color::from_rgba(16, 35, 48, 125)
                                        };
                                    draw_rectangle(px, py, CELL, CELL, col);
                                } else {
                                    draw_rectangle(
                                        px,
                                        py,
                                        CELL,
                                        CELL,
                                        Color::from_rgba(4, 8, 12, 255),
                                    );
                                }
                            }
                        }
                        // Keep the objective visible without writing it into AI memory.
                        if g.base_alive {
                            for (x, y) in g.map.find(Tile::Base) {
                                let px = OX + x as f32 * CELL;
                                let py = OY + y as f32 * CELL;
                                tile_graphic(Tile::Base, px, py, FOOTPRINT as f32 * CELL, false);
                                draw_rectangle_lines(px, py, FOOTPRINT as f32 * CELL, FOOTPRINT as f32 * CELL, 1.5, ACCENT);
                            }
                        }
                        if let Some((x, y)) = k.recent_contact(g.tick()) {
                            let q =
                                vec2(OX + (x as f32 + 0.5) * CELL, OY + (y as f32 + 0.5) * CELL);
                            draw_circle_lines(q.x, q.y, 9., 2., ORANGE);
                        }
                        let team = if settings.allied_view {
                            &g.allies
                        } else {
                            &g.enemies
                        };
                        for e in team {
                            let p = e.center() + vec2(OX, OY);
                            let d = e.dir.vec();
                            let side = vec2(-d.y, d.x);
                            let front = p + d * ai::FRONT as f32;
                            let l = p + d * (ai::SIDE as f32) + side * ai::SIDE as f32;
                            let r = p + d * (ai::SIDE as f32) - side * ai::SIDE as f32;
                            draw_line(p.x, p.y, l.x, l.y, 1., SKYBLUE);
                            draw_line(p.x, p.y, r.x, r.y, 1., SKYBLUE);
                            draw_line(p.x, p.y, front.x, front.y, 1., SKYBLUE);
                            if let Some((x, y)) = e.target {
                                let q =
                                    vec2(OX + x as f32 * CELL + HULL as f32/2., OY + y as f32 * CELL + HULL as f32/2.);
                                draw_line(p.x, p.y, q.x, q.y, 2., GREEN);
                                draw_circle_lines(q.x, q.y, 5., 1.5, GREEN);
                            }
                        }
                    }
                    let show_all = !settings.debug || settings.show_all_tanks;
                    // Mystery crates are deliberately marked for the human in the normal
                    // view. Restricted fog mode shows them only when currently detected.
                    for pickup in &g.pickups{
                        let (x,y)=map::anchor(pickup.cell);
                        let local=vec2((x+HULL/2) as f32,(y+HULL/2) as f32);
                        let visible=show_all||if settings.allied_view{
                            g.player.iter().chain(g.allies.iter()).any(|t|ai::in_cone(t,local)&&ai::visible(&g.map,t.center(),local,false))
                        }else{
                            g.enemies.iter().any(|t|ai::in_cone(t,local)&&ai::visible(&g.map,t.center(),local,false))
                        };
                        if visible{
                            let p=local+vec2(OX,OY);let size=HULL as f32*0.82;
                            draw_rectangle(p.x-size/2.,p.y-size/2.,size,size,Color::from_rgba(34,70,78,255));
                            draw_rectangle_lines(p.x-size/2.,p.y-size/2.,size,size,2.,SKYBLUE);
                            draw_rectangle_lines(p.x-size/2.+4.,p.y-size/2.+4.,size-8.,size-8.,1.,ACCENT);
                            if settings.reveal_pickups {
                                tank_sprite(p+vec2(0.,-5.),Dir::Up,pickup.kind,true,0.82);
                                let label=pickup.kind.name();
                                let w=measure_text(label,None,13,1.).width;
                                txt(label,p.x-w/2.,p.y+size/2.-3.,13.,INK);
                            }else{
                                let w=measure_text("?",None,32,1.).width;
                                txt("?",p.x-w/2.,p.y+11.,32.,ACCENT);
                            }
                        }
                    }
                    if let Some(p) = &g.player {
                        if g.tank_visible(p, true, settings.allied_view, show_all) {
                            tank_draw(p, true);
                        }
                    }
                    for a in &g.allies {
                        if g.tank_visible(a, true, settings.allied_view, show_all) {
                            tank_draw(a, true);
                            let p = a.center() + vec2(OX, OY);
                            draw_circle_lines(p.x,p.y,HULL as f32*0.63,1.5,SKYBLUE);
                        }
                    }
                    for e in &g.enemies {
                        if g.tank_visible(e, false, settings.allied_view, show_all) {
                            tank_draw(e, false);
                        }
                    }
                    for b in &g.bullets {
                        let p = b.pos + vec2(OX, OY);
                        draw_circle(
                            p.x,
                            p.y,
                            if b.siege { 4.5 } else if b.damage > 1 { 3.5 } else { 2.8 },
                            if b.friendly { YELLOW } else { ORANGE },
                        );
                    }
                    if !settings.debug {
                        for (x, y) in g.map.find(Tile::Forest) {
                            draw_rectangle(
                                OX + x as f32 * CELL,
                                OY + y as f32 * CELL,
                                CELL,
                                CELL,
                                Color::from_rgba(35, 88, 39, 125),
                            );
                        }
                    }
                    txt(
                        if is_practice {
                            "PRACTICE"
                        } else {
                            &campaign_title
                        },
                        SX + 14.,
                        94.,
                        23.,
                        ACCENT,
                    );
                    txt(
                        &format!("Tank: {}", g.kind.name()),
                        SX + 14.,
                        123.,
                        20.,
                        INK,
                    );
                    txt(
                        &format!(
                            "Lives {} / Armor {}",
                            g.lives,
                            g.player.as_ref().map_or(0, |p| p.hp)
                        ),
                        SX + 14.,
                        151.,
                        20.,
                        INK,
                    );
                    txt(
                        &format!(
                            "Hostiles {} / Allies {}",
                            g.total_enemies - g.kills,
                            g.allies.len()
                        ),
                        SX + 14.,
                        178.,
                        19.,
                        INK,
                    );
                    txt(
                        &format!("Credits: {}", g.credits),
                        SX + 14.,
                        205.,
                        22.,
                        ACCENT,
                    );
                    txt(
                        if g.base_alive {
                            "HQ ONLINE"
                        } else {
                            "HQ DESTROYED"
                        },
                        SX + 14.,
                        233.,
                        20.,
                        if g.base_alive { GREEN } else { RED },
                    );
                    if button(
                        if paused { "PLAY  /  P" } else { "PAUSE  /  P" },
                        SX + 12.,
                        248.,
                        200.,
                        34.,
                        paused,
                    ) {
                        paused = !paused;
                    }
                    txt(
                        &format!("Time {:.2}x", settings.speed),
                        SX + 14.,
                        310.,
                        20.,
                        INK,
                    );
                    slider(SX + 22., 332., 180., &mut settings.speed);
                    if button(
                        if g.can_buy() {
                            "F3 / GARAGE"
                        } else {
                            "GARAGE LOCKED"
                        },
                        SX + 12.,
                        350.,
                        200.,
                        32.,
                        false,
                    ) {
                        if g.can_buy() {
                            screen = Screen::Garage;
                            paused = true;
                        } else {
                            msg = "Garage locked until death or mission end".into();
                        }
                    }
                    if button("F4 / SETTINGS", SX + 12., 388., 200., 32., false) {
                        settings_back = Screen::Play;
                        screen = Screen::Settings;
                        paused = true;
                    }
                    if !is_practice && button("SAVE GAME", SX + 12., 426., 200., 32., false) {
                        paused = true;
                        save = true;
                    }
                    if g.status == Status::Won
                        && !is_practice
                        && has_next
                        && button("NEXT MISSION", SX + 12., 464., 200., 32., false)
                    {
                        advance = true;
                        paused = true;
                    }
                    if button(
                        if is_practice {
                            "BACK TO EDITOR"
                        } else {
                            "MAIN MENU"
                        },
                        SX + 12.,
                        578.,
                        200.,
                        34.,
                        false,
                    ) {
                        screen = if is_practice {
                            Screen::Editor
                        } else {
                            Screen::Menu
                        };
                        paused = true;
                    }
                    if let Some((kind,_))=g.last_player_change.filter(|&(_,at)|g.tick().saturating_sub(at)<360){
                        txt("MYSTERY TRANSFORM",SX+14.,532.,18.,SKYBLUE);
                        txt(kind.name(),SX+14.,556.,22.,ACCENT);
                    }
                    if g.status != Status::Playing {
                        let s = if g.status == Status::Lost {
                            "MISSION FAILED"
                        } else if is_practice || has_next {
                            "MISSION COMPLETE"
                        } else {
                            "CAMPAIGN COMPLETE"
                        };
                        draw_rectangle(
                            OX + 110.,
                            OY + 205.,
                            500.,
                            126.,
                            Color::from_rgba(10, 15, 16, 235),
                        );
                        draw_rectangle_lines(OX + 110., OY + 205., 500., 126., 2., ACCENT);
                        let w = measure_text(s, None, 36, 1.).width;
                        txt(s, OX + 360. - w / 2., OY + 255., 36., ACCENT);
                        txt("Use the menu at the right", OX + 252., OY + 294., 21., INK);
                    } else if paused {
                        draw_rectangle(
                            OX + 250.,
                            OY + 236.,
                            220.,
                            62.,
                            Color::from_rgba(10, 15, 16, 220),
                        );
                        txt("PAUSED  /  P", OX + 270., OY + 275., 28., ACCENT);
                    }
                } else {
                    screen = Screen::Menu;
                }
                if save {
                    save_session(&mut session, settings, &mut msg);
                }
                if advance {
                    if let Some(s) = session.as_mut() {
                        match s.advance() {
                            Ok(()) => {
                                s.game.set_allies(settings.allies);
                                s.game.friendly_fire = settings.friendly_fire;
                                msg = "Next mission ready".into();
                                accumulator = 0.;
                            }
                            Err(e) => msg = e,
                        }
                    }
                }
            }
            Screen::Garage => {
                if let Some(g) = active(&mut session, &mut practice, is_practice) {
                    garage_draw(g, &mut msg);
                }
                if button("BACK TO BATTLE", SX + 12., 536., 200., 34., false) {
                    screen = Screen::Play;
                    paused = true;
                }
                if button("MAIN MENU", SX + 12., 578., 200., 34., false) {
                    screen = Screen::Menu;
                }
            }
            Screen::Editor => {
                let keys = [
                    KeyCode::Key1,
                    KeyCode::Key2,
                    KeyCode::Key3,
                    KeyCode::Key4,
                    KeyCode::Key5,
                    KeyCode::Key6,
                    KeyCode::Key7,
                    KeyCode::Key8,
                    KeyCode::Key9,
                ];
                for (i, key) in keys.into_iter().enumerate() {
                    if is_key_pressed(key) {
                        brush = Tile::ALL[i];
                    }
                }
                if is_key_pressed(KeyCode::Tab){brush_shape=brush_shape.next();}
                let is_object=matches!(brush,Tile::Base|Tile::Player|Tile::Enemy);
                let shape=if is_object{Shape::Square}else{brush_shape};
                let (mx,my)=mouse_position();
                if let Some(c)=game::cell_at(vec2(mx-OX,my-OY)){
                    if is_mouse_button_down(MouseButton::Right){
                        m.paint(c,Tile::Floor,shape);
                    }else if is_mouse_button_down(MouseButton::Left){
                        if brush==Tile::Floor{m.paint(c,brush,shape);}
                        else if !is_object||is_mouse_button_pressed(MouseButton::Left){
                            let at=if is_object{c}else{shape.snap(c)};
                            m.paint(at,brush,shape);
                        }
                    }
                }
                map_draw(&m,true);
                if let Some(c)=game::cell_at(vec2(mx-OX,my-OY)){
                    let segment=if brush==Tile::Floor{
                        m.segment_at(c).unwrap_or(Segment{origin:Shape::Square.snap(c),shape:Shape::Square})
                    }else{Segment{origin:if is_object{c}else{shape.snap(c)},shape}};
                    if segment.in_bounds(){
                        let (x,y)=segment.origin;let(w,h)=segment.shape.size();
                        draw_rectangle_lines(OX+x as f32*CELL+1.,OY+y as f32*CELL+1.,w as f32*CELL-2.,h as f32*CELL-2.,2.,ACCENT);
                    }
                }
                txt("MAP WORKSHOP", SX + 14., 92., 23., ACCENT);
                txt("Terrain segments / 3x3 objects", SX + 14., 116., 15., MUTED);
                for (i, t) in Tile::ALL.into_iter().enumerate() {
                    let y = 128. + i as f32 * 24.;
                    if button(
                        &format!("{}  {}", i + 1, t.name()),
                        SX + 12.,
                        y,
                        200.,
                        23.,
                        brush == t,
                    ) {
                        brush = t;
                    }
                    tile_graphic(t, SX + 185., y + 4., 17., true);
                }
                if button(&format!("TAB / SHAPE: {}",shape.label()),SX+12.,346.,200.,26.,false){
                    brush_shape=brush_shape.next();
                }
                if button("F5 / PLAYTEST", SX + 12., 378., 200., 30., false)
                    || is_key_pressed(KeyCode::F5)
                {
                    match Game::new(m.clone(), TankKind::Standard) {
                        Ok(mut g) => {
                            g.ai = settings.ai;
                            g.friendly_fire = settings.friendly_fire;
                            g.set_allies(settings.allies);
                            practice = Some(g);
                            is_practice = true;
                            screen = Screen::Play;
                            paused = true;
                        }
                        Err(e) => msg = e,
                    }
                }
                if button("F6 / SAVE AS", SX + 12., 412., 200., 30., false)
                    || is_key_pressed(KeyCode::F6)
                {
                    if let Some(p) = pick_map(true) {
                        msg = match m.save(&p) {
                            Ok(()) => format!("Saved {}", p.display()),
                            Err(e) => e,
                        };
                    }
                }
                if button("F7 / OPEN FILE", SX + 12., 446., 200., 30., false)
                    || is_key_pressed(KeyCode::F7)
                {
                    if let Some(p) = pick_map(false) {
                        match Map::load(&p) {
                            Ok(loaded) => {
                                m = loaded;
                                msg = format!("Loaded {}", p.display());
                            }
                            Err(e) => msg = e,
                        }
                    }
                }
                if button("F8 / MISSION SETUP", SX + 12., 480., 200., 30., false)
                    || is_key_pressed(KeyCode::F8)
                {
                    screen = Screen::Roster;
                }
                if button("RESET TO MAP 01", SX + 12., 514., 200., 30., false) {
                    m = Map::default_map();
                    msg = "Restored bundled map".into();
                }
                if button("MAIN MENU", SX + 12., 552., 200., 30., false) {
                    screen = Screen::Menu;
                }
                let valid = m.validate().is_ok();
                txt(
                    if valid {
                        "MAP VALID"
                    } else {
                        "MAP NEEDS FIXES"
                    },
                    SX + 14.,
                    608.,
                    18.,
                    if valid { GREEN } else { ORANGE },
                );
            }
            Screen::Roster => {
                txt("MISSION SETUP", 48., 110., 32., ACCENT);
                txt("Enemy type", 48., 150., 21., INK);
                let labels = ["Standard", "Scout", "Heavy", "Assault"];
                if let Some(i) =
                    dropdown("roster", &mut open, &labels, roster_kind, 48., 164., 260.)
                {
                    roster_kind = i;
                }
                txt("Number of tanks to append", 48., 348., 20., INK);
                adjust(&mut roster_count, 1, 1, 100, 48., 362.);
                if button("ADD TO ROSTER", 48., 408., 260., 36., false) {
                    if m.roster.len() + roster_count as usize <= 100 {
                        m.roster.extend(std::iter::repeat_n(
                            TankKind::ALL[roster_kind],
                            roster_count as usize,
                        ));
                    } else {
                        msg = "Maximum 100 enemies".into();
                    }
                }
                if button("REMOVE LAST TANK", 48., 452., 260., 34., false) {
                    m.roster.pop();
                }
                if button("CLEAR ROSTER", 48., 494., 260., 34., false) {
                    m.roster.clear();
                }
                txt(
                    &format!("Spawn order ({} tanks)", m.roster.len()),
                    365.,
                    150.,
                    23.,
                    ACCENT,
                );
                let groups = m.roster_string();
                for (i, line) in groups
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .take(9)
                    .enumerate()
                {
                    txt(line, 365., 186. + i as f32 * 26., 21., INK);
                }
                if groups.split(',').count() > 9 {
                    txt("More groups follow...", 365., 425., 17., MUTED);
                }
                txt("Victory bonus", 365., 478., 22., INK);
                adjust(&mut m.victory_bonus, 25, 0, 1_000_000, 365., 492.);
                if button("BACK TO EDITOR", SX + 12., 552., 200., 36., false) {
                    screen = Screen::Editor;
                    open = None;
                }
            }
        }
        if screen != previous_screen {
            open = None;
            accumulator = 0.;
        }
        txt(
            "WASD / arrows: move    Space: fire    P: pause    Esc: back",
            OX,
            652.,
            18.,
            MUTED,
        );
        if !msg.is_empty() {
            let visible: String = msg.chars().take(105).collect();
            txt(&visible, OX, 674., 16., ACCENT);
        }
        next_frame().await;
    }
}
