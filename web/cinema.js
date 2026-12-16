import * as T from './three.js';

// Measurements in metres. The ticket desk, booth and projector share the
// same coordinates as the story triggers. All artwork is generated locally.
export function createCinema(scene) {
  const walls = [], glow = [], reels = [];
  const solid = (x,z,w,d) => walls.push([x-w/2,z-d/2,x+w/2,z+d/2]);
  let seed = 192810;
  const rand = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  const pi=Math.PI;
  function tex(w,h,draw,noise=0) {
    const a=document.createElement('canvas'); a.width=w;a.height=h;
    const g=a.getContext('2d',{willReadFrequently:!!noise});
    g.textAlign='center';g.textBaseline='middle';
    draw(g,w,h);
    if(noise){
      let img=g.getImageData(0,0,w,h),v=img.data;
      for(let k=0;k<v.length;k+=4) {
        let n=(rand()+rand()-1)*noise;
        for(let j=0;j<3;j++)v[k+j]+=n;
      }
      g.putImageData(img,0,0);
    }
    const t=new T.CanvasTexture(a);
    t.colorSpace=T.SRGBColorSpace;
    t.magFilter=T.NearestFilter;t.minFilter=T.LinearMipMapLinearFilter;
    t.wrapS=t.wrapT=T.RepeatWrapping;
    return t;
  }
  function fill(g,c,x,y,w,h){g.fillStyle=c;g.fillRect(x,y,w,h);}
  function write(g,s,y,size,c,f='Georgia,serif',width=500,x=g.canvas.width/2){
    g.fillStyle=c;g.font='bold '+size+'px '+f;g.fillText(s,x,y,width);
  }
  function poly(g,c,...pts){
    g.beginPath();g.moveTo(pts[0],pts[1]);
    for(let i=2;i<pts.length;i+=2)g.lineTo(pts[i],pts[i+1]);
    g.closePath();g.fillStyle=c;g.fill();
  }
  function radial(g,x,y,r,center,edge){
    let u=g.createRadialGradient(x,y,0,x,y,r);u.addColorStop(0,center);u.addColorStop(1,edge);
    fill(g,u,x-r,y-r,r*2,r*2);
  }
  function fade(g,w,h,colours,horiz=false) {
    const v=g.createLinearGradient(0,0,horiz?w:0,horiz?0:h);
    colours.forEach((c,i)=>v.addColorStop(i/(colours.length-1),c));
    fill(g,v,0,0,w,h);
  }
  function wear(g,w,h,q) {
    for(let i=0;i<q;i++){
      const x=rand()*w,y=rand()*h,l=rand()**5*23;
      fill(g,rand()>.6?'#ffc77d18':'#0708051a',x,y,rand()*2+.3,l+1);
    }
  }
  const lm=(color,map=null)=>new T.MeshLambertMaterial({color,map});
  const lit=(color,map=null)=>new T.MeshBasicMaterial({color,map});
  const repeated=(m,x,y)=>{let b=m.clone();b.map=b.map.clone();b.map.repeat.set(x,y);b.map.needsUpdate=true;return b;};
  const materials=new Map();
  const material=m=>{if(m.isMaterial)return m;if(!materials.has(m)) materials.set(m,lm(m));return materials.get(m);};
  const cube=new T.BoxGeometry(), quad=new T.PlaneGeometry(), barrel=new T.CylinderGeometry(.5,.5,1,12);
  const batches=new Map();
  const transform=new T.Object3D();
  // Static meshes are batched by shape, material and parent so all the small
  // seat fittings, brass edge strips and marquee bulbs use instanced draws.
  function emit(shape,m,x,y,z,w,h,d,ry=0,rx=0,rz=0,parent=scene){
    m=material(m);
    const key=shape.id+'/'+m.id+'/'+parent.id;
    if(!batches.has(key)) batches.set(key,{shape,m,parent,matrices:[]});
    transform.position.set(x,y,z); transform.rotation.set(rx,ry,rz,'YXZ'); transform.scale.set(w,h,d);
    transform.updateMatrix(); batches.get(key).matrices.push(transform.matrix.clone());
  }
  const box=(x,y,z,w,h,d,m,ry,rx,rz,p)=>emit(cube,m,x,y,z,w,h,d,ry,rx,rz,p);
  const cyl=(x,y,z,w,h,d,m,ry,rx,rz,p)=>emit(barrel,m,x,y,z,w,h,d,ry,rx,rz,p);
  const plane=(x,y,z,w,h,m,ry=0,rx=0,rz=0,p)=>emit(quad,m,x,y,z,w,h,1,ry,rx,rz,p);
  function plainMesh(shape,m,x,y,z,p=scene) {
    const a=new T.Mesh(shape,m);a.position.set(x,y,z);p.add(a);return a;
  }
  function light(x,y,z,c,power,distance){
    let l=new T.PointLight(c,power,distance,1.65);l.position.set(x,y,z);scene.add(l);glow.push(l);
  }
  const gold=lm(0xcb9050),brass=lm(0x8e5933),edge=lm(0x472b22),metal=lm(0x484446),dark=lm(0x21191c);
  const bulb=lit(0xffdaa0), amber=lit(0xf2a44c), gleam=lit(0xfff2c9);
  const wall=lm(0xffffff,tex(128,128,(g,w,h)=>{
    fill(g,'#637364',0,0,w,h);
    for(let k=0;k<200;k++)radial(g,rand()*w,rand()*h,3+rand()*32,rand()<.5?'#1e24241d':'#b8a26118','#44382100');
    for(let x=0;x<128;x+=8){
      fill(g,'#16211e29',x,0,1,h);
      fill(g,'#ffe5ae0d',x+1,0,2,h);
      for(let y=0;y<128;y+=16)poly(g,'#17251b24',x+5,y,x+7,y+4,x+5,y+8,x+3,y+4);
    }
    wear(g,w,h,200);
  },25));
  const wood=lm(0xffffff,tex(128,128,(g,w,h)=>{
    fill(g,'#804934',0,0,w,h);
    for(let x=0;x<128;x++){
      fill(g,rand()<.5?'#2b090d36':'#ed9a4117',x,0,1,128);
      for(let i=0;i<4;i++)fill(g,'#1a080c20',x,rand()*128,1,5+rand()*90);
    }
    for(let i=0;i<128;i+=32){fill(g,'#251819',i,0,1,h);fill(g,'#c27748',i+1,0,1,h);}
    wear(g,w,h,180);
  },19));
  const veneer=lm(0xffffff,tex(128,128,(g,w,h)=>{
    fill(g,'#734131',0,0,w,h); for(let i=0;i<1200;i++) fill(g,rand()<.5?'#45131045':'#ea8d5724',rand()*128-24,rand()*128,10+rand()*60,.8);
  },14));
  const curtain=lm(0xffffff,tex(128,128,(g,w,h)=>{
    for(let i=0;i<8;i++){g.save();g.translate(i*16,0);fade(g,16,h,['#380e19','#68212a','#a32a32','#741621','#480917'],true);g.restore();}
    fade(g,w,h,['#1e090c8a','#4d0d0f00','#2b060700','#17040b85']);
  },16));
  const trim=lm(0xffffff,tex(128,128,(g,w,h)=>{
    fill(g,'#87232c',0,0,w,h);for(let i=0;i<128;i+=16)for(let j=0;j<128;j+=16){
      poly(g,'#641824',i,j+8,i+8,j,i+16,j+8,i+8,j+16);
      poly(g,'#b6533e',i+6,j+8,i+8,j+6,i+10,j+8,i+8,j+10);
    }
    for(let x of [0,116]){fill(g,'#331720',x,0,12,h);fill(g,'#ab7246',x+2,0,1,h);fill(g,'#ab7246',x+9,0,1,h);
      for(let y=0;y<128;y+=8)poly(g,'#ca8450',x+3,y+4,x+6,y,x+9,y+4,x+6,y+8);}
  },31));
  const tile=lm(0xffffff,tex(128,128,(g,w,h)=>{
    fill(g,'#2e2a27',0,0,w,h);
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      let x=i*32,y=j*32;
      fill(g,(i+j)%2?'#5a5148':'#887966',x,y,31,31);
      fill(g,'#fff2dd2e',x,y,31,1);
      fill(g,'#261c1c75',x+30,y,1,31);
      for(let l=0;l<120;l++)fill(g,rand()>.5?'#f6ebc428':'#10111735',x+Math.floor(rand()*30),y+Math.floor(rand()*31),1+Math.floor(rand()*2),1);
      poly(g,'#382b24',x,y,x+5,y,x,y+5);poly(g,'#382b24',x+31,y,x+26,y,x+31,y+5);
      poly(g,'#382b24',x+31,y+31,x+26,y+31,x+31,y+26);poly(g,'#382b24',x,y+31,x+5,y+31,x,y+26);
    }
  },21));
  const plaster=lm(0xffffff,tex(64,64,(g,w,h)=>{fill(g,'#736554',0,0,w,h);wear(g,w,h,100);},12));
  const haloTex=tex(64,64,g=>radial(g,32,32,31,'#ffffffff','#ffffff00'));
  function overlay(col,opacity,add=true){
    let m=lit(col,haloTex);m.transparent=true;m.depthWrite=false;m.opacity=opacity;
    if(add)m.blending=T.AdditiveBlending;return m;
  }
  const halo=overlay(0xffad51,.25),shine=overlay(0xffb868,.16),cold=overlay(0x6e91c7,.18),shade=overlay(0x020101,.90,false);
  const spill=(x,y,z,w,h,m=shade)=>plane(x,y,z,w,h,m,0,-pi/2);
  const vignette=lit(0xffffff,tex(64,64,(g,w,h)=>fade(g,w,h,['#120a0be0','#19151600','#19151600','#0f0508c7'])));
  vignette.transparent=true;vignette.depthWrite=false;
  // A rainy blue street with tiny apartment lights beyond the glass.
  const street=lit(0xffffff,tex(256,192,(g,w,h)=>{
    fade(g,w,h,['#1c2a43','#526581','#323d54','#141f31']);
    for(let x=0;x<w;x+=36){
      let y=rand()*42+22;fill(g,'#142032',x,y,35,132-y);
      for(let a=0;a<4;a++)for(let i=y+6;i<119;i+=11)fill(g,rand()<.11?'#eab979':'#2d3b50',x+3+a*8,i,4,6);
    }
    fill(g,'#19273a',0,126,w,h);
    for(let x of [36,192]){
      fill(g,'#131720',x-1,83,3,54);radial(g,x,83,28,'#ff9a50ae','#ff9a5000');radial(g,x,83,11,'#ffdfa8','#ffaa6400');fill(g,'#fff6d9',x-2,80,5,6);
      for(let j=135;j<192;j+=2)fill(g,'#e1a86980',x+rand()*8-7,j,rand()*11,1);
    }
    for(let i=0;i<1000;i++)fill(g,'#7193ae42',rand()*w,126+rand()*66,rand()*21,1);
    for(let i=0;i<1800;i++){
      let x=rand()*w,y=rand()*h;
      fill(g,'#b6d8ec42',x,y,.75,1+rand()**6*25);fill(g,'#d5f0ffa9',x,y,1,1);fill(g,'#1319286d',x-1,y+1,1,1);
    }
    for(let i=0;i<120;i++)fill(g,'#96aec31a',rand()*w,0,rand()*2,192);
  },16));
  const rain=lit(0x98c9ee,tex(128,128,(g,w,h)=>{
    for(let i=0;i<200;i++){
      let x=Math.round(rand()*w),y=Math.round(rand()*h);
      fill(g,'#c6eeff39',x,y,1,rand()*10);
      fill(g,'#ccefff85',x,y,1,1);
    }
  }));
  rain.transparent=true; rain.depthWrite=false; rain.opacity=.64;
  rain.blending=T.AdditiveBlending;
  function windowPane(x,z,w,angle){
    const part=(a,y,b,sw,h,d,m)=>box(x+Math.cos(angle)*a+Math.sin(angle)*b,y,z-Math.sin(angle)*a+Math.cos(angle)*b,sw,h,d,m,angle);
    const face=(y,f,sw,h,m)=>plane(x+Math.sin(angle)*f,y,z+Math.cos(angle)*f,sw,h,m,angle);
    part(0,2.38,.025,w+.2,2.85,.09,edge);face(2.38,.085,w,2.67,street);
    face(2.38,.088,w,2.67,rain);
    for(let i=-2;i<=2;i++)part(i*w/4,2.39,.11,i%2===0?.074:.035,2.70,.08,edge);
    for(let y of [1.05,1.96,3.17,3.72])part(0,y,.13,w+.08,.067,.085,edge);
    part(0,1.03,.15,w+.28,.12,.36,veneer);
    part(0,3.79,.12,w+.28,.115,.23,veneer);
    spill(x+Math.sin(angle)*.96,.017,z+Math.cos(angle)*.96,angle?2.9:w,angle?w:2.9,cold);
  }
  function sign(str,w,h,color='#ffe0a2',bg='#321e19',font='Georgia,serif',size=.7,border=true){
    let W=Math.round(96*w/h);
    return lit(0xffffff,tex(W,96,(g)=>{
      fill(g,bg,0,0,W,96);if(border){g.strokeStyle=color;g.lineWidth=2;g.strokeRect(5,5,W-10,86);}
      write(g,str,49,size*96,color,font,W-23); wear(g,W,96,60);
    },8));
  }
  const frost=lit(0xffffff,tex(32,32,(g,w,h)=>{
    fade(g,w,h,['#dc7637','#fff1aa','#fffbd9','#f5a14e'],true);
    for(let x=0;x<32;x+=4)fill(g,'#7f382021',x,0,1,h);
  },12));
  function sconce(x,y,z,angle=0){
    const sx=Math.sin(angle),sz=Math.cos(angle);
    box(x+sx*.04,y,z+sz*.04,.18,.44,.1,brass,angle);
    cyl(x+sx*.16,y,z+sz*.16,.20,.45,.20,frost);
    for(let k of [-1,1])cyl(x+sx*.16,y+k*.24,z+sz*.16,.225,.05,.225,brass);
    plane(x+sx*.27,y,z+sz*.27,1.28,1.4,halo,angle);
    plane(x+sx*.102,y,z+sz*.102,1.75,3.56,shine,angle);
  }
  const poster=(a)=>{
    const p=tex(192,288,(g,w,h)=>{
      let bg=['#ac3628','#3d6470','#ca9442'][a],ivory='#e9cf9c',ink='#1e2126';
      fill(g,ivory,0,0,w,h);fill(g,bg,6,6,180,276);
      write(g,'К И Н О С Т У Д И Я   « С Е В Е Р »',21,10,ivory,'sans-serif',157);
      if(a===0){
        g.fillStyle=ivory;g.beginPath();g.arc(98,117,69,0,pi*2);g.fill();
        poly(g,ink,12,231,28,146,44,126,37,98,56,74,70,77,78,97,89,109,77,114,72,129,61,136,83,166,142,231);
        poly(g,ink,171,196,120,171,112,132,98,124,111,113,113,79,146,64,177,99);
      }else if(a===1){
        g.fillStyle=ivory;g.beginPath();g.arc(91,107,60,0,pi*2);g.fill();
        for(let i=0;i<12;i++){let x=6+15*i;poly(g,ink,x,199,x+7,100+rand()*64,x+15,199);}
        poly(g,ink,6,200,6,148,181,164,185,222,6,230);
        poly(g,ivory,75,148,91,130,112,149); fill(g,bg,81,149,23,13); fill(g,ivory,91,152,6,10);
        poly(g,ivory,94,162,97,162,80,181,129,208,105,208,76,183);
      }else{
        for(let i=0;i<16;i++){
          let a=i*pi/8; poly(g,ink,96,123,96+Math.cos(a)*88,123+Math.sin(a)*88,96+Math.cos(a+.12)*88,123+Math.sin(a+.12)*88);
        }
        fill(g,bg,60,76,75,90);write(g,'?',128,115,ink);
      }
      fill(g,ink,6,220,180,60);write(g,['ДВОЕ','ПЕРЕВАЛ','ТАЙНА'][a],241,37,ivory,'Georgia,serif',164);
      write(g,'ЦВЕТНОЙ   •   35 ММ',267,11,ivory,'sans-serif',144); wear(g,w,h,660);
    },24);return lm(0xffffff,p);
  };
  let posters=[poster(0),poster(1),poster(2)];
  function art(x,z,ang,index,cy=2.1,w=1.02){
    let fx=Math.sin(ang),fz=Math.cos(ang);
    box(x+fx*.05,cy,z+fz*.05,w+.1,w*1.5+.1,.1,brass,ang);
    box(x+fx*.108,cy,z+fz*.108,w+.045,w*1.5+.045,.03,dark,ang);
    plane(x+fx*.13,cy,z+fz*.13,w,w*1.5,posters[index],ang);
  }
  // Lobby. Wall openings are defined explicitly for collision and visibility.
  plane(0,0,.5,14,11,repeated(tile,6,4.7),0,-pi/2);
  plane(0,4.4,.5,14,11,repeated(plaster,7,5),0,pi/2);
  const ao=lit(0xffffff,tex(16,128,(g,w,h)=>fade(g,w,h,['#12090abd','#09061143','#0d0a0a00'])));
  ao.transparent=true; ao.depthWrite=false;
  plane(0,.02,-4.46,14,1.08,ao,0,-pi/2);
  plane(0,.02,5.46,14,1.08,ao,pi,-pi/2);
  for(let s of [-1,1])plane(6.46*s,.02,.5,11,1.08,ao,-s*pi/2,-pi/2);
  function faceWall(x,z,w,a){
    const f=Math.sin(a),b=Math.cos(a);
    const panel=(y,h,d,m,off)=>box(x+f*off,y,z+b*off,w,h,d,m,a);
    panel(2.2,4.4,.16,edge,-.081);solid(x-f*.08,z-b*.08,a%pi?.16:w,a%pi?w:.16);
    plane(x+f*.005,2.2,z+b*.005,w,4.4,repeated(wall,w/1.58,2.8),a);
    plane(x+f*.02,.55,z+b*.02,w,1.1,repeated(wood,w/1.4,1),a);
    for(let i=0;i<w;i+=.78)box(x+(i-w/2)*b+f*.032,.55,z-(i-w/2)*f+b*.032,.044,1,.043,edge,a);
    panel(1.1,.13,.08,veneer,.04);panel(1.17,.022,.096,gold,.05);panel(.08,.16,.09,edge,.045);
    panel(4.15,.33,.16,veneer,.08);panel(3.985,.045,.19,brass,.09);
    plane(x+f*.10,2.1,z+b*.10,w,4.2,vignette,a);
  }
  faceWall(-2.225,-5,9.55,0); faceWall(5.975,-5,2.05,0);
  faceWall(-7,.5,11,pi/2);faceWall(7,.5,11,-pi/2);faceWall(0,6,14,pi);
  for(let z of [-2.7,2.9])windowPane(7,z,4,-pi/2);
  windowPane(-5.33,-5,2.50,0);
  windowPane(-7,-2.8,2.35,pi/2);
  for(let x of [-4.5,4.5])windowPane(x,6,3.1,pi);
  for(let a of [-1,1]){
    box(a*1.05,1.57,5.86,2.02,3.14,.18,wood);
    plane(a*1.05,2.11,5.754,1.68,1.72,street,pi);
    for(let j of [-1,0,1])box(a*1.05+j*.56,2.11,5.717,.034,1.72,.05,edge);
    box(a*.2,1.20,5.68,.042,.6,.05,gold);
    box(a*2.12,1.57,5.78,.14,3.14,.29,edge);
    sconce(a*2.52,2.1,6,pi);
  }
  plane(0,3.42,5.88,1.43,.39,sign('В Ы Х О Д',1.43,.39,'#eae8ba','#1e5445','sans-serif',.47),pi);
  for(let x of [-3.35,3.45])box(x,4.29,.5,.22,.22,11,veneer);
  for(let z of [-4.35,-.45,3.45])box(0,4.23,z,14,.26,.2,veneer);
  for(let x of [-4.72,0,4.72])for(let z of [-2.2,1.8]){
    cyl(x,4.10,z,.06,.64,.06,brass);cyl(x,3.78,z,.82,.075,.82,edge);
    cyl(x,3.68,z,.66,.17,.66,frost);cyl(x,3.58,z,.54,.04,.54,brass);
    spill(x,3.53,z,1.24,1.24,shine);spill(x,.017,z,2.7,3.7,shine);
  }
  for(let a of [-1,1])sconce(a*6.97,2.21,.15,-a*pi/2);
  art(1.25,-5,0,1);art(6.14,-5,0,0);art(-7,4.1,pi/2,2);
  sconce(2.027,2.36,-5);sconce(5.39,2.36,-5);
  light(3.71,2.53,-3.86,0xffad63,5.8,5.5);
  light(5.6,2.55,1.3,0x94c9ff,5,6.5);
  // Rugs, cashier's kiosk and manually punched tickets.
  plane(-1.6,.009,.73,2.9,6.33,repeated(trim,1,2.25),0,-pi/2);
  plane(3.75,.009,-2.37,2.42,5.25,repeated(trim,1,2),0,-pi/2);
  spill(-1.6,.018,-2.42,5.15,1.46);
  box(-1.6,.5,-2.88,4,1,.54,repeated(wood,3,1));solid(-1.6,-2.88,4.25,.75);
  for(let i of [-1,1]){
    let x=-1.6+i*1.91;box(x,.56,-3.83,.16,1.12,2.24,wood);solid(x,-3.84,.20,2.25);
    box(x,1.1,-3.85,.32,.07,2.22,veneer);box(x,1.91,-2.9,.23,3.82,.24,wood);
    for(let y of [1.19,2.30,2.41,3.38])box(x,y,-2.9,.29,.058,.29,gold);
    plane(x,1.77,-2.76,.028,1.05,gold);
  }
  for(let x=-3.43;x<.28;x+=.61)box(x,.51,-2.59,.048,.89,.045,brass);
  box(-1.6,1.034,-2.82,4.22,.105,.78,veneer);box(-1.6,.92,-2.56,4.05,.065,.1,gold);box(-1.6,.096,-2.56,4.05,.16,.11,edge);
  box(-1.6,.55,-2.53,1.7,.41,.1,brass);
  plane(-1.6,.55,-2.471,1.63,.35,sign('К А С С А',1.63,.35,'#ffdfa0','#532517','Georgia,serif',.55));
  plane(-1.6,2.42,-4.79,3.78,2.63,repeated(curtain,2.5,1));box(-1.6,3.78,-4.72,3.98,.17,.21,brass);
  box(-1.6,2.55,-3.76,4.11,.13,2.12,veneer);
  box(-1.6,2.975,-2.78,4.53,.99,.48,edge);
  box(-1.6,2.98,-2.518,4.4,.89,.07,brass);
  plane(-1.6,2.99,-2.47,4.25,.801,sign('О К Т Я Б Р Ь',4.25,.80,'#ffdfa8','#69201e','Georgia,serif',.68));
  for(let y of [2.554,3.401])for(let i=-12;i<=12;i++)cyl(-1.6+i*.175,y,-2.454,.049,.045,.049,i%3?bulb:gleam,0,pi/2);
  for(let i of [-1,1])sconce(-1.6+i*1.63,1.94,-4.68);
  box(-1.6,3.526,-2.77,4.67,.13,.65,veneer);
  plane(-1.6,2.95,-2.38,4.72,1.46,shine);
  light(-1.54,2.19,-2.36,0xffca8b,3.85,4.7);
  light(-2.9,2.06,-4.11,0xff8238,2.9,4.5);
  light(-4.85,2.80,-.3,0xffaa69,4.8,6);
  // Mechanical punch and a stack of narrow tickets.
  box(-1.62,1.118,-2.65,.19,.064,.225,metal);
  box(-1.62,1.177,-2.69,.113,.1,.126,brass);
  cyl(-1.62,1.223,-2.67,.12,.165,.12,metal,0,0,pi/2);
  cyl(-1.62,1.322,-2.625,.023,.24,.023,brass,0,.44);
  cyl(-1.62,1.44,-2.567,.05,.072,.05,edge,0,.44);
  let coupon=lm(0xffffff,tex(128,64,(g,w,h)=>{
    fill(g,'#df9872',0,0,w,h);g.lineWidth=3;g.strokeStyle='#743f2c';g.strokeRect(4,5,120,54);
    write(g,'ОКТЯБРЬ',22,17,'#653324','serif',107);write(g,'ЗАЛ 3   •   № 1008',44,12,'#653324','serif',110);
  },17));
  for(let j=0;j<4;j++)plane(-1.39+j*.047,1.09+j*.001,-2.67-j*.024,.155,.08,coupon,rand()*.8,-pi/2);
  // Desk lamp, radio and paper ledger.
  cyl(-2.75,1.12,-2.89,.26,.065,.26,brass);cyl(-2.75,1.334,-2.89,.042,.42,.042,brass);
  cyl(-2.75,1.53,-2.81,.18,.39,.18,lit(0x3e996c),0,0,pi/2);box(-2.75,1.463,-2.81,.36,.05,.17,bulb);
  spill(-2.68,1.094,-2.83,.96,.66,shine);
  box(-.62,1.23,-2.936,.55,.288,.18,veneer);
  box(-.62,1.23,-2.836,.51,.25,.022,dark);
  for(let i=0;i<12;i++)box(-.84+i*.022,1.23,-2.82,.012,.206,.012,brass);
  box(-.486,1.288,-2.82,.178,.045,.015,amber);
  for(let x of [-.54,-.438])cyl(x,1.17,-2.80,.055,.046,.055,metal,0,pi/2);
  box(-2.18,1.12,-2.84,.49,.055,.305,0xbda985,.15);
  box(-2.18,1.152,-2.84,.5,.009,.32,0x4b3424,.15);

  solid(-6.12,1,1.79,1.94);
  box(-6.9,1.27,1,.17,2.54,1.85,wood);
  box(-6.10,.1,1,1.78,.205,1.91,edge);
  for(let z of [.1,1.9])box(-6.10,1.32,z,1.76,2.6,.154,wood);
  box(-6.08,2.53,1,1.85,.49,1.99,edge);
  let photo=sign('Ф О Т О',1.83,.398,'#5d161a','#ffd49a','sans-serif',.61);
  plane(-5.14,2.53,1,1.83,.398,photo,pi/2);
  plane(-6.06,2.53,2.00,1.65,.398,photo);
  box(-5.36,1.28,.45,.17,2.04,.53,curtain);
  box(-5.33,1.28,1.66,.17,2.05,.34,curtain);
  box(-6.11,1.41,.21,1.39,1.5,.05,metal);
  cyl(-6,1.5,.30,.285,.185,.285,dark,0,pi/2);
  cyl(-6,1.5,.4,.18,.029,.18,0x648495,0,pi/2);
  cyl(-5.94,.48,1.11,.092,.67,.092,brass);
  cyl(-5.94,.836,1.11,.52,.19,.52,0x9a4031);
  box(-5.89,2.24,.83,.78,.09,.22,bulb);
  spill(-5.35,.02,1,1.24,2.66,shade);

  // Hall entry and swinging double-leaf panel.
  box(3.75,3.63,-5,2.43,1.56,.2,veneer);
  box(3.75,3.22,-4.81,2.34,.572,.24,brass);
  plane(3.75,3.22,-4.676,2.25,.50,sign('З А Л    3',2.25,.5,'#40151e','#ffdc94','sans-serif',.58));
  for(let x of [2.475,5.025])box(x,1.47,-5,.145,2.94,.51,veneer);
  box(3.75,2.84,-5,2.75,.18,.46,edge);
  const door=new T.Group();door.position.set(4.95,0,-5);scene.add(door);
  for(let i of [-1.8,-.6]){
    box(i,1.37,0,1.19,2.74,.16,wood,0,0,0,door);
    for(let s of [-1,1]){
      box(i,1.70,.09*s,.94,1.73,.045,brass,0,0,0,door);
      box(i,1.70,.115*s,.86,1.65,.025,curtain,0,0,0,door);
      box(i,.18,.1*s,1.10,.25,.04,brass,0,0,0,door);
      box(i+(i< -1?.39:-.39),1.15,.18*s,.062,.55,.08,gold,0,0,0,door);
    }
  }
  // Dark auditorium with a clear centre aisle.
  const hall=lm(0x312331),red=lm(0x991f32),wine=lm(0x551728);
  const velvet=tex(64,64,(g,w,h)=>{
    fade(g,w,h,['#fff9db','#eadabd','#c2adb3','#a78597']);
    for(let i=0;i<64;i+=6)fill(g,'#0a010511',i,0,1,h);
    wear(g,w,h,35);
  },48);
  wine.map=red.map=velvet;
  plane(3.75,0,-12,9.5,14,hall,0,-pi/2);
  plane(3.75,.01,-11.8,2.35,13.6,repeated(trim,1,6),0,-pi/2);
  box(3.75,5.56,-12,9.5,.12,14,dark);
  for(let x of [-1.1,8.6]){solid(x,-12,.2,14);box(x,2.75,-12,.20,5.5,14,hall);}
  solid(3.75,-19.1,9.5,.2);box(3.75,2.75,-19.1,9.5,5.5,.2,hall);
  for(let x of [.775,6.725]){
    let width=x<3?3.55:3.55;
    solid(x,-5.15,width,.18);box(x,2.75,-5.15,width,5.5,.18,hall);
  }
  box(3.75,4.13,-5.15,2.43,2.76,.18,hall);
  plane(3.75,3.29,-5.27,1.38,.34,sign('В Ы Х О Д',1.38,.34,'#d9f3ce','#285143','sans-serif',.55),pi);
  light(3.75,2.35,-6.34,0xffc482,3.65,4.1);
  for(let x of [-.93,8.43]){
    for(let z of [-7.3,-11.3,-15.3]){
      box(x,2.74,z,.25,5.48,.3,veneer);sconce(x+(x<0?.15:-.15),2.67,z,x<0?pi/2:-pi/2);
      if(z>-15){
        const drape=repeated(curtain,2.4,1);drape.color.set(0x706974);
        plane(x,2.74,z-2,3.75,5.32,drape,x<0?pi/2:-pi/2);
      }
    }
  }
  box(3.75,.185,-17.75,9.5,.37,2.5,veneer);solid(3.75,-17.75,9.5,2.5);
  box(3.75,2.68,-18.36,7.05,4.07,.23,dark);
  const screen=plainMesh(new T.PlaneGeometry(6.72,3.78),lit(0xffffff),3.75,2.68,-18.20);
  screen.material.toneMapped=false;
  for(let x of [-.34,7.84]){
    box(x,2.93,-18.24,1.39,5.1,1.32,curtain);
    box(x,2.15,-18.21,1.41,.13,1.34,brass);
  }
  box(3.75,5.08,-18.15,9.43,.78,1.08,repeated(curtain,5,1));
  light(3.75,2.8,-16.7,0xc5d9ff,7.3,7);
  for(let row=0;row<6;row++){
    let z=-9.35-row*1.19;
    for(let s of [-1,1]){
      let start=3.75+1.33*s;
      solid(start+1.02*s,z,2.74,.76);
      for(let i=0;i<4;i++){
        const x=start+.68*s*i;
        box(x,.225,z,.36,.45,.35,dark);
        box(x,.46,z,.55,.15,.52,red);
        box(x,.77,z+.28,.605,.83,.145,wine,0,.07);
        box(x,.802,z+.204,.55,.72,.15,red,0,.07);
        box(x,1.146,z+.309,.56,.118,.145,red,0,.07);
        box(x,.53,z+.374,.43,.049,.021,edge);
        box(x,.46,z-.245,.54,.13,.055,wine);
        for(let sx of [-.305,.305]){box(x+sx,.465,z,.055,.46,.36,edge);box(x+sx,.696,z,.079,.068,.645,veneer);}
      }
      box(start-.335*s,.238,z,.025,.073,.22,amber);
      spill(start-.38*s,.026,z,.85,1.05,shine);
    }
  }
  const filmCan=new T.Group();filmCan.position.set(5.08,.535,-9.35);scene.add(filmCan);
  cyl(0,.068,0,.425,.135,.425,0xaca28b,0,0,0,filmCan);
  cyl(0,.139,0,.445,.033,.445,gold,0,0,0,filmCan);
  plane(0,.157,0,.28,.13,sign('ДУБЛЬ  I',.28,.13,'#482c23','#eedda5','monospace',.49),-.48,-pi/2,0,filmCan);
  plane(5.08,.985,-8.979,.29,.129,sign('6  /  8',.29,.129,'#ffd785','#592b26','serif',.57),0,.07);
  light(4.9,1.76,-9.69,0xffbc65,1.72,2.73);
  // A compact 16 mm projector on a small trolley.
  solid(2.25,-7,.98,1.36);
  for(let x of [1.86,2.64])for(let z of [-6.42,-7.58])box(x,.445,z,.066,.89,.066,edge);
  for(let y of [.18,.882])box(2.25,y,-7,.98,.092,1.36,veneer);
  box(2.25,1.135,-7,.41,.414,.67,metal);
  box(2.25,1.348,-7,.437,.037,.69,dark);
  for(let i=0;i<9;i++)box(2.458,1.18,-6.754-i*.037,.024,.17,.018,dark);
  for(let z of [-7.38,-6.62]){
    box(2.25,1.40,z,.055,.41,.049,brass);
    let reel=new T.Group();reel.position.set(2.32,1.58,z);scene.add(reel);reels.push(reel);
    cyl(0,0,0,.49,.088,.49,dark,0,0,pi/2,reel);
    for(let x of [-.06,.06]){
      cyl(x,0,0,.533,.03,.533,0x96968b,0,0,pi/2,reel);
      for(let i=0;i<6;i++)cyl(x*1.25,Math.sin(i*pi/3)*.17,Math.cos(i*pi/3)*.17,.128,.01,.128,dark,0,0,pi/2,reel);
    }
    cyl(0,0,0,.103,.218,.103,brass,0,0,pi/2,reel);
  }
  box(2.25,1.14,-6.65,.31,.28,.027,dark);
  for(let x of [2.15,2.25,2.35])cyl(x,1.18,-6.62,.048,.05,.048,x===2.25?amber:metal,0,pi/2);
  cyl(2.25,1.23,-7.41,.20,.23,.20,dark,0,pi/2);
  cyl(2.25,1.23,-7.53,.18,.048,.18,bulb,0,pi/2);
  const beam=new T.Group();scene.add(beam);beam.visible=false;
  const source=new T.Vector3(2.25,1.23,-7.55),target=screen.position;
  const rayon=lit(0xffecb0);rayon.transparent=true;rayon.opacity=.036;rayon.blending=T.AdditiveBlending;rayon.depthWrite=false;rayon.side=T.DoubleSide;
  let cone=plainMesh(new T.CylinderGeometry(.045,2.20,source.distanceTo(target),20,1,true),rayon,0,0,0,beam);
  cone.position.lerpVectors(source,target,.5);cone.quaternion.setFromUnitVectors(new T.Vector3(0,1,0),source.clone().sub(target).normalize());
  function update(t){
    if(beam.visible)rayon.opacity=.037+Math.sin(t*37)*.003;
    rain.map.offset.y=(t*.29)%1;
  }
  for(const {shape,m,parent,matrices} of batches.values()){
    const mesh=new T.InstancedMesh(shape,m,matrices.length);
    matrices.forEach((item,i)=>mesh.setMatrixAt(i,item));mesh.instanceMatrix.needsUpdate=true; parent.add(mesh);
  }
  batches.clear();
  return {walls,screen,door,glow,reels,beam,filmCan,update};
}
