//! Team knowledge, weighted route search and material-aware tactical choices.
use crate::{game::{Ai,Dir,Tank},map::{self,Cell,Map,Pos,Tile,H,HULL,UNIT,W},tank::TankKind};
use macroquad::prelude::*;
use serde::{Deserialize,Serialize};
use std::{cmp::Reverse,collections::BinaryHeap};

pub const FRONT:i32=W as i32*UNIT+H as i32*UNIT;
pub const SIDE:i32=3*UNIT;
pub const REAR:i32=UNIT;
const MEMORY:u64=1200;
const FORTIFICATION:usize=4;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Knowledge{
    pub tiles:Vec<u8>,pub seen:Vec<u64>,pub visits:Vec<u32>,
    pub contact:Option<(Cell,u64)>,
}
impl Default for Knowledge{
    fn default()->Self{Self{tiles:vec![0;W*H],seen:vec![0;W*H],visits:vec![0;W*H],contact:None}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Intent{#[default] Explore,Hunt,Assault,Guard,Pickup,Patrol,Yield}
impl Intent{
    pub fn label(self)->&'static str{match self{Self::Explore=>"Explore",Self::Hunt=>"Intercept",Self::Assault=>"Assault HQ",Self::Guard=>"Guard HQ",Self::Pickup=>"Upgrade",Self::Patrol=>"Patrol",Self::Yield=>"Yield"}}
}
#[derive(Clone,Copy)]
pub struct PlanPolicy{
    pub mode:Ai,pub friendly:bool,pub siege:bool,pub hq:Option<Cell>,
    pub pickup:Option<(Cell,i32)>,pub heading:Dir,pub avoid:Option<Cell>,
    pub local_contact:Option<Cell>,
}
pub struct Plan{pub intent:Intent,pub route:Vec<Cell>}
fn distance(a:Cell,b:Cell)->usize{a.0.abs_diff(b.0)+a.1.abs_diff(b.1)}
fn center_cell(c:Cell)->Cell{(c.0+map::FOOTPRINT/2,c.1+map::FOOTPRINT/2)}
fn hq_distance(c:Cell,hq:Cell)->usize{
    let x=c.0.clamp(hq.0,hq.0+map::FOOTPRINT-1);
    let y=c.1.clamp(hq.1,hq.1+map::FOOTPRINT-1);
    distance(c,(x,y))
}
pub fn protected_wall(map:&Map,c:Cell,hq:Option<Cell>)->bool{
    hq.is_some_and(|b|map.segment_at(c).map_or_else(||hq_distance(c,b)<=FORTIFICATION,|s|s.cells().any(|n|hq_distance(n,b)<=FORTIFICATION)))
}
impl Knowledge{
    pub fn valid(&self)->bool{self.tiles.len()==W*H&&self.seen.len()==W*H&&self.visits.len()==W*H&&self.tiles.iter().all(|&b|b==0||Tile::from_char(b as char).is_some())&&self.contact.is_none_or(|((x,y),_)|x<W&&y<H)}
    pub fn learn(&mut self,c:Cell,t:Tile,tick:u64){let i=c.1*W+c.0;self.tiles[i]=t.ch()as u8;self.seen[i]=tick.saturating_add(1);}
    pub fn tile(&self,c:Cell)->Option<Tile>{Tile::from_char(self.tiles[c.1*W+c.0]as char)}
    pub fn recent_contact(&self,tick:u64)->Option<Cell>{self.contact.filter(|&(_,at)|tick.saturating_sub(at)<=MEMORY).map(|(c,_)|c)}
    pub fn visit(&mut self,c:Cell){let i=c.1*W+c.0;self.visits[i]=self.visits[i].saturating_add(1);}
    fn entry_cost(&self,c:Cell,policy:PlanPolicy)->Option<u32>{
        if c.0+map::FOOTPRINT>W||c.1+map::FOOTPRINT>H{return None;}
        let mut cost=4;
        for y in c.1..c.1+map::FOOTPRINT{for x in c.0..c.0+map::FOOTPRINT{
            let n=(x,y);
            match self.tile(n){
                None=>cost+=1,
                Some(t) if t.blocks_tank()=>{
                    if !t.can_demolish(policy.siege)||policy.friendly&&policy.hq.is_some_and(|b|hq_distance(n,b)<=FORTIFICATION+2){return None;}
                    // Charge for every obstructing cell and remaining damage stage.
                    cost+=t.wall_stage().map_or(24,|(_,hp)|12*hp as u32);
                }
                _=>{}
            }
        }}
        if policy.avoid==Some(c){cost+=120;}
        Some(cost)
    }
    fn frontier(&self,c:Cell)->i32{
        let mut unknown=0;
        for dy in -3..=5{for dx in -3..=5{if let Some(n)=map::offset(c,dx,dy){if self.tile(n).is_none(){unknown+=1;}}}}
        unknown
    }
    /// Weighted shortest paths over remembered terrain only. All intents compete
    /// on the same reachable destinations; the selected profile merely biases them.
    pub fn plan(&self,start:Cell,policy:PlanPolicy,blocked:&[Pos],tick:u64,seed:usize)->Option<Plan>{
        let mut queue=BinaryHeap::new();let mut dist=vec![u32::MAX;W*H];let mut prev=vec![None;W*H];
        let si=start.1*W+start.0;dist[si]=0;queue.push(Reverse((0u32,si)));
        let enemy_hq:Vec<_>=(0..W*H).filter(|&i|self.tiles[i]==b'B').map(|i|(i%W,i/W)).collect();
        let contact=policy.local_contact.or_else(||self.recent_contact(tick));
        let freshness=if policy.local_contact.is_some(){30}else{self.contact.map_or(0,|(_,at)|30-(tick.saturating_sub(at).min(MEMORY)*30/MEMORY)as i32)};
        let mut best:Option<(i32,usize,Intent)>=None;
        while let Some(Reverse((d,i)))=queue.pop(){
            if d!=dist[i]{continue;}
            let c=(i%W,i/W);
            if i!=si{
                let p=center_cell(c);
                let revisit=self.visits[i].min(35)as i32*3;
                let travel=d.min(10000)as i32;
                let cover=(c.1..c.1+map::FOOTPRINT).flat_map(|y|(c.0..c.0+map::FOOTPRINT).map(move|x|(x,y))).filter(|&n|self.tile(n)==Some(Tile::Forest)).count() as i32;
                let unknown=self.frontier(c);
                let mut choices=vec![(if unknown>0{22+unknown.min(25)*2+if policy.mode==Ai::Sweep{12}else{0}}else{8},if unknown>0{Intent::Explore}else{Intent::Patrol})];
                if let Some(target)=contact{
                    let gap=distance(p,target)as i32;
                    choices.push((106+freshness+if policy.mode==Ai::Hunt{22}else{0}-gap*7+cover*2,Intent::Hunt));
                }
                if policy.friendly{
                    if let Some(hq)=policy.hq{
                        let gap=hq_distance(p,hq)as i32;
                        let threat=contact.map_or(0,|n|if hq_distance(n,hq)<=10{35}else{0});
                        choices.push((66+threat+cover*3-(gap-5).abs()*9,Intent::Guard));
                    }
                }else if let Some(gap)=enemy_hq.iter().map(|&b|distance(p,b)).min(){
                    choices.push((120+if policy.mode==Ai::Assault{26}else{0}-gap as i32*7,Intent::Assault));
                }
                if let Some((pickup,gain))=policy.pickup{
                    let gap=distance(c,pickup)as i32;
                    choices.push((90+gain.min(55)-gap*12,Intent::Pickup));
                }
                for (value,intent) in choices{
                    let score=value-travel-revisit+cover+unknown.min(18)/3;
                    if best.is_none_or(|(old,_,_)|score>old){best=Some((score,i,intent));}
                }
            }
            for k in 0..4{
                let dir=Dir::ALL[(k+seed)%4];let Some(n)=dir.next(c)else{continue;};
                let Some(cost)=self.entry_cost(n,policy)else{continue;};
                if blocked.iter().any(|&p|map::overlaps(map::anchor(n),p)){continue;}
                let j=n.1*W+n.0;
                let turn=if i==si&&dir!=policy.heading{4}else{0};
                let candidate=d.saturating_add(cost+turn);
                if candidate<dist[j]{dist[j]=candidate;prev[j]=Some(i);queue.push(Reverse((candidate,j)));}
            }
        }
        let (_,mut i,intent)=best?;
        let mut route=Vec::new();
        while i!=si{route.push((i%W,i/W));i=prev[i]?;}
        route.reverse();
        Some(Plan{intent,route})
    }
}
/// Full forward field to the edge of the map; short peripheral and rear sensing.
/// Occluding terrain still blocks the actual line of sight.
pub fn in_cone(t:&Tank,p:Vec2)->bool{
    let v=p-t.center();let d=t.dir.vec();let forward=v.dot(d);let lateral=v.dot(vec2(-d.y,d.x)).abs();
    if forward<0.{v.length()<=REAR as f32}
    else if forward<=SIDE as f32{lateral<=SIDE as f32}
    else{lateral<=forward*0.65+UNIT as f32}
}
fn opaque(t:Tile)->bool{t.is_wall()||matches!(t,Tile::Base|Tile::Forest)}
pub fn visible(map:&Map,from:Vec2,to:Vec2,concealed:bool)->bool{
    let Some(end)=crate::game::cell_at(to)else{return false;};
    let Some(mut c)=crate::game::cell_at(from)else{return false;};
    if concealed&&map.get(end)==Tile::Forest&&from.distance(to)>UNIT as f32*1.5{return false;}
    if c==end{return true;}
    let v=to-from;
    let dx=if v.x>0.{1}else if v.x<0.{-1}else{0};
    let dy=if v.y>0.{1}else if v.y<0.{-1}else{0};
    let unit=UNIT as f32;
    let crossing=|coordinate:f32,cell:usize,step:i32,delta:f32|{
        if step==0{f32::INFINITY}else{
            let boundary=(cell as f32+if step>0{1.}else{0.})*unit;
            ((boundary-coordinate)/delta).max(0.)
        }
    };
    let mut tx=crossing(from.x,c.0,dx,v.x);let mut ty=crossing(from.y,c.1,dy,v.y);
    let stepx=if dx==0{f32::INFINITY}else{unit/v.x.abs()};
    let stepy=if dy==0{f32::INFINITY}else{unit/v.y.abs()};
    for _ in 0..W+H{
        let next=if (tx-ty).abs()<0.00001{
            // A ray touching the corner of opaque terrain is conservatively occluded.
            for n in [map::offset(c,dx,0),map::offset(c,0,dy)].into_iter().flatten(){
                if n!=end&&opaque(map.get(n)){return false;}
            }
            tx+=stepx;ty+=stepy;map::offset(c,dx,dy)
        }else if tx<ty{tx+=stepx;map::offset(c,dx,0)}
        else{ty+=stepy;map::offset(c,0,dy)};
        let Some(n)=next else{return false;};
        if n==end{return true;}
        if opaque(map.get(n)){return false;}
        c=n;
    }
    false
}
pub fn detects(map:&Map,observer:&Tank,target:&Tank)->bool{in_cone(observer,target.center())&&visible(map,observer.center(),target.center(),true)}
pub fn observe(k:&mut Knowledge,map:&Map,t:&Tank,hostiles:&[Tank],tick:u64){
    let p=t.center();
    for y in 0..H{for x in 0..W{
        let q=vec2((x as f32+0.5)*UNIT as f32,(y as f32+0.5)*UNIT as f32);
        if in_cone(t,q)&&visible(map,p,q,false){k.learn((x,y),map.get((x,y)),tick);}
    }}
    if let Some(enemy)=hostiles.iter().filter(|e|detects(map,t,e)).min_by(|a,b|p.distance_squared(a.center()).total_cmp(&p.distance_squared(b.center()))){
        if let Some(c)=crate::game::cell_at(enemy.center()){k.contact=Some((c,tick));}
    }else if let Some((c,at))=k.contact{
        // If a remembered contact is now clearly empty, do not pursue its ghost.
        // Never erase another teammate's observation from the current sensor tick.
        let q=vec2((c.0 as f32+0.5)*UNIT as f32,(c.1 as f32+0.5)*UNIT as f32);
        if at<tick&&map.get(c)!=Tile::Forest&&in_cone(t,q)&&visible(map,p,q,true){k.contact=None;}
    }
}
/// Value is based on actual armor, damage/reload, mobility and siege capability,
/// not just price. Low remaining armor makes a repair/transformation more useful.
pub fn pickup_gain(t:&Tank,kind:TankKind,friendly:bool)->i32{
    let value=|k:TankKind,hp:u8|{
        let s=k.specs();hp as i32*24+s.damage as i32*960/s.reload as i32+s.speed as i32/4+s.projectile_speed as i32/24+if s.siege{if friendly{8}else{28}}else{0}
    };
    value(kind,kind.specs().hp)-value(t.kind,t.hp)
}
pub fn expected_pickup_gain(t:&Tank,friendly:bool)->i32{
    TankKind::ALL.into_iter().map(|k|pickup_gain(t,k,friendly)).sum::<i32>()/TankKind::ALL.len()as i32
}
/// Teammate safety remains conservative; true geometry is used only for firing
/// safety and physical collision, never to reveal a hidden hostile.
pub fn safe_fire(map:&Map,t:&Tank,dir:Dir,friends:&[Pos],limit:f32)->bool{
    let _=map;let d=dir.vec();let p=t.center();let side=vec2(-d.y,d.x);
    !friends.iter().any(|f|{let q=vec2((f.0+HULL/2)as f32,(f.1+HULL/2)as f32)-p;
        q.dot(d)>0.&&q.dot(d)<limit+HULL as f32/2.&&q.dot(side).abs()<HULL as f32/2.+4.
    })
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Shot{Open,Wall,Base,Unsafe}
fn shot_lane(map:&Map,t:&Tank,dir:Dir,limit:f32,friendly:bool,hq:Option<Cell>)->Shot{
    let d=dir.vec();let side=vec2(-d.y,d.x)*3.;let p=t.center();
    for i in HULL/2..=limit.ceil()as i32{
        let q=p+d*i as f32;
        let mut hit=Shot::Open;
        for point in [q,q+side,q-side]{
            let Some(c)=crate::game::cell_at(point)else{continue;};
            let tile=map.get(c);
            if tile==Tile::Base{if friendly{return Shot::Unsafe;}hit=Shot::Base;}
            if tile.is_wall(){
                if friendly&&protected_wall(map,c,hq){return Shot::Unsafe;}
                if !tile.can_demolish(t.kind.specs().siege){return Shot::Unsafe;}
                hit=Shot::Wall;
            }
        }
        if hit!=Shot::Open{return hit;}
    }
    Shot::Open
}
pub fn breach_safe(map:&Map,t:&Tank,dir:Dir,friends:&[Pos],friendly:bool,hq:Option<Cell>)->bool{
    let limit=(HULL/2+UNIT*2)as f32;
    safe_fire(map,t,dir,friends,limit)&&shot_lane(map,t,dir,limit,friendly,hq)==Shot::Wall
}
pub fn firing_direction(map:&Map,t:&Tank,hostiles:&[Tank],friends:&[Pos],friendly:bool,hq:Option<Cell>)->Option<Dir>{
    let p=t.center();
    for dir in Dir::ALL{
        let d=dir.vec();let side=vec2(-d.y,d.x);
        let target=hostiles.iter().filter(|e|{let v=e.center()-p;v.dot(d)>0.&&v.dot(side).abs()<HULL as f32/2.&&detects(map,t,e)})
            .map(|e|(e.center()-p).dot(d)).min_by(|a,b|a.total_cmp(b));
        if let Some(dist)=target{if safe_fire(map,t,dir,friends,dist)&&shot_lane(map,t,dir,dist,friendly,hq)==Shot::Open{return Some(dir);}}
    }
    None
}
/// Fire towards a remembered HQ only if its firing lane reaches the base or
/// a wall this gun can remove. No true-map coordinates are given to enemies.
pub fn hq_fire(k:&Knowledge,map:&Map,t:&Tank,friends:&[Pos])->Option<Dir>{
    let p=t.center();
    for dir in Dir::ALL{
        let d=dir.vec();let side=vec2(-d.y,d.x);
        let target=(0..W*H).filter(|&i|k.tiles[i]==b'B').filter_map(|i|{
            let q=vec2((i%W)as f32*UNIT as f32+UNIT as f32/2.,(i/W)as f32*UNIT as f32+UNIT as f32/2.)-p;
            (q.dot(d)>0.&&q.dot(side).abs()<=UNIT as f32/2.).then_some(q.dot(d))
        }).min_by(|a,b|a.total_cmp(b));
        if let Some(dist)=target{
            if safe_fire(map,t,dir,friends,dist)&&matches!(shot_lane(map,t,dir,dist,false,None),Shot::Wall|Shot::Base){return Some(dir);}
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_and_occlusion() {
        let mut m = Map::default_map();
        for y in 0..7 {
            for x in 0..8 {
                m.set((x, y), Tile::Floor);
            }
        }
        m.set((3, 2), Tile::Forest);
        let a = vec2(2.5 * 18., 2.5 * 18.);
        let b = vec2(4.5 * 18., 2.5 * 18.);
        assert!(!visible(&m, a, b, false));
        assert!(visible(&m, a, vec2(3.5 * 18., 2.5 * 18.), false));
        m.set((3, 2), Tile::Water);
        assert!(visible(&m, a, b, false));
        let k = Knowledge::default();
        assert!(k.tile((3, 2)).is_none());
    }
}


#[cfg(test)]
#[test]
fn remembered_materials_and_protection(){
    let mut k=Knowledge::default();k.learn((4,4),Tile::ReinforcedDamaged,1);
    let policy=PlanPolicy{mode:Ai::Sweep,friendly:false,siege:false,hq:None,pickup:None,heading:Dir::Down,avoid:None,local_contact:None};
    assert!(k.entry_cost((3,3),policy).is_none());
    assert!(k.entry_cost((3,3),PlanPolicy{siege:true,..policy}).is_some());
    k.learn((4,4),Tile::Brick,2);
    assert!(k.entry_cost((3,3),PlanPolicy{friendly:true,hq:Some((6,6)),..policy}).is_none());
    k.learn((4,4),Tile::Water,3);assert!(k.entry_cost((3,3),PlanPolicy{siege:true,..policy}).is_none());
}
#[cfg(test)]
#[test]
fn planner_returns_contiguous_route(){
    let mut k=Knowledge::default();
    for y in 0..H{for x in 0..W{k.learn((x,y),Tile::Floor,1);}}
    k.contact=Some(((20,20),1));
    let p=PlanPolicy{mode:Ai::Sweep,friendly:false,siege:false,hq:None,pickup:None,heading:Dir::Down,avoid:None,local_contact:None};
    let route=k.plan((5,5),p,&[],1,0).unwrap();
    assert_eq!(route.intent,Intent::Hunt);assert!(route.route.len()>1);
    let mut prev=(5,5);for c in route.route{assert_eq!(distance(prev,c),1);prev=c;}
}
