mod map;
mod game;
use game::{Dir, Game, Input, Status, STEP, TOTAL_ENEMIES};
use map::{Map, Tile, CELL, H, W, SAVE_PATH};
use macroquad::prelude::*;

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
        Tile::Brick=>{r(0.,0.,1.,1.,Color::from_rgba(76,43,35,255));for row in 0..3{let yy=row as f32/3.;let off=if row%2==0{0.}else{0.25};for col in -1..2{let l=(col as f32*0.5+off+0.025).max(0.);let end=(col as f32*0.5+off+0.475).min(1.);if end>l{r(l,yy+0.03,end-l,0.28,Color::from_rgba(174,89,61,255));r(l,yy+0.03,end-l,0.045,Color::from_rgba(213,126,79,255));}}}}
        Tile::Steel=>{r(0.04,0.04,0.92,0.92,Color::from_rgba(83,101,108,255));r(0.11,0.11,0.78,0.13,Color::from_rgba(163,180,181,255));r(0.11,0.25,0.13,0.64,Color::from_rgba(124,145,151,255));r(0.29,0.29,0.59,0.59,Color::from_rgba(103,125,133,255));}
        Tile::Water=>{r(0.,0.,1.,1.,Color::from_rgba(29,70,94,255));for i in 0..3{let yy=0.15+i as f32*0.29;let xx=if i%2==0{0.07}else{0.3};r(xx,yy,0.59,0.06,Color::from_rgba(67,137,156,255));}}
        Tile::Forest=>{r(0.,0.,1.,1.,Color::from_rgba(37,71,44,255));for (a,b) in [(0.23,0.23),(0.73,0.31),(0.38,0.72),(0.82,0.83)]{draw_circle(x+a*s,y+b*s,s*0.22,Color::from_rgba(64,112,62,255));draw_circle(x+a*s-s*0.04,y+b*s-s*0.06,s*0.11,Color::from_rgba(89,138,70,255));}}
        Tile::Base=>{r(0.1,0.1,0.8,0.8,Color::from_rgba(103,95,60,255));r(0.18,0.18,0.64,0.64,ACCENT);r(0.25,0.25,0.50,0.50,BG);draw_circle(x+s*0.5,y+s*0.5,s*0.17,ACCENT);}
        Tile::Player|Tile::Enemy if editor=>{let c=if t==Tile::Player{ACCENT}else{Color::from_rgba(215,103,84,255)};draw_rectangle_lines(x+2.,y+2.,s-4.,s-4.,2.,c);txt(if t==Tile::Player{"P"}else{"E"},x+s*0.28,y+s*0.73,s*0.72,c);}
        _=>{r(0.48,0.48,0.06,0.06,Color::from_rgba(40,47,44,255));}
    }
}
fn map_draw(m:&Map,editor:bool){for y in 0..H{for x in 0..W{let t=m.get((x,y));let xx=OX+x as f32*CELL;let yy=OY+y as f32*CELL;tile_graphic(t,xx,yy,CELL,editor);if editor{draw_rectangle_lines(xx,yy,CELL,CELL,0.65,Color::from_rgba(65,77,70,110));}}}draw_rectangle_lines(OX-1.,OY-1.,W as f32*CELL+2.,H as f32*CELL+2.,1.,MUTED);}
fn tank_draw(t:&game::Tank,friendly:bool){let p=t.pos+vec2(OX,OY);let d=t.dir.vec();let side=vec2(-d.y,d.x);let c=if friendly{ACCENT}else{Color::from_rgba(189,81,69,255)};for a in [-8.,8.]{let q=p+side*a;let (w,h)=if d.x==0.{(5.,23.)}else{(23.,5.)};draw_rectangle(q.x-w/2.,q.y-h/2.,w,h,Color::from_rgba(12,15,14,255));for b in [-8.,-3.,3.,8.]{let q=q+d*b;draw_line(q.x-side.x*2.,q.y-side.y*2.,q.x+side.x*2.,q.y+side.y*2.,1.,MUTED);}}
    draw_rectangle(p.x-6.,p.y-6.,12.,12.,c);draw_circle(p.x,p.y,5.,c);draw_line(p.x,p.y,p.x+d.x*12.,p.y+d.y*12.,4.,c);draw_circle(p.x,p.y,2.,BG);if t.shield>0.{draw_circle_lines(p.x,p.y,14.,1.5,SKYBLUE);}}
