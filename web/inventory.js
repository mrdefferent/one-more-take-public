// Story flags are the single source of truth for carried items.
export function inventory(use) {
  const panel=document.getElementById('bag'), list=document.getElementById('items');
  const label=document.getElementById('itemName');
  const objects=[
    ['Билет','stub'],['Фотография','photo'],['Плёнка','film'],['Фонарик','torch']
  ];
  const slots=objects.map(([name,icon],i)=>{
    const el=document.createElement('button');
    el.innerHTML='<small>'+(i+1)+'</small><svg><use href="#'+icon+'"/></svg>';
    el.onclick=()=>{index=i;render();inspect()};
    list.append(el);
    return el;
  });
  let index=0,filled=[],pinned=false,until=0;
  function render(){
    slots.forEach((el,i)=>{
      el.classList.toggle('empty',!filled[i]);
      el.setAttribute('aria-label',filled[i]?objects[i][0]:'Пусто');
      el.setAttribute('aria-pressed',i===index);
    });
    label.textContent=filled[index]?objects[index][0]+'   ·   ПКМ  '+(index===3?'Вкл / выкл':'Осмотреть'):'Пустой слот';
  }
  function inspect(){
    if(panel.hidden)return;
    if(filled[index])use(index);
  }
  return {
    get index(){return index},
    get visible(){return !panel.hidden},
    inspect,
    reset(slot){pinned=false;until=0;index=Number.isInteger(slot)&&slot>=0&&slot<4?slot:0;panel.hidden=true},
    sync(s){
      filled=[s.phase>0,s.photo,s.phase===3,true];
      render();
    },
    toggle(){pinned=panel.hidden;until=0;panel.hidden=!pinned;render()},
    cycle(delta,t){
      index=(index+Math.sign(delta)+4)%4;
      until=t+3;panel.hidden=false;render();
    },
    tick(t){if(!pinned&&t>=until)panel.hidden=true}
  };
}
