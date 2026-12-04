// Lambdaria · M1.5 map layout: the single source of truth for the plaza and the study room.
// map-layout.html draws from this data, gen-maps.mjs writes plaza.map and study_room.map from it,
// and check.mjs (and the ?text page) validate it. Plain data and functions: no DOM, runs in node too.
(function(root){
'use strict';

// same deterministic hash as the object sheet
const hash=(x,y,s=0)=>{ let h=(x*374761393+y*668265263+s*2147483647)|0; h=(h^(h>>>13))*1274126177|0; return ((h^(h>>>16))>>>0)/4294967296; };

// floor types: whether a character can stand on them
const FLOORS={ grass:true, path:true, cobble:true, sand:true, water:false, planks:true };

// building look (renderer data, not written to the .map files); heights follow building() of the object sheet
const BUILDINGS={
  building_study_room:{hw:70,wall:'#eadbc4',roof:'#c0573e',winsY:[.4,3.6],winsX:[1,2.6],chim:1.2,label:'Academia Rust'},
  building_cafe:{hw:60,wall:'#f3e9d6',roof:'#3f7fb6',winsY:[.5,3],winsX:[1,2.4],doorc:'#3f7fb6',label:'Café do Borrow'},
  building_library:{hw:76,wall:'#ddd3ea',roof:'#7a55d6',winsY:[.4,3.6],winsX:[1,2.4],label:'Biblioteca'},
  building_arena:{hw:84,wall:'#d8d0c2',roof:'#9a3f3a',winsY:[.5,1.7,4.4,5.6,6.8],winsX:[1,2.8],doorc:'#6b3a2a',label:'Arena de Duelos',isNew:true},
  'house_small:orange':{hw:54,wall:'#f0e0d0',roof:'#d07a3a',winsY:[.1],winsX:[1],chim:2.2},
  'house_small:green':{hw:54,wall:'#e2ecd8',roof:'#5a8f4a',winsY:[.1],winsX:[1],chim:.4},
  'house_small:rose':{hw:54,wall:'#f4e4e4',roof:'#c0485a',winsY:[.1],winsX:[1]},
};
// top height in px (roofs, canopies and chimneys included; effects not counted), from the object sheet
const HEIGHT={ tree_round:84, tree_pine:78, lamp_post:86, fountain:54, bench:32, notice_board:54, signpost:54, flower_bed:18, fence:26,
  door_interior:94, blackboard:104, window:110, poster:106, desk_study:44, chair_wood:48, bookshelf:96, floor_lamp:88, plant_pot:62,
  table_study:41, sofa:40, rug:0 };
const WALL_DECOR=new Set(['blackboard','window','poster']);

function buildingTop(st,h){ return st.hw+(h-1)*20+(st.chim!==undefined?18:0); }

// ---------- walkability and reachability ----------
function walkGrid(m){
  const g=m.floors.map(r=>r.map(t=>FLOORS[t]?1:0));
  for(const o of m.objects){ if(o.walk==='walk') continue;
    for(let y=o.y;y<o.y+o.h;y++) for(let x=o.x;x<o.x+o.w;x++){ if(o.porch===y) continue; if(y>=0&&x>=0&&y<m.h&&x<m.w) g[y][x]=0; } }
  return g; }
// 8-direction moves; a diagonal step needs both orthogonal neighbours walkable (no corner cutting)
function reach(m,g,starts){
  const seen=m.floors.map(r=>r.map(()=>0)), q=[];
  for(const [x,y] of starts) if(g[y]&&g[y][x]&&!seen[y][x]){ seen[y][x]=1; q.push([x,y]); }
  const D=[[1,0],[-1,0],[0,1],[0,-1],[1,1],[1,-1],[-1,1],[-1,-1]], ok=(x,y)=>x>=0&&y>=0&&x<m.w&&y<m.h&&g[y][x]===1;
  for(let i=0;i<q.length;i++){ const [x,y]=q[i];
    for(const [dx,dy] of D){ const nx=x+dx, ny=y+dy; if(!ok(nx,ny)||seen[ny][nx]) continue; if(dx&&dy&&(!ok(x+dx,y)||!ok(x,y+dy))) continue; seen[ny][nx]=1; q.push([nx,ny]); } }
  return seen; }

// ---------- the plaza (40 × 40) ----------
function makePlaza(){
  const W=40, H=40, F=[...Array(H)].map(()=>Array(W).fill('grass'));
  const set=(x0,y0,x1,y1,t)=>{ for(let y=y0;y<=y1;y++) for(let x=x0;x<=x1;x++) F[y][x]=t; };
  set(2,31,37,32,'sand');                       // beach
  set(2,19,37,20,'path');                       // main E–W road
  set(19,11,20,32,'path');                      // N–S road (crosses the beach to the pier)
  set(10,13,10,18,'path'); set(29,14,29,18,'path');   // academy and café paths
  set(6,28,35,28,'path'); [[7,27],[12,27],[30,27],[34,27]].forEach(([x,y])=>set(x,y,x,y,'path'));  // south lane and spurs
  set(0,33,39,39,'water'); set(19,33,20,37,'planks');  // sea and pier
  set(14,14,25,25,'cobble');                    // lobby plaza
  const objs=[], add=(o)=>{ objs.push(o); return o; };
  const bld=(kind,variant,x,y,w,h,door,link,note)=>{ const st=BUILDINGS[variant?kind+':'+variant:kind], py=y+h-1; set(x,py,x+w-1,py,'cobble');
    add({group:'buildings',kind,variant,x,y,w,h,hpx:buildingTop(st,h),walk:'solid',porch:py,doorIndex:door,door:{x:x+door,y:py,link,front:[x+door,y+h],note}}); };
  bld('building_study_room',null,8,8,5,5,2,{map:'study_room',x:1,y:6},'enter: study_room');
  bld('building_cafe',null,27,9,4,5,2,null,'closed (sign message)');
  bld('building_arena',null,16,5,8,6,3,null,'closed until duels');
  bld('building_library',null,5,22,5,5,2,null,'closed (sign message)');
  bld('house_small','rose',11,23,3,4,1,null,'no link');
  bld('house_small','orange',29,23,3,4,1,null,'no link');
  bld('house_small','green',33,23,3,4,1,null,'no link');
  const one=(group,kind,x,y,extra)=>add(Object.assign({group,kind,x,y,w:1,h:1,hpx:HEIGHT[kind],walk:'solid'},extra||{}));
  add({group:'plaza',kind:'fountain',x:19,y:19,w:2,h:2,hpx:HEIGHT.fountain,walk:'solid'});
  [[17,16,'sw'],[22,16,'sw'],[17,23,'ne'],[22,23,'ne'],[16,17,'se'],[16,22,'se'],[23,17,'nw'],[23,22,'nw']]
    .forEach(([x,y,f])=>one('plaza','bench',x,y,{walk:'seat',facing:f,seats:[{x,y,f}]}));
  [[14,14],[25,14],[14,25],[25,25],[9,18],[30,18],[5,21],[34,21],[18,29],[21,29]].forEach(([x,y])=>one('plaza','lamp_post',x,y));
  one('plaza','notice_board',17,14,{facing:'sw'});
  one('plaza','signpost',21,27);
  [[15,14],[24,14],[12,13],[31,14]].forEach(([x,y])=>one('plaza','flower_bed',x,y));
  for(let x=3;x<=17;x++) one('fences','fence',x,30); for(let x=22;x<=36;x++) one('fences','fence',x,30);
  const m={name:'plaza',title:'Praça Lambda',w:W,h:H,floors:F,spawn:[21,22],spawnChar:'@',
    legend:[['.','grass'],[',','path'],[':','cobble'],['s','sand'],['~','water'],['=','planks']],objects:objs,sky:'#1b2a33'};
  // trees: the border band (~55 %), then scattered ones (~8 %) at least one tile from any path, object or non-grass floor
  const used=new Set(); const mark=o=>{ for(let y=o.y;y<o.y+o.h;y++) for(let x=o.x;x<o.x+o.w;x++) used.add(x+','+y); };
  objs.forEach(mark); objs.forEach(o=>{ if(o.door) used.add(o.door.front[0]+','+o.door.front[1]); });
  const tree=(x,y,why)=>{ const pine=hash(x,y,78)>0.6, o=add({group:'trees',kind:'tree',variant:pine?'pine':'round',x,y,w:1,h:1,hpx:pine?HEIGHT.tree_pine:HEIGHT.tree_round,walk:'solid',why}); mark(o); };
  const band=(x,y)=>y<=1||((x<=1||x>=38)&&y<=30);
  for(let y=0;y<H;y++) for(let x=0;x<W;x++) if(band(x,y)&&F[y][x]==='grass'&&!used.has(x+','+y)&&hash(x,y,77)<0.55) tree(x,y,'band');
  const clear=(x,y)=>{ for(let j=-1;j<=1;j++) for(let i=-1;i<=1;i++){ const a=x+i,b=y+j; if(a<0||b<0||a>=W||b>=H) continue; if(used.has(a+','+b)||F[b][a]!=='grass') return false; } return true; };
  for(let y=0;y<H;y++) for(let x=0;x<W;x++) if(!band(x,y)&&F[y][x]==='grass'&&hash(x,y,91)<0.08&&clear(x,y)) tree(x,y,'scattered');
  // a grass tile walled in by border trees would be unreachable: it becomes forest too
  const g=walkGrid(m), r=reach(m,g,[m.spawn]); m.pocketTrees=0;
  for(let y=0;y<H;y++) for(let x=0;x<W;x++) if(g[y][x]&&!r[y][x]){ tree(x,y,'pocket'); m.pocketTrees++; }
  return m; }

// ---------- the study room (9 × 8), interior ----------
function makeRoom(){
  const W=9, H=8, F=[...Array(H)].map(()=>Array(W).fill('planks')), objs=[], add=o=>{ objs.push(o); return o; };
  const one=(group,kind,x,y,extra)=>add(Object.assign({group,kind,x,y,w:1,h:1,hpx:HEIGHT[kind],walk:'solid'},extra||{}));
  one('walls','door_interior',0,6,{walk:'walk',wall:'w',door:{x:0,y:6,link:{map:'plaza',x:10,y:13},front:[1,6],note:'exit: plaza'}});
  one('walls','blackboard',0,1,{h:2,walk:'walk',wall:'w'});
  one('walls','window',3,0,{w:2,walk:'walk',wall:'n'});
  one('walls','poster',6,0,{walk:'walk',wall:'n'});
  [[2,1],[2,2],[5,1],[5,2]].forEach(([x,y])=>one('furniture','desk_study',x,y));
  [[3,1],[3,2],[6,1],[6,2]].forEach(([x,y])=>one('furniture','chair_wood',x,y,{walk:'seat',facing:'nw',seats:[{x,y,f:'nw'}]}));
  [[7,0],[8,0]].forEach(([x,y])=>one('furniture','bookshelf',x,y,{facing:'sw'}));
  one('furniture','floor_lamp',8,2); one('furniture','plant_pot',0,0);
  one('furniture','table_study',3,5,{w:2,variant:'along_x'});
  [[3,4,'sw'],[4,4,'sw'],[3,6,'ne'],[4,6,'ne']].forEach(([x,y,f])=>one('furniture','chair_wood',x,y,{walk:'seat',facing:f,seats:[{x,y,f}]}));
  one('furniture','sofa',0,3,{h:2,walk:'seat',facing:'se',seats:[{x:0,y:3,f:'se'},{x:0,y:4,f:'se'}]});
  one('furniture','rug',5,4,{w:4,h:4,walk:'walk'});
  return {name:'study_room',title:'Sala de estudo',interior:true,w:W,h:H,floors:F,spawn:null,legend:[['-','planks']],objects:objs,sky:'#15121c'}; }

const LAYOUT={ maps:{ plaza:makePlaza(), study_room:makeRoom() } };

// ---------- validation ----------
function validate(L){
  const res=[], push=(map,name,bad,okText)=>res.push({map,name,ok:!bad.length,detail:bad.length?bad.slice(0,12).join('; ')+(bad.length>12?' … ('+bad.length+')':''):(okText||'')});
  const maps=L.maps, spawns=[];
  for(const key in maps){ const m=maps[key], g=walkGrid(m), inside=(x,y)=>x>=0&&y>=0&&x<m.w&&y<m.h, walk=(x,y)=>inside(x,y)&&g[y][x]===1;
    const id=o=>o.kind+' '+o.x+','+o.y;
    // footprints inside the map
    push(key,'footprints inside the map',m.objects.filter(o=>o.x<0||o.y<0||o.x+o.w>m.w||o.y+o.h>m.h).map(id),m.objects.length+' objects');
    // no two solid footprints overlap (wall decor and the rug cover no floor tile of their own)
    const occ=new Map(), over=[];
    m.objects.forEach(o=>{ if(WALL_DECOR.has(o.kind)||o.kind==='rug') return; for(let y=o.y;y<o.y+o.h;y++) for(let x=o.x;x<o.x+o.w;x++){ const k=x+','+y; if(occ.has(k)) over.push(id(occ.get(k))+' × '+id(o)+' at '+k); else occ.set(k,o); } });
    push(key,'no two solid footprints overlap',over);
    // spawn
    if(m.spawn){ spawns.push(key); push(key,'spawn walkable',walk(m.spawn[0],m.spawn[1])?[]:['spawn '+m.spawn],'spawn '+m.spawn.join(',')); }
    // doors
    const doorBad=[], linkBad=[], doors=m.objects.filter(o=>o.door);
    doors.forEach(o=>{ const d=o.door, x1=o.x+o.w-1, y1=o.y+o.h-1, inFoot=(x,y)=>x>=o.x&&x<=x1&&y>=o.y&&y<=y1;
      if(!inFoot(d.x,d.y)) doorBad.push(id(o)+': door '+d.x+','+d.y+' outside its footprint');
      else if(!(d.x===o.x||d.x===x1||d.y===o.y||d.y===y1)) doorBad.push(id(o)+': door not on the footprint edge');
      if(!walk(d.x,d.y)) doorBad.push(id(o)+': door tile not walkable');
      const [fx,fy]=d.front; if(Math.abs(fx-d.x)+Math.abs(fy-d.y)!==1) doorBad.push(id(o)+': front not next to the door');
      if(inFoot(fx,fy)) doorBad.push(id(o)+': front inside the footprint'); if(!walk(fx,fy)) doorBad.push(id(o)+': front '+fx+','+fy+' not walkable');
      if(d.link){ const t=maps[d.link.map]; if(!t) linkBad.push(id(o)+': no map '+d.link.map); else { const tg=walkGrid(t); if(!(d.link.x>=0&&d.link.y>=0&&d.link.x<t.w&&d.link.y<t.h&&tg[d.link.y][d.link.x])) linkBad.push(id(o)+': '+d.link.map+':'+d.link.x+','+d.link.y+' not walkable'); } } });
    push(key,'doors on the footprint edge with a walkable tile in front',doorBad,doors.length+' doors');
    push(key,'door links point to an existing map and a walkable tile',linkBad,doors.filter(o=>o.door.link).map(o=>o.door.x+','+o.door.y+' -> '+o.door.link.map+':'+o.door.link.x+','+o.door.link.y).join(', ')||'no links');
    // reachability: from spawn, or for maps without spawn from the entry tiles of the doors that lead in
    const starts=m.spawn?[m.spawn]:[]; for(const k2 in maps) maps[k2].objects.forEach(o=>{ if(o.door&&o.door.link&&o.door.link.map===key) starts.push([o.door.link.x,o.door.link.y]); });
    const r=reach(m,g,starts), from=m.spawn?'spawn':'entry '+starts.map(s=>s.join(',')).join(' ');
    const unreach=[]; let nWalk=0; for(let y=0;y<m.h;y++) for(let x=0;x<m.w;x++) if(g[y][x]){ nWalk++; if(!r[y][x]) unreach.push(x+','+y); }
    push(key,'every walkable tile reachable from '+from+' (8 directions, no corner cutting)',unreach,nWalk+' walkable tiles');
    push(key,'every door front reachable',doors.filter(o=>!r[o.door.front[1]][o.door.front[0]]).map(id),doors.length+' fronts');
    const seatBad=[]; let nSeat=0; m.objects.forEach(o=>(o.seats||[]).forEach(s=>{ nSeat++; if(!(s.x>=o.x&&s.x<o.x+o.w&&s.y>=o.y&&s.y<o.y+o.h)) seatBad.push(id(o)+': seat outside footprint');
      if(![[1,0],[-1,0],[0,1],[0,-1]].some(([dx,dy])=>walk(s.x+dx,s.y+dy)&&r[s.y+dy][s.x+dx])) seatBad.push(id(o)+': seat '+s.x+','+s.y+' has no reachable neighbour'); }));
    push(key,'every seat reachable (an orthogonal neighbour is reachable)',seatBad,nSeat+' seats');
  }
  push('all','exactly one spawn over all maps',spawns.length===1?[]:['spawns in: '+(spawns.join(', ')||'none')],'plaza');
  return res; }

// ---------- text map (ADR 009 + objects section proposal) ----------
const FORMAT=[
'# Format: docs/adr/009-text-map-format.md (legend + map), plus an `objects` section (M1.5 proposal).',
'# legend: one symbol per FLOOR type; `spawn` marks the one tile where new players appear.',
'# map: one character per tile; x grows to the right (screen: lower right), y grows down (screen: lower left).',
'#   The character under an object is the floor beneath it (building porch rows are cobble).',
'# objects: one line per object (comment lines start with #):',
'#   <kind> <x>,<y> <w>x<h> h=<px> <solid|walk|seat> [variant=<v>] [facing=<se|sw|ne|nw>] [porch=<y>] [wall=<w|n>]',
'#          [door=<x>,<y> -> <map>:<x>,<y>|none front=<x>,<y>] [seats=<x>,<y>:<facing>;...]',
'#   <x>,<y>  back corner of the footprint (smallest x and y), map tiles; <w>x<h> footprint size in tiles',
'#   h=<px>   height of the top above the floor in pixels (roof, canopy, chimney; effects not counted)',
'#   solid    no footprint tile is walkable (except a porch row); walk: footprint stays walkable; seat: not walkable, characters sit',
'#   porch=<y> buildings: footprint row y is a walkable porch; the door tile is on it',
'#   facing   se = +x, sw = +y, ne = -y, nw = -x',
'#   door     door tile (inside the footprint, on its edge) -> map and tile where the player appears, or none (closed);',
'#            front = walkable tile in front of the door, outside the footprint',
'#   seats    seat tiles and the facing of a seated character',
'#   wall     hangs on the west (x = 0) or north (y = 0) wall of a room; covers no floor tile',
'# The Dev may change the syntax; the layout (what is where) is the design reference.'];
const HEAD={
  plaza:['# The lobby plaza (spec 6.2), M1.5 isometric layout: 40 x 40 tiles, open map, players spawn here.'],
  study_room:['# The study room interior (Rust Academy), M1.5: 9 x 8 tiles. Walls on the north (y = 0) and west (x = 0) edges.',
    '# No spawn tile: players enter through the plaza door link and appear on its entry tile (1,6).',
    '# Note for the Dev: ADR 009 asks for exactly one spawn per file; interiors need that rule relaxed.']};
const GROUPS={buildings:'buildings (walls + porch row; door tile on the porch)',plaza:'plaza furniture',fences:'fences (rails join neighbour fences)',trees:'trees',walls:'wall pieces and the door',furniture:'furniture'};
function objLine(o){ let s=o.kind+' '+o.x+','+o.y+' '+o.w+'x'+o.h+' h='+o.hpx+' '+o.walk;
  if(o.variant) s+=' variant='+o.variant; if(o.facing) s+=' facing='+o.facing; if(o.porch!==undefined) s+=' porch='+o.porch; if(o.wall) s+=' wall='+o.wall;
  if(o.door){ const d=o.door; s+=' door='+d.x+','+d.y+' -> '+(d.link?d.link.map+':'+d.link.x+','+d.link.y:'none')+' front='+d.front[0]+','+d.front[1]; }
  if(o.seats) s+=' seats='+o.seats.map(q=>q.x+','+q.y+':'+q.f).join(';');
  return s; }
function toMapText(m){
  const ch={}; m.legend.forEach(([c,t])=>ch[t]=c);
  const out=[...HEAD[m.name],'#',...FORMAT,'legend'];
  m.legend.forEach(([c,t])=>out.push(c+' '+t)); if(m.spawn) out.push(m.spawnChar+' '+m.floors[m.spawn[1]][m.spawn[0]]+' spawn');
  out.push('map'); for(let y=0;y<m.h;y++){ let row=''; for(let x=0;x<m.w;x++) row+=(m.spawn&&m.spawn[0]===x&&m.spawn[1]===y)?m.spawnChar:ch[m.floors[y][x]]; out.push(row); }
  out.push('objects'); let grp=null;
  m.objects.forEach(o=>{ if(o.group!==grp){ grp=o.group; out.push('# '+(GROUPS[grp]||grp)); } out.push(objLine(o)); });
  return out.join('\n')+'\n'; }

root.LAMBDARIA={ LAYOUT, BUILDINGS, WALL_DECOR, FLOORS, validate, toMapText, walkGrid, reach, hash };
})(typeof window!=='undefined'?window:globalThis);
