import * as T from './three.js';
import {createCinema} from './cinema.js';
import {createAlice} from './alice.js';
import {createStranger} from './stranger.js';

export const stillPath=globalThis.OMT_COVER||'assets/after-hours.png';
const vec=(...args)=>new T.Vector3(...args);
const clamp=T.MathUtils.clamp;
export const goals=[
  [-1.6,1.89,-3.3], [3.75,1.55,-4.65], [5.08,1.40,-9.03],
  [2.25,2.04,-7],null,null,[2.25,2.04,-7],[-1.6,1.89,-3.3],[0,1.42,5.55],[-1.6,1.89,-3.3]
];

// A canvas texture is projected onto the screen in the actual 3D room.
function projector(screen) {
  const film=document.createElement('canvas');
  film.width=640;film.height=360;
  const c=film.getContext('2d');
  const image=new Image();image.src=stillPath;
  const map=new T.CanvasTexture(film);map.colorSpace=T.SRGBColorSpace;
  map.magFilter=T.NearestFilter;screen.material.map=map;screen.material.fog=false;
  let prev=-1;
  const text=(s,y,size,color='#fff1cb')=>{
    c.fillStyle=color;c.textAlign='center';c.font='500 '+size+'px Oswald, sans-serif';c.fillText(s,320,y,585);
  };
  return (phase,t)=>{
    const frame=phase===-1?-1000-Math.floor(12*t):phase===4?Math.floor(16*t):phase===5?-5:phase===6?-6:-100;
    if(frame===prev)return;prev=frame;
    c.fillStyle='#201e22';c.fillRect(0,0,640,360);
    if(phase===-1){
      const light=c.createRadialGradient(320,176,46,320,176,360);
      light.addColorStop(0,'#ffe9c0');light.addColorStop(.58,'#dfbb91');light.addColorStop(1,'#704239');
      c.fillStyle=light;c.fillRect(0,0,640,360);
      c.save();c.translate(320,180+Math.sin(frame)*.8);
      c.fillStyle='#42312c40';c.beginPath();c.moveTo(0,0);
      c.arc(0,0,392,-Math.PI/2,t*1.4%(2*Math.PI)-Math.PI/2);c.fill();
      c.strokeStyle='#39232577';c.lineWidth=2;c.beginPath();c.moveTo(-320,0);c.lineTo(320,0);c.moveTo(0,-180);c.lineTo(0,180);c.stroke();
      for(const r of [126,138]){c.strokeStyle='#fff3cfcc';c.lineWidth=4;c.beginPath();c.arc(0,0,r,0,Math.PI*2);c.stroke()}
      c.restore();
      text('3',256,192,'#37232a');
      c.fillStyle='#31191763';
      for(let i=0;i<76;i++)c.fillRect(Math.random()*640,Math.random()*360,1+Math.random()*3,1.6);
      c.fillStyle='#fff4d559';c.fillRect(472+Math.sin(frame*.16)*2,0,1,360);
      if(Math.random()<.13)c.fillRect(Math.random()*640,0,1.4,360);
    }else if(phase===4){
      c.fillStyle='#ddcca8';c.fillRect(0,0,640,360);
      if(t<1.75){
        c.strokeStyle='#2a231e';c.lineWidth=2;c.beginPath();
        c.arc(320,180,138,0,Math.PI*2);c.moveTo(0,179);c.lineTo(640,179);
        c.moveTo(319,0);c.lineTo(319,360);c.stroke();
        c.beginPath();c.moveTo(320,180);c.arc(320,180,400,-1.571,t*11-1.571);c.lineTo(320,180);
        c.fillStyle='#38242148';c.fill();
        text(String(Math.max(1,3-Math.floor(t*1.71))),245,173,'#171618');
      }else if(t<8.8){
        if(image.naturalWidth){
          c.save();c.filter='grayscale(95%) contrast(135%) sepia(35%)';
          const z=1+Math.pow((t-1.75)/7,2)*.54;c.translate(320,132);
          c.scale(z,z);c.drawImage(image,-320,-132+Math.random()*3,640,360);c.restore();
        }
        // A third face forms in the window between them.
        if(t>5.1){
          c.save();c.globalAlpha=clamp((t-5.1)/1.6,0,1);c.translate(327,51);
          c.fillStyle='#0b0909';c.beginPath();c.ellipse(1,0,22,34,0,0,2*Math.PI);c.fill();
          c.beginPath();c.moveTo(-17,18);c.lineTo(-38,44);c.lineTo(-35,80);
          c.lineTo(44,57);c.lineTo(42,37);c.lineTo(16,19);c.fill();
          c.strokeStyle='#ede5c0aa';c.lineWidth=1;
          for(const x of [-9,11]){c.beginPath();c.ellipse(x,3,8,4,-.1,0,Math.PI*2);c.stroke()}
          c.restore();
        }
        c.fillStyle='#110c09bf';c.fillRect(0,298,640,62);
        text(t<5?'16.10.98     22:47:13':'16.10.98     22:47:13      /      ДУБЛЬ  47',340,26);
      }else{
        c.fillStyle='#100f0e';c.fillRect(0,0,640,360);text('ОБЕРНИСЬ',210,74,'#fff0d3');
      }
      for(let n=0;n<14;n++){c.fillStyle='#27161676';c.fillRect(Math.random()*640,Math.random()*360,1.8,2)}
      c.fillStyle='#fff6cf2a';c.fillRect(Math.random()*640,0,1,360);
    }else if(phase===5){c.fillStyle='#151315';c.fillRect(0,0,640,360);text('ОБЕРНИСЬ',210,74)}
    else if(phase===6){text('◀◀   22:47',207,62,'#dc6043')}
    else{c.fillStyle='#544f4b';c.fillRect(0,0,640,360);text('О К Т Я Б Р Ь',181,37,'#978c7c');text('ЗАЛ   3',223,19,'#948674')}
    map.needsUpdate=true;
  };
}