fn button(label:&str,x:f32,y:f32,w:f32,h:f32,selected:bool)->bool{let r=Rect::new(x,y,w,h);let(mx,my)=mouse_position();let hot=r.contains(vec2(mx,my));draw_rectangle(x,y,w,h,if selected{Color::from_rgba(75,70,44,255)}else if hot{Color::from_rgba(54,66,66,255)}else{Color::from_rgba(37,48,48,255)});draw_rectangle_lines(x,y,w,h,1.,if selected{ACCENT}else{Color::from_rgba(72,88,84,255)});txt(label,x+9.,y+h/2.+6.,18.,INK);hot&&is_mouse_button_pressed(MouseButton::Left)}
fn input()->Input{let dir=if is_key_down(KeyCode::Up)||is_key_down(KeyCode::W){Some(Dir::Up)}else if is_key_down(KeyCode::Right)||is_key_down(KeyCode::D){Some(Dir::Right)}else if is_key_down(KeyCode::Down)||is_key_down(KeyCode::S){Some(Dir::Down)}else if is_key_down(KeyCode::Left)||is_key_down(KeyCode::A){Some(Dir::Left)}else{None};Input{dir,fire:is_key_down(KeyCode::Space)}}
fn start(m:&Map,g:&mut Option<Game>,msg:&mut String){match Game::new(m.clone()){Ok(new)=>{*g=Some(new);msg.clear();},Err(e)=>{*msg=e;}}}
fn save(m:&Map,msg:&mut String){*msg=match m.save(SAVE_PATH){Ok(())=>format!("Saved {SAVE_PATH}"),Err(e)=>format!("Save failed: {e}")};}
fn load(m:&mut Map,msg:&mut String){match Map::load(SAVE_PATH){Ok(new)=>{*m=new;*msg=format!("Loaded {SAVE_PATH}");},Err(e)=>*msg=format!("Load failed: {e}")}}
#[macroquad::main(conf)]
async fn main(){
    let mut m=Map::default_map();let mut game=Game::new(m.clone()).ok();let mut brush=Tile::Brick;let mut msg=String::new();let mut accumulator=0.;
    loop{
        if is_key_pressed(KeyCode::F2)||is_key_pressed(KeyCode::Escape){game=None;accumulator=0.;}
        if is_key_pressed(KeyCode::F5){start(&m,&mut game,&mut msg);accumulator=0.;}
        clear_background(BG);txt("TANK / RUST",OX,37.,34.,ACCENT);txt("ARCADE ENGINE   /   PROTOTYPE 01",266.,35.,18.,MUTED);
        draw_rectangle(SX,OY,224.,560.,PANEL);
        if let Some(g)=game.as_mut(){
            accumulator=(accumulator+get_frame_time().min(0.1)).min(0.15);let controls=input();while accumulator>=STEP{g.update(controls,STEP);accumulator-=STEP;}
            map_draw(&g.map,false);if let Some(p)=&g.player{tank_draw(p,true);}for e in &g.enemies{tank_draw(e,false);}for b in &g.bullets{let p=b.pos+vec2(OX,OY);draw_circle(p.x,p.y,3.,if b.friendly{YELLOW}else{ORANGE});}
            // Foliage is an overlay: tanks remain faintly visible through it.
            for (x,y) in g.map.find(Tile::Forest){draw_rectangle(OX+x as f32*CELL,OY+y as f32*CELL,CELL,CELL,Color::from_rgba(35,88,39,125));}
            txt("MISSION 01",SX+14.,94.,24.,ACCENT);txt("DEFEND THE HQ",SX+14.,121.,18.,INK);
            txt(&format!("LIVES    {}",g.lives),SX+14.,164.,23.,INK);txt(&format!("HOSTILES  {:02}",TOTAL_ENEMIES-g.kills),SX+14.,199.,23.,INK);
            txt(if g.base_alive{"HQ ONLINE"}else{"HQ DESTROYED"},SX+14.,234.,20.,if g.base_alive{GREEN}else{RED});
            for (i,s) in ["WASD / arrows: move","Space: fire","F2 / Esc: map editor","F5: restart"].iter().enumerate(){txt(s,SX+14.,315.+i as f32*26.,18.,MUTED);}
            if g.status!=Status::Playing{let s=if g.status==Status::Won{"MISSION COMPLETE"}else{"MISSION FAILED"};draw_rectangle(OX+115.,OY+210.,498.,126.,Color::from_rgba(10,15,16,235));draw_rectangle_lines(OX+115.,OY+210.,498.,126.,2.,ACCENT);let size=36;let w=measure_text(s,None,size,1.).width;txt(s,OX+364.-w/2.,OY+260.,size as f32,ACCENT);txt("F5: restart     F2: edit map",OX+223.,OY+300.,22.,INK);}
            if button("F2  /  MAP EDITOR",SX+12.,536.,200.,34.,false){game=None;accumulator=0.;}else if button("F5  /  RESTART",SX+12.,578.,200.,34.,false){start(&m,&mut game,&mut msg);accumulator=0.;}
        }else{
            let keys=[KeyCode::Key1,KeyCode::Key2,KeyCode::Key3,KeyCode::Key4,KeyCode::Key5,KeyCode::Key6,KeyCode::Key7,KeyCode::Key8];for(i,key)in keys.into_iter().enumerate(){if is_key_pressed(key){brush=Tile::ALL[i];}}
            if is_key_pressed(KeyCode::F6){save(&m,&mut msg);}if is_key_pressed(KeyCode::F7){load(&mut m,&mut msg);}
            let(mx,my)=mouse_position();if let Some(c)=game::cell_at(vec2(mx-OX,my-OY)){if is_mouse_button_down(MouseButton::Right){m.paint(c,Tile::Floor);}else if is_mouse_button_down(MouseButton::Left){m.paint(c,brush);}}
            map_draw(&m,true);if let Some((x,y))=game::cell_at(vec2(mx-OX,my-OY)){draw_rectangle_lines(OX+x as f32*CELL+1.,OY+y as f32*CELL+1.,CELL-2.,CELL-2.,2.,ACCENT);}
            txt("MAP WORKSHOP",SX+14.,94.,23.,ACCENT);txt("Paint / right-click erase",SX+14.,118.,17.,MUTED);
            for (i,t) in Tile::ALL.into_iter().enumerate(){let y=133.+i as f32*34.;if button(&format!("{}   {}",i+1,t.name()),SX+12.,y,200.,30.,brush==t){brush=t;}tile_graphic(t,SX+178.,y+4.,22.,true);}
            if button("F5  /  PLAYTEST",SX+12.,421.,200.,34.,false){start(&m,&mut game,&mut msg);accumulator=0.;}
            if button("F6  /  SAVE",SX+12.,460.,200.,34.,false){save(&m,&mut msg);}
            if button("F7  /  LOAD",SX+12.,499.,200.,34.,false){load(&mut m,&mut msg);}
            if button("RESET TO MAP 01",SX+12.,538.,200.,34.,false){m=Map::default_map();msg="Restored bundled map".into();}
            let valid=m.validate().is_ok();txt(if valid{"MAP VALID"}else{"MAP NEEDS FIXES"},SX+14.,603.,18.,if valid{GREEN}else{ORANGE});
        }
        txt(if game.is_some(){"PLAY MODE  /  F2: workshop"}else{"EDITOR MODE  /  F5: playtest  /  F6: save  /  F7: load"},OX,652.,18.,MUTED);if !msg.is_empty(){let visible:String=msg.chars().take(78).collect();txt(&visible,OX,674.,16.,ACCENT);}
        next_frame().await;
    }
}
