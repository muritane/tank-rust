//! Original raster artwork and cosmetic battlefield effects.
//! No external sprite sheets or copied game assets. The atlas is generated once
//! on the render thread; all gameplay geometry remains in map/game.
use crate::{game::{Bullet,Dir,Fx,FxKind,Tank},map::{Tile,HULL},tank::TankKind};
use macroquad::prelude::*;
use std::cell::Cell;

const N:u32=32;
const STRIDE:u32=34; // one transparent texel of padding around each sprite
const COLS:u32=8;
const ROWS:u32=5;
thread_local!{
    static ATLAS: Texture2D = build_atlas();
    static TICK: Cell<u64> = const { Cell::new(0) };
}
pub fn set_tick(tick:u64){TICK.with(|t|t.set(tick));}
fn tick()->u64{TICK.with(Cell::get)}
fn rgb(r:u8,g:u8,b:u8)->Color{Color::from_rgba(r,g,b,255)}
fn shade(c:Color,f:f32)->Color{Color::new((c.r*f).min(1.),(c.g*f).min(1.),(c.b*f).min(1.),c.a)}
fn noise(x:u32,y:u32,seed:u32)->u32{
    let n=x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(seed.wrapping_mul(2246822519));
    let n=(n^(n>>13)).wrapping_mul(1274126177);n^(n>>16)
}
struct Canvas(Image);
impl Canvas{
    fn new(bg:Color)->Self{Self(Image::gen_image_color(N as u16,N as u16,bg))}
    fn pixel(&mut self,x:i32,y:i32,c:Color){
        if x>=0&&y>=0&&x<N as i32&&y<N as i32{self.0.set_pixel(x as u32,y as u32,c);}
    }
    fn rect(&mut self,x:i32,y:i32,w:i32,h:i32,c:Color){
        for yy in y..y+h{for xx in x..x+w{self.pixel(xx,yy,c);}}
    }
    fn bevel(&mut self,x:i32,y:i32,w:i32,h:i32,c:Color){
        self.rect(x,y,w,h,shade(c,0.42));
        self.rect(x+1,y+1,w-2,h-2,c);
        self.rect(x+1,y+1,w-2,1,shade(c,1.35));
        self.rect(x+1,y+1,1,h-2,shade(c,1.18));
        self.rect(x+1,y+h-2,w-2,1,shade(c,0.68));
        self.rect(x+w-2,y+2,1,h-4,shade(c,0.76));
    }
    fn disk(&mut self,x:i32,y:i32,r:i32,c:Color){
        for yy in -r..=r{for xx in -r..=r{if xx*xx+yy*yy<=r*r{self.pixel(x+xx,y+yy,c);}}}
    }
    fn line(&mut self,a:(i32,i32),b:(i32,i32),c:Color){
        let (mut x,mut y)=a;let (ex,ey)=b;
        let dx=(ex-x).abs();let dy=-(ey-y).abs();
        let sx=if x<ex{1}else{-1};let sy=if y<ey{1}else{-1};let mut err=dx+dy;
        loop{self.pixel(x,y,c);if x==ex&&y==ey{break;}let e=2*err;if e>=dy{err+=dy;x+=sx;}
        if e<=dx{err+=dx;y+=sy;}}
    }
}
fn ground()->Canvas{
    let c=rgb(24,25,25);let mut a=Canvas::new(c);
    for y in 0..N{for x in 0..N{let v=noise(x,y,7)%25;let f=0.90+v as f32/100.;a.pixel(x as i32,y as i32,shade(c,f));}}
    a
}
fn wall(reinforced:bool,hp:u8)->Canvas{
    let mut a=Canvas::new(rgb(36,28,25));
    let base=if reinforced{rgb(125,132,142)}else{rgb(177,88,48)};
    for row in 0..4{
        for col in -1..3{
            let x=col*16+(row%2)*8;let y=row*8;
            if hp==1&&(row+col+5)%4==0{
                a.rect(x+1,y+3,10,3,rgb(64,51,43));
                continue;
            }
            let tone=0.86+(noise((col+1)as u32,row as u32,13)%23)as f32/100.;
            a.bevel(x,y,16,8,shade(base,tone));
            for i in 0..8{
                let xx=x+2+(noise(i,row as u32,19)%12)as i32;
                let yy=y+2+(noise(i,5,21)%4)as i32;
                a.pixel(xx,yy,shade(base,0.70));
            }
        }
    }
    if reinforced{
        a.bevel(2,0,4,32,rgb(163,174,181));a.bevel(26,0,4,32,rgb(163,174,181));
        for y in [4,16,27]{for x in [3,27]{a.disk(x,y,1,rgb(43,49,53));a.pixel(x,y-1,rgb(221,230,232));}}
    }
    if hp<3{
        let crack=rgb(33,24,24);
        for (u,v) in [((18,0),(13,8)),((13,8),(20,14)),((20,14),(12,23)),((12,23),(15,31)),((20,14),(28,12))]{a.line(u,v,crack);}
        if hp==1{
            for (u,v) in [((13,8),(1,12)),((12,23),(0,26)),((15,31),(26,23)),((28,12),(31,20))]{a.line(u,v,crack);}
        }
    }
    a
}
fn steel()->Canvas{
    let mut a=Canvas::new(rgb(48,53,60));
    a.bevel(0,0,32,32,rgb(136,151,162));a.bevel(4,4,24,24,rgb(84,101,114));a.bevel(7,7,18,18,rgb(119,134,144));
    for x in [4,27]{for y in [4,27]{a.disk(x,y,2,rgb(49,58,66));a.pixel(x-1,y-1,rgb(215,228,234));}}
    a
}
fn water(frame:u32)->Canvas{
    let mut a=Canvas::new(rgb(18,55,110));
    for y in 0..N{for x in 0..N{
        let wave=(x+frame*3+(y/4)*9)%16;let f=if y%8<2&&wave<10{1.50}else{0.87+(noise(x/2,y/2,2)%24)as f32/100.};
        a.pixel(x as i32,y as i32,shade(rgb(28,92,155),f));
    }}
    a
}
fn forest(canopy:bool)->Canvas{
    let mut a=Canvas::new(if canopy{Color::new(0.,0.,0.,0.)}else{rgb(32,48,29)});
    for (x,y,r) in [(7,6,6),(23,8,7),(14,18,9),(28,25,7),(3,26,6)]{
        a.disk(x,y+1,r,rgb(18,42,18));a.disk(x,y,r-1,rgb(45,90,35));a.disk(x-2,y-2,r-3,rgb(75,126,42));
        for j in 0..10{let xx=x+(noise(j,x as u32,3)%9)as i32-4;let yy=y+(noise(j,y as u32,7)%9)as i32-4;
            if (xx-x)*(xx-x)+(yy-y)*(yy-y)<(r-1)*(r-1){a.pixel(xx,yy,rgb(98,143,52));}
        }
    }
    if canopy{for y in 0..N{for x in 0..N{let mut p=a.0.get_pixel(x,y);if p.a>0.{p.a=0.78;a.0.set_pixel(x,y,p);}}}}
    a
}
fn headquarters()->Canvas{
    let mut a=Canvas::new(rgb(33,33,30));
    a.bevel(1,1,30,30,rgb(104,109,96));a.bevel(4,4,24,24,rgb(74,82,72));a.bevel(6,6,20,20,rgb(166,165,127));
    // Original command-bunker emblem: wings and central radio mast.
    a.rect(8,9,16,14,rgb(48,53,45));a.rect(14,8,4,16,rgb(219,192,87));
    a.rect(9,12,14,3,rgb(219,192,87));a.rect(8,10,4,3,rgb(219,192,87));a.rect(20,10,4,3,rgb(219,192,87));
    a.rect(12,21,8,2,rgb(219,192,87));a.pixel(15,9,rgb(255,235,142));a.pixel(16,9,rgb(255,235,142));
    for x in [4,26]{for y in [4,26]{a.disk(x,y,1,rgb(32,39,34));}}
    a
}
fn tank_color(kind:TankKind,friendly:bool)->Color{
    match(kind,friendly){
        (TankKind::Standard,true)=>rgb(189,164,72),(TankKind::Scout,true)=>rgb(94,159,83),
        (TankKind::Heavy,true)=>rgb(126,142,67),(TankKind::Assault,true)=>rgb(224,155,64),
        (TankKind::Standard,false)=>rgb(159,167,174),(TankKind::Scout,false)=>rgb(93,143,174),
        (TankKind::Heavy,false)=>rgb(127,130,148),(TankKind::Assault,false)=>rgb(188,83,60),
    }
}
fn tank(kind:TankKind,friendly:bool,frame:u32)->Canvas{
    let mut a=Canvas::new(Color::new(0.,0.,0.,0.));let c=tank_color(kind,friendly);
    let track=rgb(55,59,61);let dark=rgb(19,22,23);
    let (left,right,width,top,bottom)=match kind{
        TankKind::Scout=>(3,23,6,4,28),TankKind::Standard=>(1,23,8,3,29),
        TankKind::Heavy=>(0,22,10,2,30),TankKind::Assault=>(1,23,8,2,30),
    };
    for x in [left,right]{
        a.bevel(x,top,width,bottom-top,track);
        for y in top+2..bottom-1{
            if (y as u32+frame*2)%5<2{a.rect(x+1,y,width-2,1,rgb(123,130,130));}
            else{a.rect(x+1,y,width-2,1,dark);}
        }
        a.rect(x+width/2,top+2,1,bottom-top-4,rgb(78,83,84));
    }
    let (bx,bw)=if kind==TankKind::Scout{(9,14)}else{(8,16)};
    a.bevel(bx,6,bw,23,c);a.bevel(bx+1,5,bw-2,7,shade(c,1.05));
    a.rect(bx+2,23,bw-4,4,shade(c,0.63));
    for x in bx+3..bx+bw-2{if x%2==0{a.rect(x,24,1,3,dark);}}
    if kind==TankKind::Heavy{
        a.bevel(7,11,18,12,shade(c,0.83));a.bevel(9,9,14,15,c);
        a.rect(9,21,3,3,shade(c,1.35));a.rect(20,21,3,3,shade(c,1.35));
    }else if kind==TankKind::Assault{
        a.bevel(8,9,16,14,shade(c,0.82));a.bevel(10,9,12,14,c);
        a.rect(10,12,2,8,shade(c,1.35));a.rect(20,12,2,8,shade(c,0.60));
    }else{
        let r=if kind==TankKind::Scout{5}else{7};
        a.disk(16,16,r,dark);a.disk(16,16,r-1,c);a.disk(15,15,r-2,shade(c,1.22));
    }
    let gun=if kind.specs().siege{6}else if kind==TankKind::Heavy{5}else{4};
    a.bevel(16-gun/2,0,gun,15,shade(c,0.90));
    a.rect(16-gun/2,0,gun,2,dark);a.pixel(16,0,rgb(12,13,13));
    if kind.specs().siege{a.bevel(12,2,8,5,shade(c,1.1));a.rect(13,2,6,1,dark);}
    a.bevel(13,16,6,5,shade(c,0.82));
    // Team marker does not depend on vehicle class.
    a.rect(14,26,4,2,if friendly{rgb(121,222,102)}else{rgb(235,77,65)});
    a
}
fn build_atlas()->Texture2D{
    let mut image=Image::gen_image_color((COLS*STRIDE)as u16,(ROWS*STRIDE)as u16,Color::new(0.,0.,0.,0.));
    let mut sprites=vec![ground(),wall(false,3),wall(false,2),wall(false,1),wall(true,3),wall(true,2),wall(true,1),steel()];
    for frame in 0..4{sprites.push(water(frame));}
    sprites.push(forest(false));sprites.push(headquarters());sprites.push(forest(true));sprites.push(ground());
    for kind in TankKind::ALL{for friendly in [true,false]{for frame in 0..3{sprites.push(tank(kind,friendly,frame));}}}
    for(i,sprite)in sprites.iter().enumerate(){
        let ox=(i as u32%COLS)*STRIDE+1;let oy=(i as u32/COLS)*STRIDE+1;
        for y in 0..N{for x in 0..N{image.set_pixel(ox+x,oy+y,sprite.0.get_pixel(x,y));}}
    }
    let texture=Texture2D::from_image(&image);texture.set_filter(FilterMode::Nearest);texture
}
fn draw(index:u32,x:f32,y:f32,size:f32,rotation:f32,tint:Color){
    ATLAS.with(|atlas|draw_texture_ex(atlas,x,y,tint,DrawTextureParams{
        dest_size:Some(vec2(size,size)),
        source:Some(Rect::new(((index%COLS)*STRIDE+1)as f32,((index/COLS)*STRIDE+1)as f32,N as f32,N as f32)),
        rotation,..Default::default()
    }));
}
pub fn tile(t:Tile,x:f32,y:f32,size:f32){
    let index=if let Some((reinforced,hp))=t.wall_stage(){if reinforced{4+3-hp as u32}else{1+3-hp as u32}}
    else{match t{Tile::Steel=>7,Tile::Water=>8+(tick()/16%4)as u32,Tile::Forest=>12,Tile::Base=>13,_=>0}};
    draw(index,x,y,size,0.,WHITE);
}
pub fn canopy(x:f32,y:f32,size:f32){draw(14,x,y,size,0.,WHITE);}
pub fn tank_sprite(p:Vec2,dir:Dir,kind:TankKind,friendly:bool,scale:f32,frame:u32)->Color{
    let index=16+kind as u32*6+if friendly{0}else{3}+frame%3;
    let size=N as f32*scale;let rotation=dir as u8 as f32*std::f32::consts::FRAC_PI_2;
    draw(index,p.x-size/2.,p.y-size/2.,size,rotation,WHITE);
    tank_color(kind,friendly)
}
pub fn vehicle(t:&Tank,friendly:bool,offset:Vec2){
    let p=t.center()+offset;
    let r=HULL as f32/2.;
    draw_rectangle(p.x-r+3.,p.y-r+4.,HULL as f32,HULL as f32,Color::new(0.,0.,0.,0.27));
    let c=tank_sprite(p,t.dir,t.kind,friendly,HULL as f32/N as f32,t.tread_distance/3);
    if t.shield>0{
        let pulse=(tick()/5%4)as f32;
        draw_circle_lines(p.x,p.y,r+3.+pulse,2.,Color::from_rgba(114,205,255,190));
    }
    if t.hp<t.kind.specs().hp||t.kind==TankKind::Heavy{
        let w=HULL as f32-8.;let y=p.y-r-6.;
        draw_rectangle(p.x-w/2.-1.,y-1.,w+2.,6.,rgb(16,19,17));
        draw_rectangle(p.x-w/2.,y,w*t.hp as f32/t.kind.specs().hp as f32,4.,c);
    }
    if t.muzzle_flash>0{
        let d=t.dir.vec();let q=p+d*(r+3.);
        let s=3.+t.muzzle_flash as f32;
        draw_line(q.x-d.x*s,q.y-d.y*s,q.x+d.x*s,q.y+d.y*s,s*0.55,ORANGE);
        draw_circle(q.x,q.y,s*0.52,YELLOW);draw_circle(q.x,q.y,s*0.24,WHITE);
    }
}
pub fn shell(b:&Bullet,offset:Vec2){
    let p=b.pos+offset;let d=b.dir.vec();let length=if b.siege{14.}else if b.damage>1{10.}else{7.};
    let width=if b.siege{5.}else{3.};
    let tail=p-d*length;
    draw_line(tail.x,tail.y,p.x,p.y,width+2.,Color::from_rgba(94,48,23,180));
    draw_line(tail.x,tail.y,p.x,p.y,width,if b.siege{ORANGE}else{YELLOW});
    draw_circle(p.x,p.y,width*0.65,rgb(255,242,184));
}
pub fn effect(fx:Fx,now:u64,offset:Vec2){
    let p=fx.pos+offset;let t=fx.progress(now);
    match fx.kind{
        FxKind::Spark|FxKind::Blast=>{
            let big=fx.kind==FxKind::Blast;
            let radius=if big{30.}else{9.};
            let flame=(1.-t).max(0.);
            let r=radius*(0.50+t*0.75);
            // A bright core, expanding irregular lobes, then rising dark smoke.
            if t<0.7{
                let alpha=((1.-t/0.7)*255.)as u8;
                draw_circle(p.x,p.y,r*0.66,Color::from_rgba(239,70,20,alpha));
                for i in 0..8{
                    let a=i as f32*std::f32::consts::TAU/8.+fx.born as f32*0.17;
                    let q=p+vec2(a.cos(),a.sin())*r*0.46;
                    draw_circle(q.x,q.y,r*0.39,Color::from_rgba(255,133,30,alpha));
                }
                draw_circle(p.x,p.y,r*0.39,Color::from_rgba(255,226,104,alpha));
                draw_circle(p.x,p.y,r*0.19,Color::from_rgba(255,255,222,alpha));
            }
            for i in 0..if big{12}else{5}{
                let angle=i as f32*2.399+fx.born as f32*0.13;
                let q=p+vec2(angle.cos(),angle.sin())*r*(0.7+t);
                draw_rectangle(q.x,q.y,2.+flame*2.,2.+flame*2.,Color::from_rgba(255,181,64,(flame*255.)as u8));
            }
            if big&&t>0.22{
                let alpha=((1.-t)*120.)as u8;
                for i in 0..5{
                    let angle=i as f32*2.4;let q=p+vec2(angle.cos(),angle.sin())*r*0.65+vec2(0.,-t*20.);
                    draw_circle(q.x,q.y,r*0.37,Color::from_rgba(64,60,55,alpha));
                }
            }
        }
        FxKind::Spawn|FxKind::Transform=>{
            let c=if fx.kind==FxKind::Spawn{(140,210,255)}else{(130,255,168)};
            let radius=HULL as f32*(0.35+t*0.55);
            let col=Color::from_rgba(c.0,c.1,c.2,((1.-t)*220.)as u8);
            draw_circle_lines(p.x,p.y,radius,2.,col);
            for i in 0..8{let a=i as f32*std::f32::consts::TAU/8.+t*2.;let q=p+vec2(a.cos(),a.sin())*radius;draw_rectangle(q.x-1.,q.y-1.,3.,3.,col);}
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn raster_art_has_visible_and_transparent_pixels(){
        let sprite=tank(TankKind::Heavy,true,0);
        assert!(sprite.0.get_pixel(16,16).a>0.);
        assert_eq!(sprite.0.get_pixel(31,31).a,0.);
        assert_ne!(wall(false,3).0.bytes,wall(false,1).0.bytes);
        assert_ne!(tank(TankKind::Standard,true,0).0.bytes,tank(TankKind::Standard,true,1).0.bytes);
    }
}
