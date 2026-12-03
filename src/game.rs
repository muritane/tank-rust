use crate::map::{self, Cell, Map, Tile, CELL, H, W};
use macroquad::prelude::*;
use std::collections::VecDeque;

pub const TOTAL_ENEMIES: usize = 12;
const MAX_ACTIVE: usize = 4;
pub const STEP: f32 = 1.0 / 120.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir { Up, Right, Down, Left }
impl Dir {
    pub const ALL: [Self;4] = [Self::Up,Self::Right,Self::Down,Self::Left];
    pub fn delta(self)->(i32,i32){match self {Self::Up=>(0,-1),Self::Right=>(1,0),Self::Down=>(0,1),Self::Left=>(-1,0)}}
    pub fn vec(self)->Vec2 {let (x,y)=self.delta();vec2(x as f32,y as f32)}
    pub fn next(self,c:Cell)->Option<Cell>{let (x,y)=self.delta();map::offset(c,x,y)}
}
pub fn center(c:Cell)->Vec2{vec2((c.0 as f32+0.5)*CELL,(c.1 as f32+0.5)*CELL)}
pub fn cell_at(p:Vec2)->Option<Cell>{if p.x>=0. && p.y>=0. && p.x<W as f32*CELL && p.y<H as f32*CELL {Some(((p.x/CELL) as usize,(p.y/CELL) as usize))}else{None}}
#[derive(Clone,Debug)]
pub struct Tank { pub cell:Cell, pub target:Option<Cell>, pub pos:Vec2, pub dir:Dir, pub cooldown:f32, pub shield:f32, think:f32 }
impl Tank {
    fn new(c:Cell,dir:Dir)->Self{Self{cell:c,target:None,pos:center(c),dir,cooldown:0.,shield:0.,think:0.}}
    fn reserves(&self,c:Cell)->bool{self.cell==c||self.target==Some(c)}
    fn advance(&mut self,speed:f32,dt:f32){if let Some(c)=self.target {let d=center(c)-self.pos;let step=speed*dt;if d.length()<=step {self.pos=center(c);self.cell=c;self.target=None;}else{self.pos+=d.normalize()*step;}} self.cooldown=(self.cooldown-dt).max(0.);self.shield=(self.shield-dt).max(0.);self.think=(self.think-dt).max(0.);}
}
#[derive(Clone,Copy,Debug)]
pub struct Bullet { pub pos:Vec2, pub dir:Dir, pub friendly:bool }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Status { Playing, Won, Lost }
#[derive(Clone,Copy,Default)]
pub struct Input {pub dir:Option<Dir>, pub fire:bool}
pub struct Game {pub map:Map,pub player:Option<Tank>,pub enemies:Vec<Tank>,pub bullets:Vec<Bullet>,pub lives:u32,pub kills:usize,pub status:Status, pub base_alive:bool,spawned:usize, spawn_timer:f32, respawn:f32, player_spawn:Cell, base:Cell, enemy_spawns:Vec<Cell>, tick:u64}
impl Game {
    pub fn new(map:Map)->Result<Self,String>{map.validate()?;let player_spawn=map.find(Tile::Player)[0];let base=map.find(Tile::Base)[0];let enemy_spawns=map.find(Tile::Enemy);let mut p=Tank::new(player_spawn,Dir::Up);p.shield=1.5;Ok(Self{map,player:Some(p),enemies:vec![],bullets:vec![],lives:3,kills:0,status:Status::Playing,base_alive:true,spawned:0,spawn_timer:0.,respawn:0.,player_spawn,base,enemy_spawns,tick:0})}
    fn open(&self,c:Cell,skip:Option<usize>,player:bool)->bool{!self.map.get(c).blocks_tank() && (player||!self.player.as_ref().is_some_and(|p|p.reserves(c))) && !self.enemies.iter().enumerate().any(|(i,e)|Some(i)!=skip&&e.reserves(c))}
    fn shoot(bullets:&mut Vec<Bullet>,tank:&mut Tank,friendly:bool){if tank.cooldown<=0. {bullets.push(Bullet{pos:tank.pos+tank.dir.vec()*11.,dir:tank.dir,friendly});tank.cooldown=if friendly{0.29}else{0.95};}}
    // Reverse breadth-first distance field. Bricks are allowed in the route:
    // an enemy must stop and shoot them before it can continue.
    fn distances(&self)->[[u16;W];H]{let mut d=[[u16::MAX;W];H];let mut q=VecDeque::from([self.base]);d[self.base.1][self.base.0]=0;while let Some(c)=q.pop_front(){for n in map::neighbors(c){if d[n.1][n.0]==u16::MAX && !matches!(self.map.get(n),Tile::Steel|Tile::Water){d[n.1][n.0]=d[c.1][c.0]+1;q.push_back(n);}}}d}
    pub fn update(&mut self,input:Input,dt:f32){
        if self.status!=Status::Playing{return;}self.tick+=1;
        self.spawn_timer-=dt;self.respawn-=dt;
        if self.player.is_none()&&self.lives>0&&self.respawn<=0.&&self.open(self.player_spawn,None,true){let mut p=Tank::new(self.player_spawn,Dir::Up);p.shield=2.;self.player=Some(p);}
        if self.spawned<TOTAL_ENEMIES&&self.enemies.len()<MAX_ACTIVE&&self.spawn_timer<=0.{let len=self.enemy_spawns.len();if let Some(c)=(0..len).map(|i|self.enemy_spawns[(i+self.spawned)%len]).find(|&c|self.open(c,None,false)){self.enemies.push(Tank::new(c,Dir::Down));self.spawned+=1;self.spawn_timer=1.2;}}
        if let Some(p)=self.player.as_mut(){p.advance(115.,dt);}
        let player_move=self.player.as_ref().filter(|p|p.target.is_none()).and_then(|p|input.dir.map(|dir|(dir,dir.next(p.cell).filter(|&c|self.open(c,None,true)))));
        if let Some(p)=self.player.as_mut(){if let Some((dir,to))=player_move{p.dir=dir;p.target=to;}if input.fire{Self::shoot(&mut self.bullets,p,true);}}
        let distance=self.distances();
        for i in 0..self.enemies.len(){
            self.enemies[i].advance(73.,dt);
            let e=&self.enemies[i];let c=e.cell;
            if e.target.is_none()&&e.think<=0.{
                let mut options:Vec<_>=Dir::ALL.into_iter().filter_map(|dir|{let n=dir.next(c)?;let tile=self.map.get(n);if matches!(tile,Tile::Steel|Tile::Water){return None;}if !matches!(tile,Tile::Brick|Tile::Base)&&!self.open(n,Some(i),false){return None;} let tie=(dir as u64+self.tick/60+i as u64)%4;Some((distance[n.1][n.0],tie,dir,n,tile))}).collect();
                options.sort_by_key(|v|(v.0,v.1));
                if let Some(&(_,_,dir,n,tile))=options.first(){let e=&mut self.enemies[i];e.dir=dir;if matches!(tile,Tile::Brick|Tile::Base){Self::shoot(&mut self.bullets,e,false);e.think=0.15;}else{e.target=Some(n);}}
                else {self.enemies[i].think=0.2;}
            }
            // Periodic fire in the current movement direction.
            if (self.tick+i as u64*19)%53==0{Self::shoot(&mut self.bullets,&mut self.enemies[i],false);}
        }
        let mut survivors=Vec::with_capacity(self.bullets.len());
        for mut b in std::mem::take(&mut self.bullets){
            b.pos+=b.dir.vec()*300.*dt;
            let Some(c)=cell_at(b.pos) else {continue};
            match self.map.get(c){Tile::Brick=>{self.map.set(c,Tile::Floor);continue},Tile::Steel=>continue,Tile::Base=>{self.base_alive=false;self.map.set(c,Tile::Floor);self.status=Status::Lost;continue},_=>{}}
            if b.friendly {if let Some(i)=self.enemies.iter().position(|e|hit(e.pos,b.pos)){self.enemies.remove(i);self.kills+=1;continue;}}
            else if let Some(p)=self.player.as_ref(){if hit(p.pos,b.pos){if p.shield<=0.{self.player=None;self.lives-=1;self.respawn=1.;if self.lives==0{self.status=Status::Lost;}}continue;}}
            survivors.push(b);
        }
        self.bullets=survivors;
        // Opposing shells cancel on contact.
        let mut dead=vec![false;self.bullets.len()];for i in 0..self.bullets.len(){if dead[i]{continue;}for j in i+1..self.bullets.len(){if !dead[j]&&self.bullets[i].friendly!=self.bullets[j].friendly&&self.bullets[i].pos.distance(self.bullets[j].pos)<6.{dead[i]=true;dead[j]=true;break;}}}let mut i=0;self.bullets.retain(|_|{let keep=!dead[i];i+=1;keep});
        if self.status==Status::Playing&&self.kills==TOTAL_ENEMIES{self.status=Status::Won;}
    }
}
fn hit(a:Vec2,b:Vec2)->bool{let d=(a-b).abs();d.x<=12.&&d.y<=12.}
#[cfg(test)]
mod tests{use super::*;
    #[test]fn spawn_and_move(){let mut g=Game::new(Map::default_map()).unwrap();let start=g.player.as_ref().unwrap().pos;for _ in 0..45{g.update(Input{dir:Some(Dir::Right),fire:false},STEP);}assert!(g.player.as_ref().unwrap().pos.x>start.x);assert!(!g.enemies.is_empty());}
    #[test]fn brick_destroyed(){let mut g=Game::new(Map::default_map()).unwrap();let c=(4,4);g.map.set(c,Tile::Brick);g.bullets.push(Bullet{pos:center(c),dir:Dir::Right,friendly:true});g.update(Input::default(),STEP);assert_eq!(g.map.get(c),Tile::Floor);}
    #[test]fn base_loss(){let mut g=Game::new(Map::default_map()).unwrap();g.bullets.push(Bullet{pos:center(g.base),dir:Dir::Up,friendly:false});g.update(Input::default(),STEP);assert_eq!(g.status,Status::Lost);}
    #[test]fn steel_survives(){let mut g=Game::new(Map::default_map()).unwrap();let c=(4,4);g.map.set(c,Tile::Steel);g.bullets.push(Bullet{pos:center(c),dir:Dir::Right,friendly:true});g.update(Input::default(),STEP);assert_eq!(g.map.get(c),Tile::Steel);assert!(g.bullets.is_empty());}
}
