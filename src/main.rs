mod map;
mod game;
mod tank;
use game::{Dir, Game, Input, Status, STEP};
use map::{Map, Tile, CELL, H, W};
use macroquad::prelude::*;
use tank::{Garage, TankKind};

const OX:f32=16.;const OY:f32=64.;const SX:f32=760.;
const BG:Color=Color::new(0.055,0.07,0.075,1.);
const PANEL:Color=Color::new(0.105,0.13,0.14,1.);
const INK:Color=Color::new(0.88,0.90,0.84,1.);
const MUTED:Color=Color::new(0.56,0.64,0.62,1.);
const ACCENT:Color=Color::new(0.89,0.75,0.37,1.);
fn conf()->Conf{Conf{window_title:"Tank Rust | Arcade + Map Editor".into(),window_width:1000,window_height:680,window_resizable:false,high_dpi:false,..Default::default()}}
fn txt(s:&str,x:f32,y:f32,size:f32,c:Color){draw_text(s,x,y,size,c);}
fn tile_graphic(t:Tile,x:f32,y:f32,s:f32,editor:bool){
    let r=|a:f32,b:f32,w:f32,h:f32,c:Color|draw_rectangle(x+a*s,y+b*s,w*s,h*s,c);
    r(0.,0.,1.,1.,Color::from_rgba(27,34,32,255));
    match t {
        Tile::Brick=>{r(0.,0.,1.,1.,Color::from_rgba(116,66,47,255));r(0.035,0.045,0.93,0.91,Color::from_rgba(150,85,58,255));r(0.04,0.045,0.92,0.075,Color::from_rgba(178,111,76,255));}
        Tile::Steel=>{r(0.04,0.04,0.92,0.92,Color::from_rgba(83,101,108,255));r(0.11,0.11,0.78,0.13,Color::from_rgba(163,180,181,255));r(0.11,0.25,0.13,0.64,Color::from_rgba(124,145,151,255));r(0.29,0.29,0.59,0.59,Color::from_rgba(103,125,133,255));}
        Tile::Water=>{r(0.,0.,1.,1.,Color::from_rgba(29,70,94,255));for i in 0..3{let yy=0.15+i as f32*0.29;let xx=if i%2==0{0.07}else{0.3};r(xx,yy,0.59,0.06,Color::from_rgba(67,137,156,255));}}
        Tile::Forest=>{r(0.,0.,1.,1.,Color::from_rgba(37,71,44,255));for (a,b) in [(0.23,0.23),(0.73,0.31),(0.38,0.72),(0.82,0.83)]{draw_circle(x+a*s,y+b*s,s*0.22,Color::from_rgba(64,112,62,255));draw_circle(x+a*s-s*0.04,y+b*s-s*0.06,s*0.11,Color::from_rgba(89,138,70,255));}}
        Tile::Base=>{r(0.1,0.1,0.8,0.8,Color::from_rgba(103,95,60,255));r(0.18,0.18,0.64,0.64,ACCENT);r(0.25,0.25,0.50,0.50,BG);draw_circle(x+s*0.5,y+s*0.5,s*0.17,ACCENT);}
        Tile::Player|Tile::Enemy if editor=>{let c=if t==Tile::Player{ACCENT}else{Color::from_rgba(215,103,84,255)};draw_rectangle_lines(x+2.,y+2.,s-4.,s-4.,2.,c);txt(if t==Tile::Player{"P"}else{"E"},x+s*0.28,y+s*0.73,s*0.72,c);}
        _=>{}
    }
}
fn map_draw(m:&Map,editor:bool){for y in 0..H{for x in 0..W{let t=m.get((x,y));let xx=OX+x as f32*CELL;let yy=OY+y as f32*CELL;tile_graphic(t,xx,yy,CELL,editor);if editor{draw_rectangle_lines(xx,yy,CELL,CELL,0.65,Color::from_rgba(65,77,70,110));}}}draw_rectangle_lines(OX-1.,OY-1.,W as f32*CELL+2.,H as f32*CELL+2.,1.,MUTED);}
fn tank_draw(t:&game::Tank,friendly:bool){
    let p=t.center()+vec2(OX,OY);let d=t.dir.vec();let side=vec2(-d.y,d.x);
    let c=match(t.kind,friendly){
        (TankKind::Standard,true)=>ACCENT,(TankKind::Scout,true)=>Color::from_rgba(111,194,181,255),
        (TankKind::Heavy,true)=>Color::from_rgba(154,176,107,255),(TankKind::Assault,true)=>Color::from_rgba(229,161,75,255),
        (TankKind::Standard,false)=>Color::from_rgba(190,92,76,255),(TankKind::Scout,false)=>Color::from_rgba(227,151,107,255),
        (TankKind::Heavy,false)=>Color::from_rgba(150,124,159,255),(TankKind::Assault,false)=>Color::from_rgba(214,74,95,255),
    };
    for a in [-12.,12.]{
        let q=p+side*a;let(w,h)=if d.x==0.{(8.,32.)}else{(32.,8.)};
        draw_rectangle(q.x-w/2.,q.y-h/2.,w,h,Color::from_rgba(13,17,16,255));
        for b in [-12.,-7.,-2.,3.,8.,13.]{let q=q+d*b;draw_line(q.x-side.x*3.,q.y-side.y*3.,q.x+side.x*3.,q.y+side.y*3.,1.,MUTED);}
    }
    let(w,h)=if d.x==0.{(17.,29.)}else{(29.,17.)};
    draw_rectangle(p.x-w/2.,p.y-h/2.,w,h,c);
    draw_rectangle_lines(p.x-w/2.,p.y-h/2.,w,h,1.,BG);
    let radius=if t.kind==TankKind::Heavy{8.}else{6.5};
    draw_circle(p.x,p.y,radius,c);draw_circle_lines(p.x,p.y,radius,1.,BG);
    draw_line(p.x,p.y,p.x+d.x*16.,p.y+d.y*16.,if t.kind.specs().damage>1{6.}else{4.},c);
    draw_circle(p.x,p.y,2.,BG);
    if t.shield>0{draw_circle_lines(p.x,p.y,20.,1.5,SKYBLUE);}
    if t.hp<t.kind.specs().hp||t.kind==TankKind::Heavy{
        draw_rectangle(p.x-14.,p.y-21.,28.,3.,BG);
        draw_rectangle(p.x-14.,p.y-21.,28.*t.hp as f32/t.kind.specs().hp as f32,3.,c);
    }
}
fn button(label:&str,x:f32,y:f32,w:f32,h:f32,selected:bool)->bool{let r=Rect::new(x,y,w,h);let(mx,my)=mouse_position();let hot=r.contains(vec2(mx,my));draw_rectangle(x,y,w,h,if selected{Color::from_rgba(75,70,44,255)}else if hot{Color::from_rgba(54,66,66,255)}else{Color::from_rgba(37,48,48,255)});draw_rectangle_lines(x,y,w,h,1.,if selected{ACCENT}else{Color::from_rgba(72,88,84,255)});txt(label,x+9.,y+h/2.+6.,18.,INK);hot&&is_mouse_button_pressed(MouseButton::Left)}
fn input()->Input{let dir=if is_key_down(KeyCode::Up)||is_key_down(KeyCode::W){Some(Dir::Up)}else if is_key_down(KeyCode::Right)||is_key_down(KeyCode::D){Some(Dir::Right)}else if is_key_down(KeyCode::Down)||is_key_down(KeyCode::S){Some(Dir::Down)}else if is_key_down(KeyCode::Left)||is_key_down(KeyCode::A){Some(Dir::Left)}else{None};Input{dir,fire:is_key_down(KeyCode::Space)}}
fn start(m:&Map,g:&mut Option<Game>,garage:&Garage,msg:&mut String){
    match Game::new(m.clone(),garage.selected){Ok(new)=>{*g=Some(new);msg.clear();},Err(e)=>*msg=e}
}
#[derive(Clone,Copy)]
enum DialogKind{Save,Load,Roster,Bonus}
struct Dialog{kind:DialogKind,text:String}
fn open_dialog(kind:DialogKind,m:&Map,path:&str)->Dialog{
    let text=match kind{DialogKind::Save|DialogKind::Load=>path.to_owned(),DialogKind::Roster=>m.roster_string(),DialogKind::Bonus=>m.victory_bonus.to_string()};
    // Discard pending characters from the shortcut that opened the dialog.
    while get_char_pressed().is_some(){}
    Dialog{kind,text}
}
fn apply_dialog(d:&Dialog,m:&mut Map,path:&mut String,msg:&mut String)->Result<(),String>{
    let s=d.text.trim();
    match d.kind{
        DialogKind::Save=>{if s.is_empty(){return Err("Enter a file path".into());}m.save(s)?;*path=s.to_owned();*msg=format!("Saved {s}");}
        DialogKind::Load=>{if s.is_empty(){return Err("Enter a file path".into());}let loaded=Map::load(s)?;*m=loaded;*path=s.to_owned();*msg=format!("Loaded {s}");}
        DialogKind::Roster=>{m.roster=Map::parse_roster(s)?;*msg=format!("Roster: {} enemies",m.roster.len());}
        DialogKind::Bonus=>{let n=s.parse::<u32>().map_err(|_|"Enter a whole number")?;if n>1_000_000{return Err("Maximum bonus is 1000000".into());}m.victory_bonus=n;*msg=format!("Victory bonus: {n}");}
    }
    Ok(())
}
fn dialog_frame(mut d:Dialog,m:&mut Map,path:&mut String,msg:&mut String)->Option<Dialog>{
    if is_key_pressed(KeyCode::Escape){return None;}
    if (is_key_down(KeyCode::LeftControl)||is_key_down(KeyCode::RightControl))&&is_key_pressed(KeyCode::A){d.text.clear();}
    if is_key_pressed(KeyCode::Backspace){d.text.pop();}
    while let Some(ch)=get_char_pressed(){if !ch.is_control()&&d.text.chars().count()<512{d.text.push(ch);}}
    draw_rectangle(0.,0.,1000.,680.,Color::from_rgba(0,0,0,185));
    draw_rectangle(130.,205.,740.,222.,PANEL);draw_rectangle_lines(130.,205.,740.,222.,2.,ACCENT);
    let(title,hint)=match d.kind{
        DialogKind::Save=>("SAVE MAP AS","Type a relative or absolute path. Existing files are overwritten."),
        DialogKind::Load=>("OPEN MAP","Type the path of a TANK-RUST 2 map file."),
        DialogKind::Roster=>("ENEMY ROSTER","Ordered groups, e.g. standard:4,scout:3,heavy:2,assault:1"),
        DialogKind::Bonus=>("VICTORY BONUS","Credits awarded on mission completion (0-1000000)."),
    };
    txt(title,150.,239.,26.,ACCENT);txt(hint,150.,269.,18.,MUTED);
    draw_rectangle(150.,285.,700.,44.,BG);draw_rectangle_lines(150.,285.,700.,44.,1.,MUTED);
    let mut visible=String::new();
    for ch in d.text.chars().rev(){let next=format!("{ch}{visible}");if measure_text(&next,None,20,1.).width>665.{break;}visible=next;}
    txt(&format!("{visible}|"),161.,313.,20.,INK);
    txt("Ctrl+A: clear   Backspace: delete   Esc: cancel",150.,352.,18.,MUTED);
    let confirm=button("ENTER / CONFIRM",150.,371.,200.,36.,false)||is_key_pressed(KeyCode::Enter);
    let cancel=button("CANCEL",364.,371.,140.,36.,false);
    if cancel{return None;}
    if confirm{match apply_dialog(&d,m,path,msg){Ok(())=>return None,Err(e)=>*msg=e}}
    Some(d)
}
fn garage_draw(garage:&mut Garage,msg:&mut String){
    txt("GARAGE",OX+12.,104.,32.,ACCENT);
    txt(&format!("Available credits: {}",garage.credits),OX+12.,139.,25.,INK);
    txt("Purchase once, then select an owned tank. Session only.",OX+12.,167.,19.,MUTED);
    for(i,k)in TankKind::ALL.into_iter().enumerate(){
        let x=OX+12.+(i%2)as f32*360.;let y=186.+(i/2)as f32*174.;
        let spec=k.specs();draw_rectangle(x,y,344.,160.,PANEL);draw_rectangle_lines(x,y,344.,160.,1.,if garage.selected==k{ACCENT}else{MUTED});
        txt(k.name(),x+12.,y+30.,26.,INK);
        txt(&format!("Armor {}  /  Damage {}",spec.hp,spec.damage),x+12.,y+56.,19.,MUTED);
        txt(&format!("Speed {}  /  Reload {:.2}s",spec.speed,spec.reload as f32/120.),x+12.,y+80.,19.,MUTED);
        txt(&format!("Enemy bounty: {}",spec.bounty),x+12.,y+104.,18.,MUTED);
        let label=if garage.selected==k{"SELECTED".into()}else if garage.owns(k){"SELECT".into()}else{format!("BUY  /  {}",spec.price)};
        if button(&label,x+12.,y+116.,200.,32.,garage.selected==k){
            *msg=match garage.select_or_buy(k){Ok(())=>format!("Selected {}",k.name()),Err(e)=>e.to_owned()};
        }
    }
}
#[macroquad::main(conf)]
async fn main(){
    let mut m=Map::default_map();let mut garage=Garage::default();
    let mut game=Game::new(m.clone(),garage.selected).ok();
    let mut in_garage=false;let mut brush=Tile::Brick;let mut msg=String::new();let mut accumulator=0.;
    let mut path=String::new();let mut dialog:Option<Dialog>=None;
    loop{
        let blocked=dialog.is_some();
        if !blocked{
            if is_key_pressed(KeyCode::F2)||is_key_pressed(KeyCode::Escape){game=None;in_garage=false;accumulator=0.;}
            if is_key_pressed(KeyCode::F3)&&game.as_ref().map_or(true,|g|g.status!=Status::Playing){game=None;in_garage=true;accumulator=0.;}
            if is_key_pressed(KeyCode::F5){start(&m,&mut game,&garage,&mut msg);if game.is_some(){in_garage=false;}accumulator=0.;}
        }
        clear_background(BG);txt("TANK / RUST",OX,37.,34.,ACCENT);txt("ARCADE ENGINE   /   PROTOTYPE 02",266.,35.,18.,MUTED);
        draw_rectangle(SX,OY,224.,560.,PANEL);
        if in_garage{
            garage_draw(&mut garage,&mut msg);
            txt("READY ROOM",SX+14.,94.,24.,ACCENT);txt("Select your tank",SX+14.,123.,20.,INK);
            if button("F5 / START MISSION",SX+12.,536.,200.,34.,false){start(&m,&mut game,&garage,&mut msg);if game.is_some(){in_garage=false;}accumulator=0.;}
            if button("F2 / MAP EDITOR",SX+12.,578.,200.,34.,false){in_garage=false;}
        }else if let Some(g)=game.as_mut(){
            accumulator=(accumulator+get_frame_time().min(0.1)).min(0.15);let controls=input();while accumulator>=STEP{g.update(controls,STEP);accumulator-=STEP;}
            garage.credits=garage.credits.saturating_add(g.claim_reward());
            map_draw(&g.map,false);
            if let Some(p)=&g.player{tank_draw(p,true);}for e in &g.enemies{tank_draw(e,false);}
            for b in &g.bullets{let p=b.pos+vec2(OX,OY);draw_circle(p.x,p.y,if b.damage>1{4.}else{2.8},if b.friendly{YELLOW}else{ORANGE});}
            for(x,y)in g.map.find(Tile::Forest){draw_rectangle(OX+x as f32*CELL,OY+y as f32*CELL,CELL,CELL,Color::from_rgba(35,88,39,125));}
            txt("DEFEND THE HQ",SX+14.,94.,24.,ACCENT);
            txt(&format!("Tank: {}",garage.selected.name()),SX+14.,127.,20.,INK);
            txt(&format!("Lives: {}",g.lives),SX+14.,157.,22.,INK);
            txt(&format!("Armor: {}",g.player.as_ref().map_or(0,|p|p.hp)),SX+14.,187.,22.,INK);
            txt(&format!("Hostiles: {}",g.total_enemies-g.kills),SX+14.,217.,22.,INK);
            txt(&format!("Mission credits: {}",g.earned),SX+14.,247.,20.,INK);
            txt(&format!("Bank: {}",garage.credits),SX+14.,277.,20.,INK);
            txt(if g.base_alive{"HQ ONLINE"}else{"HQ DESTROYED"},SX+14.,309.,20.,if g.base_alive{GREEN}else{RED});
            for(i,s)in ["WASD / arrows: move","Space: fire","F2 / Esc: map editor","F5: restart"].iter().enumerate(){txt(s,SX+14.,350.+i as f32*25.,17.,MUTED);}
            if g.status!=Status::Playing{
                let s=if g.status==Status::Won{"MISSION COMPLETE"}else{"MISSION FAILED"};
                draw_rectangle(OX+110.,OY+205.,500.,126.,Color::from_rgba(10,15,16,235));draw_rectangle_lines(OX+110.,OY+205.,500.,126.,2.,ACCENT);
                let w=measure_text(s,None,36,1.).width;txt(s,OX+360.-w/2.,OY+255.,36.,ACCENT);
                txt("F3: garage    F5: replay    F2: editor",OX+190.,OY+294.,21.,INK);
            }
            if g.status!=Status::Playing&&button("F3 / GARAGE",SX+12.,494.,200.,34.,false){game=None;in_garage=true;accumulator=0.;}
            else if button("F2 / MAP EDITOR",SX+12.,536.,200.,34.,false){game=None;accumulator=0.;}
            else if button("F5 / RESTART",SX+12.,578.,200.,34.,false){start(&m,&mut game,&garage,&mut msg);accumulator=0.;}
        }else{
            if !blocked{
                let keys=[KeyCode::Key1,KeyCode::Key2,KeyCode::Key3,KeyCode::Key4,KeyCode::Key5,KeyCode::Key6,KeyCode::Key7,KeyCode::Key8];
                for(i,key)in keys.into_iter().enumerate(){if is_key_pressed(key){brush=Tile::ALL[i];}}
                for(key,kind)in [(KeyCode::F6,DialogKind::Save),(KeyCode::F7,DialogKind::Load),(KeyCode::F8,DialogKind::Roster),(KeyCode::F9,DialogKind::Bonus)]{
                    if is_key_pressed(key){dialog=Some(open_dialog(kind,&m,&path));break;}
                }
            }
            let(mx,my)=mouse_position();
            if !blocked&&dialog.is_none(){if let Some(c)=game::cell_at(vec2(mx-OX,my-OY)){
                if is_mouse_button_down(MouseButton::Right){m.paint(c,Tile::Floor);}else if is_mouse_button_down(MouseButton::Left){m.paint(c,brush);}
            }}
            map_draw(&m,true);
            if let Some((x,y))=game::cell_at(vec2(mx-OX,my-OY)){
                let s=if matches!(brush,Tile::Player|Tile::Enemy){2.*CELL}else{CELL};
                draw_rectangle_lines(OX+x as f32*CELL+1.,OY+y as f32*CELL+1.,s-2.,s-2.,2.,ACCENT);
            }
            txt("MAP WORKSHOP",SX+14.,92.,23.,ACCENT);
            txt("Spawns need 2x2 clear cells",SX+14.,116.,16.,MUTED);
            for(i,t)in Tile::ALL.into_iter().enumerate(){
                let y=128.+i as f32*27.;
                if button(&format!("{}  {}",i+1,t.name()),SX+12.,y,200.,25.,brush==t)&&!blocked{brush=t;}
                tile_graphic(t,SX+185.,y+4.,17.,true);
            }
            if button("F5 / PLAYTEST",SX+12.,352.,200.,30.,false)&&!blocked{start(&m,&mut game,&garage,&mut msg);accumulator=0.;}
            if button("F3 / GARAGE",SX+12.,386.,200.,30.,false)&&!blocked{in_garage=true;}
            for(i,(label,kind))in [("F6 / SAVE AS",DialogKind::Save),("F7 / OPEN FILE",DialogKind::Load),("F8 / ENEMY ROSTER",DialogKind::Roster),("F9 / VICTORY BONUS",DialogKind::Bonus)].into_iter().enumerate(){
                if button(label,SX+12.,420.+i as f32*34.,200.,30.,false)&&!blocked{dialog=Some(open_dialog(kind,&m,&path));}
            }
            if button("RESET TO MAP 01",SX+12.,556.,200.,30.,false)&&!blocked{m=Map::default_map();path.clear();msg="Restored bundled map".into();}
            let valid=m.validate().is_ok();txt(if valid{"MAP VALID"}else{"MAP NEEDS FIXES"},SX+14.,608.,18.,if valid{GREEN}else{ORANGE});
        }
        if let Some(d)=dialog.take(){dialog=dialog_frame(d,&mut m,&mut path,&mut msg);}
        txt(if in_garage{"GARAGE / session credits"}else if game.is_some(){"PLAY MODE / F2: workshop"}else{"EDITOR / F5: playtest / F6: save as / F7: open / F8: roster / F9: bonus"},OX,652.,18.,MUTED);
        if !msg.is_empty(){let visible:String=msg.chars().take(105).collect();txt(&visible,OX,674.,16.,ACCENT);}
        next_frame().await;
    }
}
