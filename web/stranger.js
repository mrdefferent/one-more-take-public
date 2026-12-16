import * as T from './three.js';

// A second projectionist, reduced almost to a silhouette. The two moving
// highlights on his glasses are the brightest part of the figure.
export function createStranger(){
  const model=new T.Group(), head=new T.Group(), arms=[new T.Group(),new T.Group()];
  model.name='Первый зритель';
  model.add(head,...arms); head.position.set(0,2.075,.09);
  const v=(...a)=>new T.Vector3(...a);
  const black=new T.MeshBasicMaterial({vertexColors:true,side:T.DoubleSide});
  // Batch all the different shades into one mesh per joint.
  const batches=new Map();
  function piece(parent,geometry,color,at,angle,scale){
    if(!batches.has(parent))batches.set(parent,{p:[],c:[]});
    const {p,c}=batches.get(parent);
    const rgb=new T.Color(color);
    const mat=new T.Matrix4().compose(v(...at),angle||new T.Quaternion(),scale||v(1,1,1));
    const data=geometry.applyMatrix4(mat).attributes.position;
    for(const i of geometry.index.array){
      p.push(data.getX(i),data.getY(i),data.getZ(i));
      c.push(rgb.r,rgb.g,rgb.b);
    }
    geometry.dispose();
  }
  function link(group,color,a,b,r,s=r){
    const d=v(...b).sub(v(...a));
    const g=new T.CylinderGeometry(s,r,d.length(),7);
    const center=v(...a).addScaledVector(d,.5);
    piece(group,g,color,center.toArray(),new T.Quaternion().setFromUnitVectors(v(0,1,0),d.normalize()));
  }
  const shirt=0x100f12, shadow=0x060509, deep=0x020204;
  const ball=(group,c,at,rx,ry,rz)=>piece(group,new T.SphereGeometry(1,12,9),c,at,null,v(rx,ry,rz));
  // Narrow shoulders pulled forward, long legs and loose flannel.
  link(model,shadow,[0,1.79,0],[0,2.04,.096],.081,.067);
  ball(model,shirt,[0,1.783,.01],.266,.102,.134);
  link(model,shadow,[0,1.06,0],[0,1.84,.02],.148,.135);
  for(const [k,d] of [-1,1].entries()){
    const p=(x,y,z)=>[d*x,y,z];
    link(model,shadow,p(.086,1.186,0),p(.104,.627,.028),.092,.074);
    link(model,shadow,p(.104,.63,.028),p(.132,.074,0),.075,.054);
    ball(model,deep,p(.134,.06,.05),.076,.065,.158);
    link(model,shirt,p(.098,1.105,.008),p(.14,1.81,.027),.11,.12);
    for(let i=0;i<15;i++){
      const y=1.12+i*.046;
      const x=.098+(y-1.1)*.06;
      const c=i%3===0?0x19171c:0x100e12;
      link(model,c,p(x,y,.009+(y-1.12)*.027),p(x,y+.011,.009+(y-1.12)*.027),.112+i*.0008);
    }
    link(model,shadow,p(.052,1.103,.12),p(.095,1.83,.146),.019);
    link(model,0x201c1e,p(.127,1.113,.114),p(.176,1.8,.14),.0075);
    link(model,0x19171b,p(.093,1.9,.08),p(.15,1.725,.17),.054,.002);
    const arm=arms[k];arm.position.set(d*.227,1.78,.009);
    ball(arm,shirt,[0,0,0],.092,.087,.111);
    link(arm,shirt,[0,0,0],p(.059,-.46,-.038),.094,.067);
    link(arm,shadow,p(.059,-.46,-.038),p(.071,-.858,.033),.07,.042);
    link(arm,0x141115,p(.07,-.805,.026),p(.074,-.879,.04),.047);
    ball(arm,shadow,p(.077,-.924,.04),.04,.095,.053);
    for(let j=0;j<4;j++){
      link(arm,shadow,p(.08,-.97,-.002+.026*j),p(.048,-1.073-.034*Math.sin(j),.017+.026*j),.013,.008);
    }
    link(arm,shadow,p(.067,-.91,.078),p(.033,-1.011,.114),.018,.009);
  }
  ball(head,deep,[0,.007,0],.105,.153,.112);
  ball(head,shadow,[0,.059,-.027],.134,.111,.141);
  for(let i=0;i<18;i++){
    const a=i*Math.PI/9;
    const c=Math.cos(a),s=Math.sin(a);
    const z=c>0?.123:.156;
    const start=[.041*s,.145,.042*c-.016];
    const mid=[.097*s+.028,.108+.021*Math.sin(3*a),.09*c];
    const tip=[.151*s-.009,.027+.044*Math.cos(a*5)+.049*(c-1),z*c];
    const col=[0x0d0b11,0x110f14,0x09080d][i%3];
    link(head,col,start,mid,.03,.042);
    link(head,col,mid,tip,.043,.001);
  }
  for(const d of [-1,1]){
    piece(head,new T.TorusGeometry(.04,.00165,4,20),0x85746a,[.048*d,-.015,.113],
      new T.Quaternion().setFromEuler(new T.Euler(0,d*.27,.042*d)),v(1,.55,1));
    link(head,0x57483e,[d*.084,-.011,.102],[d*.108,-.002,.002],.0016);
    link(head,0x594443,[0,-.087,.094],[d*.031,-.079,.086],.0023,.0006);
  }
  link(head,0x847265,[-.012,-.012,.123],[.012,-.012,.123],.0014);
  for(const [parent,{p,c}] of batches){
    const g=new T.BufferGeometry();
    g.setAttribute('position',new T.Float32BufferAttribute(p,3));
    g.setAttribute('color',new T.Float32BufferAttribute(c,3));
    parent.add(new T.Mesh(g,black));
  }
  const shine=new T.MeshBasicMaterial({color:0xc1ccc6});
  const gleams=[-1,1].map(d=>{
    const m=new T.Mesh(new T.SphereGeometry(.0035,6,4),shine);
    m.position.set(d*.047,.007,.115);head.add(m);return m;
  });
  function update(t){
    const slow=Math.sin(t*.72);
    head.rotation.set(.075+.037*slow,.06*Math.sin(.53*t),-.105+.06*Math.sin(.82*t),'YXZ');
    head.position.y=2.075+.004*slow;
    for(const [i,arm] of arms.entries()){
      arm.rotation.x=.033*Math.cos(t*1.18+i*.71);
      arm.rotation.z=.023*slow;
      gleams[i].scale.x=1+5*Math.pow(Math.max(0,Math.sin(t*1.64+i*.14)),24);
    }
  }
  update(0);
  return {model,update};
}
