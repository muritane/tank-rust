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
    #[serde(default)] pub tracks:Vec<Track>,
    #[serde(default)] pub hq_estimates:Vec<HqEstimate>,
    #[serde(default="empty_checks")] pub checked:Vec<u64>,
}
fn empty_checks()->Vec<u64>{vec![0;W*H]}
impl Default for Knowledge{
    fn default()->Self{Self{tiles:vec![0;W*H],seen:vec![0;W*H],visits:vec![0;W*H],contact:None,tracks:Vec::new(),hq_estimates:Vec::new(),checked:empty_checks()}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Intent{#[default] Explore,Hunt,Assault,Guard,Pickup,Patrol,Yield,Investigate,SearchHostile,SearchHq}
impl Intent{
    pub fn label(self)->&'static str{match self{Self::Explore=>"Explore",Self::Hunt=>"Intercept",Self::Assault=>"Assault HQ",Self::Guard=>"Guard HQ",Self::Pickup=>"Upgrade",Self::Patrol=>"Patrol",Self::Yield=>"Yield",Self::Investigate=>"Breach suspected HQ",Self::SearchHostile=>"Search tanks",Self::SearchHq=>"Locate HQ"}}
}
#[derive(Clone,Copy)]
pub struct PlanPolicy{
    pub mode:Ai,pub friendly:bool,pub siege:bool,pub hq:Option<Cell>,
    pub pickup:Option<(Cell,i32)>,pub heading:Dir,pub avoid:Option<Cell>,
    pub local_contact:Option<Cell>,
    pub kind:TankKind,pub has_hq:bool,
}
pub struct Plan{pub intent:Intent,pub route:Vec<Cell>}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
pub struct Track {
    pub id:u32,
    pub position:Pos, // observed center, never a hidden position
    pub velocity:(f32,f32), // pixels / simulation tick, estimated from two sightings
    pub seen:u64,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
pub struct HqEstimate {
    pub cell:Cell, // center of a possible HQ footprint, or observed HQ tile
    pub confidence:u8, // heuristic score, not calibrated probability
    pub confirmed:bool,
    pub wall_evidence:u8,
}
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
    pub fn valid(&self)->bool{self.tiles.len()==W*H&&self.checked.len()==W*H&&self.seen.len()==W*H&&self.visits.len()==W*H&&self.tiles.iter().all(|&b|b==0||Tile::from_char(b as char).is_some())&&self.contact.is_none_or(|((x,y),_)|x<W&&y<H)&&self.tracks.len()<=128&&self.tracks.iter().all(|t|t.id>0&&t.position.0>=0&&t.position.1>=0&&t.position.0<W as i32*UNIT&&t.position.1<H as i32*UNIT&&t.velocity.0.is_finite()&&t.velocity.1.is_finite()&&t.velocity.0.abs()<=2.&&t.velocity.1.abs()<=2.)&&self.hq_estimates.len()<=3&&self.hq_estimates.iter().all(|h|h.cell.0<W&&h.cell.1<H&&h.confidence<=100)}
    pub fn learn(&mut self,c:Cell,t:Tile,tick:u64){let i=c.1*W+c.0;self.tiles[i]=t.ch()as u8;self.seen[i]=tick.saturating_add(1);}
    pub fn tile(&self,c:Cell)->Option<Tile>{Tile::from_char(self.tiles[c.1*W+c.0]as char)}
    pub fn recent_contact(&self,tick:u64)->Option<Cell>{self.contact.filter(|&(_,at)|tick.saturating_sub(at)<=MEMORY).map(|(c,_)|c)}
    pub fn record(&mut self,id:u32,pos:Pos,tick:u64){
        if id==0{return;}
        if let Some(t)=self.tracks.iter_mut().find(|t|t.id==id){
            if tick<=t.seen{return;}
            let dt=(tick-t.seen)as f32;
            let velocity=if dt<=120.{(((pos.0-t.position.0)as f32/dt).clamp(-2.,2.),((pos.1-t.position.1)as f32/dt).clamp(-2.,2.))}else{(0.,0.)};
            *t=Track{id,position:pos,velocity,seen:tick};
        }else if self.tracks.len()<128{
            self.tracks.push(Track{id,position:pos,velocity:(0.,0.),seen:tick});
        }
    }
    pub fn prediction(&self,t:&Track,tick:u64)->Option<(Cell,u8)>{
        let age=tick.saturating_sub(t.seen);
        if age>MEMORY{return None;}
        // Predict at most 1.5 seconds, and never through a remembered solid obstacle.
        let horizon=(age+30).min(180)as f32;
        let mut p=vec2(t.position.0 as f32,t.position.1 as f32);
        let v=vec2(t.velocity.0,t.velocity.1);
        let n=(horizon*v.length()/4.).ceil().max(1.)as usize;
        for _ in 0..n{
            let q=p+v*horizon/n as f32;
            let Some(c)=crate::game::cell_at(q)else{break;};
            let half=HULL as f32/2.;
            let lo=crate::game::cell_at(q-vec2(half,half));
            let hi=crate::game::cell_at(q+vec2(half-1.,half-1.));
            let Some((lo,hi))=lo.zip(hi)else{break;};
            if (lo.1..=hi.1).any(|y|(lo.0..=hi.0).any(|x|self.tile((x,y)).is_some_and(Tile::blocks_tank))){break;}
            let _=c;
            p=q;
        }
        let c=crate::game::cell_at(p)?;
        Some((c,(100-age*90/MEMORY)as u8))
    }
    pub fn expected_hostile(&self,start:Cell,tick:u64)->Option<(Cell,u8)>{
        self.tracks.iter().filter_map(|t|self.prediction(t,tick).map(|(c,confidence)|(c,confidence,t.id)))
            .max_by_key(|&(c,confidence,id)|confidence as i32-distance(c,start)as i32*3+if id<=3{8}else{0})
            .map(|(c,confidence,_)|(c,confidence))
    }
    /// HQ belief is derived solely from observed terrain. An unknown 3x3
    /// footprint beside defensive walls is a candidate; seen empty cells rule it out.
    pub fn refresh_hq_estimates(&mut self,has_hq:bool){
        self.hq_estimates.clear();
        if !has_hq{return;}
        if let Some(i)=self.tiles.iter().position(|&b|b==b'B'){
            self.hq_estimates.push(HqEstimate{cell:(i%W,i/W),confidence:100,confirmed:true,wall_evidence:0});
            return;
        }
        let mut candidates=Vec::new();
        for y in 0..=H-map::FOOTPRINT{for x in 0..=W-map::FOOTPRINT{
            if !self.possible_hq((x,y)){continue;}
            let mut walls=0u8;let mut observed=0u8;
            for dy in -2..=4{for dx in -2..=4{
                if (0..3).contains(&dx)&&(0..3).contains(&dy){continue;}
                if let Some(n)=map::offset((x,y),dx,dy){if let Some(tile)=self.tile(n){observed+=1;if tile.is_wall(){walls+=1;}}}
            }}
            // Require evidence before guessing. Favor wall clusters and the
            // unknown space immediately behind them, not an arbitrary hidden HQ.
            if walls<3{continue;}
            let c=center_cell((x,y));
            let confidence=(15+walls as u16*3+observed as u16/3).min(85)as u8;
            candidates.push(HqEstimate{cell:c,confidence,confirmed:false,wall_evidence:walls});
        }}
        candidates.sort_by_key(|h|Reverse(h.confidence));
        for h in candidates{
            if self.hq_estimates.iter().all(|old|distance(old.cell,h.cell)>=5){self.hq_estimates.push(h);}
            if self.hq_estimates.len()==3{break;}
        }
    }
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
                    cost+=t.wall_stage().map_or(24,|(_,hp)|6*hp as u32)*policy.kind.role().demolition;
                }
                _=>{}
            }
        }}
        if policy.avoid==Some(c){cost+=120;}
        Some(cost)
    }
    /// A target requires a full hull footprint. Darkness alone is not useful.
    fn possible_hostile(&self,c:Cell)->bool{
        c.0+map::FOOTPRINT<=W&&c.1+map::FOOTPRINT<=H
            &&(c.1..c.1+map::FOOTPRINT).all(|y|(c.0..c.0+map::FOOTPRINT).all(|x|
                self.tile((x,y)).is_none_or(|t|!t.blocks_tank())))
    }
    fn possible_hq(&self,c:Cell)->bool{
        c.0+map::FOOTPRINT<=W&&c.1+map::FOOTPRINT<=H
            &&(c.1..c.1+map::FOOTPRINT).all(|y|(c.0..c.0+map::FOOTPRINT).all(|x|self.tile((x,y)).is_none()))
    }
    fn search_scores(&self,tick:u64,search_hostile:bool,search_hq:bool)->(Vec<i32>,Vec<i32>){
        let mut hostile=vec![0;W*H];let mut hq=vec![0;W*H];
        for y in 0..=H-map::FOOTPRINT{
            for x in 0..=W-map::FOOTPRINT{
                let c=(x,y);let p=center_cell(c);let i=y*W+x;
                if search_hostile&&self.possible_hostile(c){
                    // A moving target may return to known ground; terrain memory
                    // and the time of the last visual check are different things.
                    let at=self.checked[p.1*W+p.0];
                    let age=tick.saturating_add(1).saturating_sub(at);
                    let uncertainty=if at==0{100}else{(age.min(600)*100/600)as i32};
                    let forest=(c.1..c.1+map::FOOTPRINT).any(|yy|(c.0..c.0+map::FOOTPRINT).any(|xx|self.tile((xx,yy))==Some(Tile::Forest)));
                    hostile[i]=if uncertainty>=15{uncertainty+if forest{12}else{0}}else{0};
                }
                if search_hq&&self.possible_hq(c){hq[i]=100;}
            }
        }
        (hostile,hq)
    }
    /// Weighted shortest paths over remembered terrain only. All intents compete
    /// on the same reachable destinations; the selected profile merely biases them.
    pub fn plan(&self,start:Cell,policy:PlanPolicy,blocked:&[Pos],tick:u64,seed:usize)->Option<Plan>{
        let mut queue=BinaryHeap::new();let mut dist=vec![u32::MAX;W*H];let mut prev=vec![None;W*H];
        let si=start.1*W+start.0;dist[si]=0;queue.push(Reverse((0u32,si)));
        let enemy_hq:Vec<_>=(0..W*H).filter(|&i|self.tiles[i]==b'B').map(|i|(i%W,i/W)).collect();
        let role=policy.kind.role();
        let predicted=self.expected_hostile(center_cell(start),tick);
        let contact=policy.local_contact.or(predicted.map(|(c,_)|c)).or_else(||self.recent_contact(tick));
        let confidence=if policy.local_contact.is_some(){100}else{predicted.map_or_else(||self.contact.filter(|&(_,at)|tick.saturating_sub(at)<=MEMORY).map_or(0,|(_,at)|(100-tick.saturating_sub(at)*100/MEMORY)as i32),|(_,confidence)|confidence as i32)};
        let freshness=confidence*30/100;
        let hq_known=!enemy_hq.is_empty();
        let hq_uncertainty=if policy.friendly||!policy.has_hq||hq_known{0}else{100-self.hq_estimates.iter().map(|h|h.confidence as i32).max().unwrap_or(0)};
        let (hostile_search,hq_search)=self.search_scores(tick,confidence<65,hq_uncertainty>0);
        let mut best:Option<(i32,usize,Intent)>=None;
        while let Some(Reverse((d,i)))=queue.pop(){
            if d!=dist[i]{continue;}
            let c=(i%W,i/W);
            if i!=si{
                let p=center_cell(c);
                let revisit=self.visits[i].min(35)as i32*3;
                let travel=d.min(10000)as i32;
                let cover=(c.1..c.1+map::FOOTPRINT).flat_map(|y|(c.0..c.0+map::FOOTPRINT).map(move|x|(x,y))).filter(|&n|self.tile(n)==Some(Tile::Forest)).count() as i32;
                // There is no independent terrain-completion objective. A search
                // has value only while a plausible mission target remains uncertain.
                let mut choices=vec![(8,Intent::Patrol)];
                if hostile_search[i]>0{
                    let need=100-confidence;
                    let value=(55+role.fight/2+role.explore+if policy.mode==Ai::Sweep{12}else{0})*need/100
                        +hostile_search[i]*need/200;
                    choices.push((value,Intent::SearchHostile));
                }
                if hq_search[i]>0{
                    let value=(65+role.objective/2+role.explore/2)*hq_uncertainty/100
                        +hq_search[i]*hq_uncertainty/200;
                    choices.push((value,Intent::SearchHq));
                }
                if let Some(target)=contact{
                    let gap=distance(p,target)as i32;
                    choices.push((80+freshness*2+role.fight+if policy.mode==Ai::Hunt{22}else{0}-gap*7+cover*2,Intent::Hunt));
                }
                if policy.friendly{
                    if let Some(hq)=policy.hq{
                        let gap=hq_distance(p,hq)as i32;
                        let threat=contact.map_or(0,|n|if hq_distance(n,hq)<=10{35}else{0});
                        choices.push((66+role.objective+threat+cover*3-(gap-5).abs()*9,Intent::Guard));
                    }
                }else if policy.has_hq{
                    if let Some(gap)=enemy_hq.iter().map(|&b|distance(p,b)).min(){
                        choices.push((120+role.objective+if policy.mode==Ai::Assault{26}else{0}-gap as i32*7,Intent::Assault));
                    }else{
                        for h in &self.hq_estimates{
                            if h.confirmed{continue;}
                            let gap=distance(p,h.cell)as i32;
                            // Inspect from several cells away instead of insisting on entering the suspected base.
                            choices.push((45+role.objective+h.confidence as i32-(gap-4).abs()*9,Intent::Investigate));
                        }
                    }
                }
                if let Some((pickup,gain))=policy.pickup{
                    let gap=distance(c,pickup)as i32;
                    choices.push((90+gain.min(55)-gap*12,Intent::Pickup));
                }
                for (value,intent) in choices{
                    let score=value-travel-revisit+cover;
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
        if in_cone(t,q)&&visible(map,p,q,false){
            let tile=map.get((x,y));
            k.learn((x,y),tile,tick);
            // Seeing a forest tile does not mean that its hidden tanks were checked.
            if tile!=Tile::Forest||p.distance(q)<=UNIT as f32*1.5{
                k.checked[y*W+x]=tick.saturating_add(1);
            }
        }
    }}
    for enemy in hostiles.iter().filter(|e|detects(map,t,e)){
        let q=enemy.center();k.record(enemy.id,(q.x as i32,q.y as i32),tick);
    }
    // Remove old tracks only when their last position is visibly empty.
    // Do not infer the real position of an unseen vehicle.
    k.tracks.retain(|track|{
        if tick.saturating_sub(track.seen)>MEMORY{return false;}
        if track.seen==tick{return true;}
        let q=vec2(track.position.0 as f32,track.position.1 as f32);
        !crate::game::cell_at(q).is_some_and(|c|map.get(c)!=Tile::Forest&&in_cone(t,q)&&visible(map,p,q,true))
    });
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
pub fn investigate_fire(k:&Knowledge,map:&Map,t:&Tank,friends:&[Pos])->Option<Dir>{
    if !matches!(t.kind,TankKind::Heavy|TankKind::Assault){return None;}
    let p=t.center();
    for h in k.hq_estimates.iter().filter(|h|!h.confirmed&&h.wall_evidence>=5&&h.confidence>=40){
        let q=vec2((h.cell.0 as f32+0.5)*UNIT as f32,(h.cell.1 as f32+0.5)*UNIT as f32)-p;
        for dir in Dir::ALL{
            let d=dir.vec();let side=vec2(-d.y,d.x);
            let dist=q.dot(d);
            if dist>0.&&dist<=8.*UNIT as f32&&q.dot(side).abs()<=UNIT as f32*1.5
                &&safe_fire(map,t,dir,friends,dist)&&shot_lane(map,t,dir,dist,false,None)==Shot::Wall{
                return Some(dir);
            }
        }
    }
    None
}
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
    let policy=PlanPolicy{mode:Ai::Sweep,friendly:false,siege:false,hq:None,pickup:None,heading:Dir::Down,avoid:None,local_contact:None,kind:TankKind::Standard,has_hq:true};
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
    let p=PlanPolicy{mode:Ai::Sweep,friendly:false,siege:false,hq:None,pickup:None,heading:Dir::Down,avoid:None,local_contact:None,kind:TankKind::Standard,has_hq:true};
    let route=k.plan((5,5),p,&[],1,0).unwrap();
    assert_eq!(route.intent,Intent::Hunt);assert!(route.route.len()>1);
    let mut prev=(5,5);for c in route.route{assert_eq!(distance(prev,c),1);prev=c;}
}

#[cfg(test)]
#[test]
fn target_prediction_uses_observations_and_stops_at_obstacles(){
    let mut k=Knowledge::default();
    k.record(1,(180,180),10);k.record(1,(198,180),22);
    let track=k.tracks[0];let (p,confidence)=k.prediction(&track,34).unwrap();
    assert!(p.0>11);assert!(confidence<100);
    k.learn((13,10),Tile::Water,34);
    assert!(k.prediction(&track,34).unwrap().0.0<=11);
    assert!(k.prediction(&track,1300).is_none());
}
#[cfg(test)]
#[test]
fn hq_belief_revises_when_cells_are_observed(){
    let mut k=Knowledge::default();
    for x in 10..16{k.learn((x,10),Tile::Brick,1);}
    k.refresh_hq_estimates(true);assert!(!k.hq_estimates.is_empty());
    assert!(k.hq_estimates.iter().all(|h|!h.confirmed));
    k.learn((12,12),Tile::Base,2);k.refresh_hq_estimates(true);
    assert_eq!(k.hq_estimates.len(),1);assert!(k.hq_estimates[0].confirmed);
    k.refresh_hq_estimates(false);assert!(k.hq_estimates.is_empty());
}
#[cfg(test)]
#[test]
fn tank_roles_have_distinct_priorities(){
    assert!(TankKind::Scout.role().explore>TankKind::Standard.role().explore);
    assert!(TankKind::Standard.role().fight>TankKind::Heavy.role().fight);
    assert!(TankKind::Assault.role().objective>TankKind::Scout.role().objective);
}

#[cfg(test)]
#[test]
fn isolated_unknown_cell_is_not_a_search_target(){
    let mut k=Knowledge::default();
    for y in 0..H{for x in 0..W{k.learn((x,y),Tile::Steel,1);}}
    k.tiles[10*W+10]=0;
    let (hostile,hq)=k.search_scores(120,true,true);
    assert!(hostile.iter().all(|&score|score==0));
    assert!(hq.iter().all(|&score|score==0));
}
#[cfg(test)]
#[test]
fn known_ground_can_be_searched_again_when_contact_is_lost(){
    let mut k=Knowledge::default();
    for y in 0..H{for x in 0..W{k.learn((x,y),Tile::Floor,1);}}
    k.checked.fill(101);
    let (recent,hq)=k.search_scores(100,true,true);
    assert!(recent.iter().all(|&score|score==0));assert!(hq.iter().all(|&score|score==0));
    let (stale,_)=k.search_scores(700,true,false);
    assert!(stale.iter().any(|&score|score>0));
}
#[cfg(test)]
#[test]
fn fresh_contact_overrides_scout_exploration(){
    let k=Knowledge::default();
    let policy=PlanPolicy{mode:Ai::Sweep,friendly:false,siege:false,hq:None,pickup:None,heading:Dir::Right,avoid:None,local_contact:Some((9,6)),kind:TankKind::Scout,has_hq:false};
    let plan=k.plan((4,5),policy,&[],100,0).unwrap();
    assert_eq!(plan.intent,Intent::Hunt);
}
#[cfg(test)]
#[test]
fn confirmed_hq_disables_static_search(){
    let mut k=Knowledge::default();
    k.learn((10,6),Tile::Base,1);
    let policy=PlanPolicy{mode:Ai::Sweep,friendly:false,siege:true,hq:None,pickup:None,heading:Dir::Right,avoid:None,local_contact:None,kind:TankKind::Assault,has_hq:true};
    let plan=k.plan((4,5),policy,&[],100,0).unwrap();
    assert_eq!(plan.intent,Intent::Assault);
}