export function createWorld(canvas,core){
  const renderer=new T.WebGLRenderer({canvas,antialias:false,alpha:false,powerPreference:'high-performance'});
  const scene=new T.Scene(),camera=new T.PerspectiveCamera(65,1,.035,46);
  scene.fog=new T.FogExp2(0x130f12,.031);
  scene.background=new T.Color(0x0b0707);
  const space=createCinema(scene);
  for(const wall of space.walls)core.wall(...wall);
  const ambient=new T.HemisphereLight(0xfff6e7,0x99898c,1.1);
  const flash=new T.SpotLight(0xffe6be,0,14,.48,.78,1.37);
  camera.add(flash,flash.target);flash.target.position.z=-1;flash.position.set(.09,-.12,0);
  scene.add(camera,ambient);
  const power=space.glow.map(light=>light.intensity);
  const dust=new T.BufferGeometry(),motes=new Float32Array(3*385);
  for(let i=0;i<motes.length;i+=3){
    motes[i]=1+Math.random()*6.7;
    motes[i+1]=.8+Math.random()*3.9;
    motes[i+2]=-8.7-Math.random()*8;
  }
  dust.setAttribute('position',new T.BufferAttribute(motes,3));
  const flecks=new T.Points(dust,new T.PointsMaterial({
    color:0xffdda9,transparent:true,opacity:.39,size:.011,depthWrite:false,blending:T.AdditiveBlending
  }));
  scene.add(flecks);
  const reduced=matchMedia('(prefers-reduced-motion: reduce)').matches;
  function title(t){
    if(reduced)t=.64;
    const flicker=.94+.04*Math.sin(t*13)+.025*Math.sin(t*22);
    const aspect=camera.aspect;
    camera.fov=clamp(2*Math.atan(.79/aspect)*180/Math.PI,44,77);
    camera.updateProjectionMatrix();
    camera.position.set(3.18+.17*Math.sin(t*.16),1.59+.035*Math.sin(t*.4),-7.72-.13*Math.sin(t*.28));
    camera.lookAt(3.75-2.35*Math.max(1,aspect/1.35),1.86,-18.2);
    ambient.intensity=.57;flash.intensity=0;
    space.glow.forEach((l,i)=>l.intensity=power[i]*(l.position.z< -14?1.2*flicker:.64));
    space.beam.visible=true;space.filmCan.visible=false;
    space.update(t);space.screen.material.color.setScalar(flicker);
    flecks.visible=true;flecks.position.set(Math.sin(t*.23)*.25,.31*Math.sin(t*.31),Math.sin(t*.25)*.5);
    showFilm(-1,t);
    ghost.model.visible=t%18>12.7&&t%18<15.9;
    if(ghost.model.visible){
      ghost.model.position.set(4.23,-.06,-14.58);ghost.model.rotation.y=-.15;ghost.update(t);
    }
    renderer.render(scene,camera);
  }
  const alice=createAlice(),ghost=createStranger();
  alice.model.position.set(-1.6,0,-3.45);scene.add(alice.model,ghost.model);
  const showFilm=projector(space.screen);
  const marker=vec();
  let door=0;
  const gl=renderer.getContext(), gpu=gl.getExtension('WEBGL_debug_renderer_info');
  const slow=gpu&&/swiftshader|llvmpipe/i.test(gl.getParameter(gpu.UNMASKED_RENDERER_WEBGL));
  function resize(){
    const w=canvas.clientWidth,h=canvas.clientHeight;
    camera.aspect=w/h;camera.updateProjectionMatrix();
    const scale=Math.min(1.5,1000/w,760/h,Math.sqrt((slow?126000:550000)/(w*h)));
    renderer.setSize(Math.round(w*scale),Math.round(h*scale),false);
  }
  resize();window.addEventListener('resize',resize);
  function draw(s){
    const {dt,t,phase,yaw,pitch,cut,elapsed}=s;
    flecks.visible=false;space.screen.material.color.setScalar(1);
    const halls=s.z< -5;
    const bob=.028*Math.sin(s.bob)*s.speed;
    const pos=vec(s.x,1.61+bob,s.z);
    camera.position.copy(pos);
    camera.rotation.set(pitch,-yaw,0,'YXZ');
    let fov=camera.aspect<1?76:65;
    if(cut==='alice'){
      camera.position.set(-1.35+.012*Math.sin(t*.6),1.60,-2.56);
      camera.lookAt(-1.6,1.496,-3.42);
      fov=camera.aspect<1?58:40;
    }else if(cut==='screen'){
      const z=Math.min(1,elapsed/2.2);
      camera.position.set(3.75,1.66+.11*z,-8.33-.7*z);
      camera.lookAt(3.75,2.6,-18.2);
      fov=Math.min(95,Math.max(34,2*Math.atan(.47/camera.aspect)*180/Math.PI)+7*(1-z));
    }else if(cut==='ghost'){
      const v=s.ghostPos;
      camera.lookAt(v.x,1.92,v.z);
      fov=64-Math.min(1,elapsed)*12;
    }
    if(s.rewinding){
      const jitter=Math.sin(elapsed*22)*.026;
      camera.rotation.z+=jitter;camera.position.y+=jitter;fov+=Math.sin(elapsed*4)*10;
    }
    if(Math.abs(camera.fov-fov)>.01){camera.fov=fov;camera.updateProjectionMatrix()}
    const spooky=(phase>=4&&phase<=6);
    ambient.intensity=spooky?.4:phase>=7?.80:1.08;
    const flicker=(phase>=7&&Math.sin(t*2.45)>.89&&Math.cos(t*25)>.2)?.4:1;
    space.glow.forEach((light,i)=>{
      light.intensity=power[i]*(spooky?(phase===4?.4:.2):phase>=7?.72*flicker:1);
    });
    flash.intensity=(!cut&&s.light)?6.5:0;
    const open=phase>=2&&phase<=6;
    door=phase>2&&open?1:clamp(door+(open?1:-1)*dt*1.4,0,1);
    if(!open&&s.z> -1)door=0;
    space.door.rotation.y=-Math.PI*.5*(door*door*(3-2*door));
    space.filmCan.visible=phase<3;
    space.beam.visible=spooky;
    for(const reel of space.reels)if(spooky)reel.rotation.x+=dt*(s.rewinding?-14:phase===4?4:.42);
    space.update(t);
    showFilm(phase,elapsed);
    alice.update(t,camera.position,cut==='alice'&&s.speaking,phase>=7);
    ghost.model.visible=phase===5;
    if(ghost.model.visible){
      ghost.model.position.copy(s.ghostPos);
      ghost.model.rotation.y=Math.atan2(s.x-s.ghostPos.x,s.z-s.ghostPos.z);
      ghost.update(t);
    }
    renderer.render(scene,camera);
    let target=goals[phase];
    if(!target||cut)return null;
    if(phase===2&&!halls)target=[3.75,1.8,-5.55];
    if((phase===3||phase===6)&&!halls)target=[3.75,1.8,-5.55];
    if(phase===1&&s.z< -3.1&&s.x<.4)target=[1.4,1.4,-1.8];
    marker.set(...target).project(camera);
    const dx=target[0]-s.x, dz=target[2]-s.z;
    const off=Math.abs(marker.x)>.89||marker.z>1||marker.y>1.0||marker.y< -1;
    if(off){
      const right=dx*Math.cos(yaw)+dz*Math.sin(yaw);
      return [right>=0?94:6,49,right>=0?45:-135];
    }
    return [50*(1+marker.x),clamp(50*(1-marker.y),17,81),null];
  }
  return {draw,title};
}
