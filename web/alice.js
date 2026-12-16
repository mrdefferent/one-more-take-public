import * as T from './three.js';

// Coordinates within the model are metres. The head pivot is at eye height.
export function createAlice() {
  const model = new T.Group();
  model.name = 'Алиса';
  const torso = new T.Group(), head = new T.Group();
  model.add(torso); torso.add(head);
  const v = (...p) => new T.Vector3(...p);
  const pi = Math.PI;
  const material = (color, options = {}) => new T.MeshStandardMaterial({
    color, roughness: 0.93, side: T.DoubleSide, ...options
  });
  function add(parent, geometry, m, x=0,y=0,z=0) {
    const obj=new T.Mesh(geometry,m);
    obj.position.set(x,y,z); parent.add(obj);
    return obj;
  }
  function orb(parent,m,p,rx,ry=rx,rz=rx){
    const g = new T.SphereGeometry(1,10,7); g.scale(rx,ry,rz);
    return add(parent,g,m,...p);
  }
  function shape(parent,m,positions,index,uv) {
    const g = new T.BufferGeometry();
    g.setAttribute('position',new T.Float32BufferAttribute(positions,3));
    if (uv) g.setAttribute('uv',new T.Float32BufferAttribute(uv,2));
    g.setIndex(index); g.computeVertexNormals();
    return add(parent,g,m);
  }
  // Rings listed upwards as [height, radius X, radius Z, centre Z, centre X].
  function form(parent,m,profile,n=14,start=-pi,end=pi,modify=null) {
    const positions=[],uv=[],index=[];
    profile.forEach(([y,rx,rz,oz=0,ox=0],i)=>{
      for(let j=0;j<=n;j++){
        const a = start+(end-start)*j/n;
        const p=[ox+rx*Math.sin(a),y,oz+rz*Math.cos(a),j/n,i/(profile.length-1)];
        if(modify)modify(p,a,j);
        positions.push(p[0],p[1],p[2]); uv.push(p[3],p[4]);
        if (i && j) {
          const c=i*(n+1)+j;
          index.push(c-n-2,c-n-1,c,c-n-2,c,c-1);
        }
      }
    });
    return shape(parent,m,positions,index,uv);
  }
  function bone(parent,m,a,b,r,s=r){
    const delta=v(...b).sub(v(...a));
    const obj=add(parent,new T.CylinderGeometry(s,r,delta.length(),8),m,...a);
    obj.position.addScaledVector(delta,0.5);
    obj.quaternion.setFromUnitVectors(v(0,1,0),delta.normalize()); return obj;
  }
  function map(width,height){
    const c=document.createElement('canvas');c.width=width;c.height=height;
    const tex=new T.CanvasTexture(c);tex.colorSpace=T.SRGBColorSpace;
    tex.magFilter=T.NearestFilter;
    return [c.getContext('2d'),tex];
  }
  const skin=material(0xe6b79e), lips=material(0xac6a56), boot=material(0x231c21);
  const steel=material(0xc8bdac,{metalness:.35,roughness:.43,emissive:0x261e18});
  const jacket=material(0x372f30,{roughness:.59,flatShading:true});
  const trim=material(0x20191e,{flatShading:true}), flap=material(0x4e4240,{roughness:.55,flatShading:true});
  const leg=material(0x453338);
  const curls=[0x1d131d,0x2b1b27,0x382231,0x412638,0x341d28].map(c=>material(c,{flatShading:true,roughness:.74}));
  const [f,faceTex]=map(240,324);
  const faceMat=material(0xffffff,{map:faceTex,emissiveMap:faceTex,emissive:0x49413e});
  // The painted face follows the cheek and jaw mesh. Expression frames
  // change only when the lids, gaze, lips or emotion actually change.
  let expression='';
  function paint(blink,look,open,worried){
    const key=[blink,look,open,worried].join();
    if(key===expression)return;
    expression=key;
    f.setTransform(1.2,0,0,-1.2,120,162);
    f.fillStyle='#eac2a9';f.fillRect(-100,-135,200,270);
    function fade(x,y,w,h,color){
      f.save();f.translate(x,y);f.scale(w,h);
      const g=f.createRadialGradient(0,0,0,0,0,1);
      g.addColorStop(0,color);g.addColorStop(1,'rgba(146,78,66,0)');
      f.fillStyle=g;f.fillRect(-1,-1,2,2);f.restore();
    }
    function fill(s,color){f.fillStyle=color;f.fill(new Path2D(s))}
    function line(s,color,w){f.strokeStyle=color;f.lineWidth=w;f.stroke(new Path2D(s))}
    const shade=f.createLinearGradient(0,26,0,90);
    shade.addColorStop(0,'#824d3700');shade.addColorStop(1,'#4f2725de');f.fillStyle=shade;f.fillRect(-100,26,200,110);
    fade(0,-76,36,12,'#99625299');fade(0,-45,16,16,'#a26958a1');
    fade(0,-30,6,13,'#ffddc8');
    for(const side of [-1,1]){
      f.save(); f.scale(side,1);
      fade(48,-26,42,22,'#b35d5680');fade(42,5,43,27,'#754035ce');
      fade(39,-3,34,17,'#6a3a33ae');
      line('M 17 7 Q 32 23 63 11','#75443cbc',1.7);
      line('M 25 -9 Q 42 -14 56 -5','#91564cab',1.2);
      f.save();f.scale(1,1-.47*blink);
      const socket = new Path2D('M 15 -4 Q 28 13 60 6 Q 46 -13 15 -4 Z');
      f.fillStyle='#eadbd1';f.fill(socket);
      f.save();f.clip(socket);
      const x=37+side*look;
      f.fillStyle='#261c1c';f.beginPath();f.arc(x,3,11.2,0,2*pi);f.fill();
      const iris=f.createLinearGradient(0,-7,0,8);
      iris.addColorStop(0,'#bd9462');iris.addColorStop(.51,'#644636');iris.addColorStop(1,'#251c23');
      f.fillStyle=iris;f.beginPath();f.arc(x,3,9.6,0,pi*2);f.fill();
      f.fillStyle='#1b1519';f.beginPath();f.arc(x,3,5.3,0,pi*2);f.fill();
      const lid=f.createLinearGradient(0,6,0,-5);
      lid.addColorStop(0,'#391519b0');lid.addColorStop(1,'#39151900');
      f.fillStyle=lid;f.fillRect(0,-10,80,30);
      f.fillStyle='#ffefe3';f.beginPath();f.arc(x-side*4,3.4,1.65,0,pi*2);f.fill();f.restore();
      fill('M 14 -5 Q 23 13 54 10 L 69 13 Q 60 7 56 2 Q 28 9 14 -5','#25181b');
      line('M 18 -5 Q 45 -13 60 6','#5c392f',1.25);
      f.restore();
      if(blink===2)line('M 14 -3 Q 41 -6 63 2','#24171c',3.4);
      f.translate(0,side===1?1:-.5);
      fill(worried?'M 13 31 Q 22 33 50 25 L 66 19 L 52 28 Q 25 38 13 37 Z':
        'M 12 21 Q 20 19 49 26 L 69 20 L 50 30 Q 26 26 12 27 Z','#432c29');
      fade(7,-45,7,3,'#794134');f.restore();
    }
    const corner=worried?-76:-68;
    fill('M -22 -72 L -4 -69 L 0 -70 L 5 -69 L 22 '+corner+' Q 0 -79 -22 -72','#98564e');
    fade(0,-76-open,16,6,'#cb8174');
    line('M -23 -72 Q 1 -78 23 '+corner,'#4c2522',2.1);
    if(open)fill('M -19 -73 Q 0 -69 18 -72 Q 0 '+(-76-open*2)+' -19 -73','#4b2524');
    line('M -6 '+(-77-open)+' L 4 '+(-77-open),'#f1b39e',1.7);
    faceTex.needsUpdate=true;
  }
  paint(0,0,0,false);
  form(head,faceMat,[[-.113,.0001,.0001,.053],[-.112,.009,.018,.053],[-.104,.029,.042,.032],[-.081,.055,.063,.017],[-.051,.073,.078,.005],[-.024,.084,.089,0],[0,.087,.089,-.002],[.024,.088,.096,-.005],[.06,.09,.101,-.008],[.099,.068,.074,-.009],[.121,.018,.022,-.01]],28,-pi,pi,(p,a)=>{
    if(Math.cos(a)>0) p[2]+=.014*Math.sin(a)**2*Math.cos(a);
    p[3]=.5+p[0]/.2;p[4]=.5+p[1]/.27;
  });
  // A shallow nose bridge emerges from the face.
  shape(head,skin,[0,.008,.087,-.011,-.041,.083, 0,-.041,.101, .011,-.041,.083, 0,-.048,.082],[0,1,2,0,2,3,1,4,2,2,4,3]);
  for(const side of [-1,1]){
    orb(head,skin,[side*.085,-.023,.001],.014,.024,.014);
    orb(head,lips,[side*.091,-.021,.007],.007,.014,.009);
    bone(head,steel,[side*.091,-.036,.031],[side*.093,-.039,.067],.0015);
    const ring=add(head,new T.TorusGeometry(.014,.00175,5,14),steel,side*.093,-.054,.067);
    ring.scale.set(.75,1.2,1);ring.rotation.y=side*.54;
  }
  for(const x of [.048,.056]){
    let z=.079-(x-.048)*.55;
    bone(head,steel,[x-.003,.023,z+.003],[x+.003,.035,z-.003],.0013);
    orb(head,steel,[x-.003,.023,z+.003],.0025);orb(head,steel,[x+.003,.035,z-.003],.0026);
  }
  // Tapered polygonal locks with individual sharp ridges.
  function lock(parent,m,start,mid,tip,w,tilt=0){
    const axis=v(Math.cos(tilt),0,Math.sin(tilt)),normal=v(-Math.sin(tilt),0,Math.cos(tilt));
    const path=[...start,...mid,...tip],verts=[],idx=[];
    for(let i=0;i<3;i++){
      const pt=v(...path.slice(i*3,i*3+3));
      const r=[.74*w,w,.0001][i];
      for(const [x,z] of [[-1,0],[-.25,.42],[.57,.29],[1,0],[0,-.5]]){
        verts.push(...pt.clone().addScaledVector(axis,x*r).addScaledVector(normal,z*r).toArray());
      }
    }
    for(let i=0;i<2;i++)for(let j=0;j<5;j++){
      const k=i*5+j,b=i*5+(j+1)%5;
      idx.push(k,k+5,b,k+5,b+5,b);
    }
    shape(parent,m,verts,idx);
  }
  // A continuous hairline under the separated locks. Lower at the
  // temples and nape, with a small asymmetric part over the brow.
  form(head,curls[0],[
    [0,.102,.116,-.014],[.28,.107,.122,-.014],
    [.59,.101,.119,-.016],[.82,.083,.095,-.014],
    [.965,.049,.059,-.009],[1,0,0,-.006]
  ],36,-pi,pi,(p,a)=>{
    const f=p[1],front=T.MathUtils.smoothstep(Math.cos(a),.25,.84);
    const edge=-.085+.137*front+.009*Math.cos(a*4+.62);
    p[1]=edge+(.148-edge)*f;
    if(f<.5)p[2]-=.006*front*(1-f*2);
  });
  for(let i=-6;i<=6;i++){
    const a=i*.237, side=i<0?-1:1;
    const x=Math.sin(a),z=Math.cos(a);
    lock(head,curls[1+((i+6)%4)],
      [.022*x-.018,.136,.038*z],
      [.075*x-.009,.10+.009*Math.cos(i*1.7),.094*z],
      [.122*x+.014*side,.038-.089*(1-z)+.009*Math.cos(i*2.32),.109*z],
      .027,-a);
  }
  orb(head,curls[0],[0,.038,-.035],.111,.108,.101);
  orb(head,curls[0],[0,-.025,-.075],.117,.158,.084);
  for(let i=0;i<13;i++){
    const a=i*pi/12,c=Math.cos(a),s=Math.sin(a);
    lock(head,curls[1+i%4],[.062*c,.089,-.01-.063*s],[.112*c,-.039,-.02-.11*s],[.167*c,-.239-.038*(i%3),-.066-.071*s],.047,1.57-a);
  }
  for(const d of [-1,1]){
    const tuft=(i,a,b,c,w,tilt)=>lock(head,curls[i], [d*a[0],a[1],a[2]],[d*b[0],b[1],b[2]],[d*c[0],c[1],c[2]],w,d*tilt);
    tuft(1,[.043,.104,.027],[.099,.019,.04],[.133,-.212,.062],.033,-.7);
    tuft(2,[.035,.11,.033],[.1,.04,.038],[.162,-.038,.008],.032,-.8);
    tuft(4,[.018,.13,.034],[.082,.083,.071],[.157,.014,.042],.032,-.59);
    tuft(1,[.024,.13,.021],[.083,.059,.027],[.156,.05,-.017],.039,-.62);
    tuft(2,[.016,.117,.046],[.071,.058,.078],[.079,-.069,.084],.021,-.44);
    tuft(1,[.01,.126,.045],[.067,.064,.08],[.116,-.003,.055],.025,-.58);
    lock(torso,curls[1],[d*.096,1.595,-.008],[d*.112,1.429,.095],[d*.085,1.266,.173],.04,-d*.32);
    lock(torso,curls[2],[d*.079,1.555,.008],[d*.091,1.408,.124],[d*.123,1.315,.186],.022,-d*.5);
  }
  lock(head,curls[3],[-.036,.135,.04],[-.01,.088,.099],[.04,.041,.095],.025,-.08);
  lock(head,curls[1],[-.039,.118,.041],[-.061,.065,.088],[-.066,-.018,.084],.022,.18);
  lock(head,curls[2],[-.035,.123,.05],[-.031,.051,.106],[.011,-.033,.117],.027,.1);
  form(torso,material(0xc8977d),[[1.366,.113,.089,0],[1.432,.055,.054,.004],[1.497,.045,.047,0],[1.54,.043,.044,0]]);
  const [tee,teeTex]=map(96,128);
  tee.fillStyle='#373132';tee.fillRect(0,0,96,128);
  for(let j=0;j<128;j++)for(let i=0;i<96;i++){
    const radius=Math.hypot(i-48,j-54),angle=Math.atan2(j-54,i-48);
    const d=Math.abs(radius-17);
    const flicker=1.1+.4*Math.sin(angle*15)+.3*Math.sin(angle*34);
    tee.fillStyle='rgba(242,210,164,'+Math.exp(-d/(radius<17?1:3*flicker))+')';
    tee.fillRect(i,j,1,1);
  }
  form(torso,material(0xffffff,{map:teeTex}),[[.9,.151,.1],[1.01,.136,.09],[1.075,.124,.082],[1.184,.147,.109,.01],[1.245,.163,.125,.017],[1.299,.17,.115,.013],[1.369,.177,.088,.006],[1.403,.156,.079],[1.426,.082,.068]],22,-pi,pi,p=>{p[3]=.5+p[0]/.314;p[4]=(p[1]-.995)/.414});
  form(torso,trim,[[1.409,.14,.079],[1.428,.078,.069],[1.427,.062,.051]]);
  const jacketProfile=[[.979,.173,.125],[1,.176,.125],[1.015,.166,.118],[1.066,.147,.105],[1.088,.151,.11],[1.154,.16,.129,.008],[1.25,.188,.147,.017],[1.36,.199,.129],[1.39,.19,.112],[1.424,.105,.085]];
  form(torso,jacket,jacketProfile,20,.53,2*pi-.53);
  for(const d of [-1,1]){
    const pt=(x,y,z)=>[x*d,y,z];
    const patch=(m,list)=>shape(torso,m,list.flatMap(p=>pt(...p)),[0,1,2,0,2,3]);
    patch(flap,[[.08,1.44,.057],[.177,1.356,.109],[.057,1.299,.164],[.068,1.374,.114]]);
    patch(flap,[[.097,1.335,.135],[.169,1.275,.138],[.081,1.154,.14],[.062,1.306,.166]]);
    for(const p of [[.15,1.355,.121],[.142,1.273,.149],[.182,1.407,.065]])orb(torso,steel,pt(...p),.0065);
    const edges=jacketProfile.slice(0,7).map(([y,rx,rz,oz=0])=>pt(.504*rx,y,.868*rz+oz));
    for(let i=1;i<edges.length;i++)bone(torso,steel,edges[i-1],edges[i],.0018);
    bone(torso,trim,pt(.13,1.124,.092),pt(.156,1.032,.067),.008);
    bone(torso,steel,pt(.13,1.124,.099),pt(.146,1.07,.087),.002);
    // Jacket sleeves, hands resting by her hips.
    form(torso,jacket,[[1.015,.05,.04,-.01,.245*d],[1.04,.076,.072,-.012,.244*d],[1.085,.073,.08,-.01,.241*d],[1.105,.072,.069,-.01,.237*d],[1.113,.075,.083,-.011,.235*d],[1.181,.067,.074,-.008,.222*d],[1.29,.074,.088,0,.205*d],[1.34,.075,.089,.005,.19*d],[1.391,.07,.08,.01,.18*d],[1.413,.046,.068,.002,.163*d],[1.42,.01,.01,0,.16*d]],11);
    patch(flap,[[.118,1.425,.012],[.207,1.412,.017],[.206,1.396,.069],[.151,1.407,.068]]);
    
    const wrist=pt(.175,.896,.115);
    bone(torso,jacket,pt(.243,1.075,.004),wrist,.071,.052);
    bone(torso,trim,pt(.187,.923,.099),wrist,.056,.053);
    bone(torso,skin,wrist,pt(.145,.867,.127),.029,.032);
    orb(torso,skin,pt(.144,.864,.125),.035,.042,.021);
    for(let i=0;i<4;i++)bone(torso,skin,pt(.115+i*.015,.848,.137),pt(.103+i*.017,.81+.006*Math.abs(2-i),.13),.0082,.006);
    bone(torso,skin,pt(.122,.866,.133),pt(.095,.84,.138),.01,.008);
  }
  const [plaid,plaidTex]=map(128,64);
  plaid.fillStyle='#8e3036';plaid.fillRect(0,0,128,64);
  for(let i=0;i<128;i+=16){
    plaid.fillStyle='#130e1e99';plaid.fillRect(i,0,7,64);plaid.fillRect(0,i,128,7);
    plaid.fillStyle='#180613bb';plaid.fillRect(i+11,0,1,64);plaid.fillRect(0,i+11,128,1);
    plaid.fillStyle='#b6986c77';plaid.fillRect(i+2,0,1,64);plaid.fillRect(0,i+2,128,1);
  }
  form(model,material(0xffffff,{map:plaidTex,flatShading:true}),[[.62,.233,.183],[.886,.173,.133],[.985,.148,.108]],48,-pi,pi,(p,a,j)=>{
    if(j%2){p[0]*=.95;p[2]*=.94}p[4]=(p[1]-.62)/.365;
  });
  for(let i=0;i<21;i++){
    const a=i*.065,ring=add(model,new T.TorusGeometry(.006,.0015,4,7),steel,.192*Math.sin(a),.975-.078*Math.sin(a*2.35),.147*Math.cos(a));
    ring.rotation.y=a;ring.rotation.x=i%2?.67:-.67;
  }
  for(const d of [-1,1]){
    form(model,leg,[[.124,.039,.047,0,.117*d],[.346,.058,.067,-.007,.108*d],[.474,.056,.058,.012,.094*d],[.686,.079,.086,0,.09*d],[.825,.084,.097,0,.083*d]],10);
    form(model,boot,[[0,.058,.124,.045,.117*d],[.054,.063,.125,.048,.117*d],[.091,.061,.097,.024,.117*d],[.14,.058,.066,0,.117*d],[.216,.06,.065,0,.117*d]],10);
  }

  // Combine fixed accessories within each independently moving part.
  // Each material now costs at most one draw per part.
  for (const part of [head,torso,model]) {
    const batches=new Map();
    for(const mesh of part.children.slice()){
      if(!mesh.isMesh || mesh.material.map)continue;
      const mat=mesh.material;
      if(!batches.has(mat))batches.set(mat,{positions:[],normals:[],indices:[]});
      const {positions,normals,indices}=batches.get(mat);
      mesh.updateMatrix();
      const g=mesh.geometry.applyMatrix4(mesh.matrix);
      const base=positions.length/3;
      for(const i of g.index.array)indices.push(base+i);
      positions.push(...g.attributes.position.array);
      normals.push(...g.attributes.normal.array);
      part.remove(mesh);
      g.dispose();
    }
    for(const [mat,b] of batches){
      const g = new T.BufferGeometry();
      g.setAttribute('position',new T.Float32BufferAttribute(b.positions,3));
      g.setAttribute('normal',new T.Float32BufferAttribute(b.normals,3));
      g.setIndex(b.indices);
      add(part,g,mat);
    }
  }
  // Put a restrained, pixel-scale grain into the unwrapped leather,
  // sleeves and hair. A shared texture keeps the WebGL shader count low.
  const [grain,grainTex]=map(32,32);
  let seed = 1998;
  for(let y=0;y<32;y++)for(let x=0;x<32;x++){
    seed=(Math.imul(1664525,seed)+1013904223)>>>0;
    grain.fillStyle='rgb('+[1,1,1].map(()=>210+(seed%46)).join(',')+')';
    grain.fillRect(x,y,1,1);
  }
  grainTex.wrapS=grainTex.wrapT=T.RepeatWrapping;
  const cloth=[jacket,flap,trim,...curls];
  for(const m of cloth){
    m.map=grainTex;
    m.color.multiplyScalar(1.18);
  }
  model.traverse(obj=>{
    if(!cloth.includes(obj.material))return;
    const g=obj.geometry, a=g.attributes.position, uv=[];
    const hair=curls.includes(obj.material);
    for(let k=0;k<a.count;k++){
      uv.push((a.getX(k)+a.getZ(k)*.29)*5,a.getY(k)*(hair?4:5));
    }
    g.setAttribute('uv',new T.Float32BufferAttribute(uv,2));
  });
  const gaze = new T.Vector3();
  function update(t,camera,speaking=false,worried=false){
    const p=model.worldToLocal(gaze.copy(camera));
    const yaw=T.MathUtils.clamp(Math.atan2(p.x,p.z),-.72,.72);
    const pitch=T.MathUtils.clamp(Math.atan2(1.6-p.y,Math.hypot(p.x,p.z)),-.18,.18);
    const pulse=Math.sin(t*2.18);
    torso.rotation.y=yaw*.28-.045+.016*Math.sin(t*.89);
    torso.position.y=.004*pulse;
    head.position.set(.009*Math.sin(t*.95),1.6+.002*pulse,.019+.003*Math.sin(t*1.32));
    head.rotation.set(pitch+.027*pulse+(speaking?.038*Math.sin(t*9):0),yaw*.72+.045+.023*Math.sin(t*.81),worried ? .01 : .108+.037*Math.cos(t*1.44),'YXZ');
    const blink=Math.max(0,2-Math.floor(Math.abs(t%3.78-2.42)*23));
    const mouth=speaking?Math.round(3*Math.abs(Math.sin(t*9.18))):0;
    paint(blink,Math.round(4*yaw),mouth,worried);
  }
  update(0,v(0,1.6,4));
  return {model,update};
}
