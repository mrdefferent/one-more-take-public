import {createWorld,stillPath} from './world.js';
import {Sound} from './sound.js';

const $=id=>document.getElementById(id);
const canvas=$('view'), audio=new Sound(), keys=new Set();
const saveKey='take-s1',muteKey='take-quiet';
const get=k=>{try{return localStorage.getItem(k)}catch{return null}};
function put(k,v){try{localStorage.setItem(k,v)}catch{}}
const clamp=(v,min,max)=>Math.max(min,Math.min(max,v));
let sensitivity=clamp(Number(get('take-sensitivity'))||100,25,250);
let mute=get(muteKey)==='1',mode='title',core,world,stored=Number(get(saveKey))||0;
let lineIndex,lines,callback,options=[],back,code='',codeErrors=0,lastStep=0;
let focus=0,lastTime=0,lastTalk=0,gesture;
let started=0,toastUntil=0,stepLen=0,paused=false;
let promptText='',inMovie=false,clickDelay=0;
const state={
  x:0,z:4.2,yaw:-.17,pitch:.01,t:0,dt:0,elapsed:0,bob:0,speed:0,light:false,
  phase:0,answer:0,photo:false,cut:null,speaking:false,rewinding:false,ghostPos:{x:3.75,y:0,z:-6.15}
};
const s=state;
function setMute(){
  audio.setMuted(mute||paused);
  $('sound').querySelector('use').setAttribute('href',mute?'#sound-off':'#sound-on');
  $('sound').title=mute?'Включить звук (M)':'Выключить звук (M)';
  put(muteKey,mute?'1':'0');
}
function fx(name){audio.effect(name)}
function toast(text,seconds=3){
  $('toast').hidden=false;$('toast').textContent=text;toastUntil=s.t+seconds;
}
function flash(duration=420,color='#fff3de',alpha=.7){
  if(matchMedia('(prefers-reduced-motion: reduce)').matches)alpha*=.15;
  $('flash').animate([{background:color,opacity:alpha},{background:color,opacity:0}],{duration,easing:'ease-out'});
}
function unlock(){if(document.pointerLockElement===canvas)document.exitPointerLock?.()}
function lock(){
  if(mode==='walk'&&!document.pointerLockElement){
    try{canvas.requestPointerLock?.()?.catch(()=>{});}catch{}
  }
}
function resetInput(){
  keys.clear();gesture=null;
}
function setMode(next){
  mode=next;
  $('game').classList.toggle('home',next==='title');
  $('title').hidden=next!=='title';
  $('hud').hidden=next!=='walk';$('talk').hidden=next!=='talk';
  $('modal').hidden=next!=='panel';$('toast').hidden=true;$('sceneCaption').hidden=true;
  $('inventory').hidden=next!=='walk'||!s.phase;
  $('light').hidden=next!=='walk';$('pauseGame').hidden=next!=='walk';
  $('tools').hidden=['talk','movie','rewind','scare','panel'].includes(next);
  if(next!=='walk'){resetInput();unlock();}
  $('prompt').hidden=true;$('mark').hidden=true;
  s.cut=null;s.elapsed=0;
}
const objective=[
  'Подойди к Алисе у кассы','Открой дверь в зал № 3','Найди плёнку на месте 8 в последнем ряду',
  'Вставь плёнку в проектор у входа','Смотри на экран','Обернись к двери зала',
  'Вернись к проектору и перемотай плёнку','Поговори с Алисой ещё раз','Открой выход напротив кассы','Попроси у Алисы ещё один билет'
];
function showGoal(){
  $('tag').textContent=(s.phase>=7?'Дубль II':'Дубль I')+'  /  '+(s.z< -5?'Зал № 3':'Фойе');
  $('task').textContent=objective[s.phase]||'';
}
function sync(save=true){
  const n=core.status();s.phase=n&15;s.photo=!!(n&64);s.answer=(n>>4)&3;
  s.x=core.pos_x();s.z=core.pos_z();
  if(save){
    // Continue from the last meaningful event. Replay the cut if interrupted.
    stored=s.phase>9?0:s.phase===5?(n&~15)|4:n;
    put(saveKey,String(stored));
  }
  showGoal();
}
function advance(id,value=0){
  if(!core.action(id,value))return false;
  sync();return true;
}
function walk(grab=true){
  setMode('walk');showGoal();s.speaking=false;focus=core.tick(0,0,0,s.yaw);
  if(grab)lock();
  if(s.phase!==5)audio.setTension(s.phase===6?.64:s.phase>=7?.37:s.phase>=2?.16:0);
}
function home(){
  paused=false;setMute();setMode('title');
  $('new').hidden=!stored;$('startText').textContent=stored?'Продолжить':'Начать игру';
  $('start').disabled=$('how').disabled=false;
  audio.setMuted(true);
}
function begin(save){
  paused=false;audio.start();setMute();fx('stop');fx('chime');resetInput();
  core.load(save);sync();s.light=false;$('light').classList.remove('on');
  s.yaw=s.phase===6?-1.95:s.phase===9?0:s.phase===8?Math.PI:s.phase===1?.5:s.phase>=2?0:-.19;
  s.pitch=0;s.bob=0;stepLen=0;s.rewinding=false;started=s.t;codeErrors=0;
  if(s.phase===4){project();return}
  if(s.phase===3)s.yaw=-2.15;
  if(s.phase===6)fx('start');
  walk();
  $('help').textContent='WASD   Идти      ·      Мышь   Осмотр      ·      E   Действие      ·      F   Фонарик      ·      Esc   Пауза';
  flash(750,'#0a0807',1);
  if(!save)toast('22:47   ·   Дождь барабанит по стеклу. Смена почти закончилась.',4.4);
}
function button(label,fn,style='action',parent=$('paper')){
  const e=document.createElement('button');e.className=style;e.textContent=label;
  e.onclick=event=>{event.stopPropagation();fx('choice');fn()};parent.append(e);return e;
}
function panel(head,title,body,close=walk){
  setMode('panel');options=[];back=close;
  $('paper').innerHTML='<small class="micro">'+head+'</small><h2>'+title+'</h2>'+body;
  $('modal').scrollTop=0;
}
function pop(label,fn,style){options.push(fn);return button(label,fn,style)}
function controls(fromHome){
  const leave=fromHome?home:pause;
  panel('Кинотеатр «Октябрь»','Управление',
    '<dl><dt>W A S D</dt><dd>Идти</dd><dt>Мышь или стрелки</dt><dd>Осмотреться</dd><dt>E / ЛКМ</dt><dd>Действие</dd><dt>1 или 2</dt><dd>Выбрать ответ</dd><dt>F / I</dt><dd>Фонарик / билет</dd><dt>Esc или P</dt><dd>Пауза</dd><dt>M / F11</dt><dd>Звук / на весь экран</dd></dl>'+
    '<label id="sensitivityLabel" for="sensitivity">Чувствительность мыши <output id="sensValue"></output></label>'+
    '<input id="sensitivity" type="range" min="25" max="250" step="5">'+
    '<p>Следуй за золотым ромбом. Если курсор свободен, зажми левую кнопку и веди мышью для обзора.</p>',leave);
  const slider=$('sensitivity');
  slider.value=sensitivity;
  $('sensValue').textContent=sensitivity+' %';
  slider.oninput=()=>{
    sensitivity=slider.valueAsNumber;
    $('sensValue').textContent=sensitivity+' %';
    put('take-sensitivity',String(sensitivity));
  };
  pop('Назад',leave);
}
function resume(){paused=false;setMute();walk()}
function pause(){
  paused=true;setMute();
  panel('Последний сеанс','Пауза','<p>'+objective[s.phase]+'</p>',resume);
  pop('Вернуться в игру',resume);
  pop('Управление',()=>controls(false));
  pop('В главное меню',home,'plain');
}
function restartPrompt(){
  panel('Новая игра','Начать сначала?','<p>Текущий дубль и воспоминания Алисы будут сброшены.</p>',home);
  pop('Начать заново',()=>begin(0));pop('Отмена',home);
}
function dialog(script,done,portrait=true){
  setMode('talk');s.cut=portrait?'alice':null;lines=script;lineIndex=0;callback=done;
  showLine();
}
function showLine(){
  const row=lines[lineIndex];
  if(!row){s.speaking=false;callback();return}
  let [who,sentence,choices]=row;
  s.speaking=who==='Алиса';lastTalk=s.t;clickDelay=performance.now()+130;
  $('speaker').textContent=who;$('line').textContent=sentence;
  $('replies').replaceChildren();$('more').hidden=!!choices;options=[];
  if(choices)choices.forEach(([label,fn],i)=>{
    const b=button('',fn,'', $('replies'));const k=document.createElement('kbd');k.textContent=i+1;
    b.append(k,document.createTextNode(label));options.push(fn);
  });
}
function nextLine(){
  if(mode!=='talk'||options.length||performance.now()<clickDelay)return;
  lineIndex++;showLine();
}
$('talk').onclick=nextLine;
function greet(){
  const pick=answer=>{
    advance(1,answer);fx('ticket');
    dialog([
      ['Максим',answer===1?'А рядом кто?':'Я вообще-то на работе.'],
      ['Алиса',answer===1?'Если ты наконец возьмёшь билет, то я.':'Вот и отлично. По работе посидишь рядом со мной.'],
      ['Алиса','Слушай, я на твоём месте в зале оставила кое-что. Принеси, пока я считаю кассу.'],
      ['Алиса','И если захочешь снимок на память, будка слева ещё работает. Я починила. Ударом ноги.']
    ],()=>ticket());
  };
  dialog([
    ['Алиса','Макс, я тебе место оставила.'],
    ['Максим','На что? Последний сеанс закончился полчаса назад.'],
    ['Алиса','На первый сеанс после последнего. Шестой ряд, восьмое место.',[
      ['А рядом кто?',()=>pick(1)],['Я вообще-то на работе.',()=>pick(2)]
    ]]
  ],walk);
}
const stub='<div class="ticket"><span><small>Зал</small>3</span><span><small>Ряд</small>6</span><span><small>Место</small>8</span></div>';
function ticket(){
  panel('Кинотеатр «Октябрь»   /   22:47','Контрольный билет',stub+
    (s.photo?'<p>В кармане остался наш снимок.</p>':'')+
    (s.phase>=7?'<p>На обороте моим почерком выведено «НЕ НАЧИНАЙ СНАЧАЛА».</p>':'<p>На обороте штамп киномеханика. Три цифры, слева направо.</p>'));
  pop('Убрать билет',walk);
  if(s.photo)pop('Рассмотреть фотографию',()=>photo(false),'plain');
}
function photo(first=true){
  if(first){fx('photo');advance(11);flash()}
  panel('Фотобудка   /   16.10.98','Снимок на двоих',
    '<img id="exposure" src="'+stillPath+'" alt="Алиса протягивает Максиму билет"><p>Камера направлена на табурет. Откуда здесь снимок нас у кассы?</p>');
  pop('Спрятать в карман',walk);
}
function pickup(){
  advance(3);fx('ticket');
  panel('Ряд 6   /   Место 8','Жестяная коробка','<p>Внутри катушка плёнки. Под крышкой лежит записка.</p><p>«Макс, если ты опять всё забыл, посмотри до конца. А.»</p>');
  pop('Взять плёнку',()=>{walk();toast('Проектор стоит на тележке у входа.',3.5)});
}
function keypad(){
  code='';
  panel('Проектор   /   Замок крышки','Введи три цифры','<div id="code"></div><div id="keys"></div><div id="err"></div>');
  for(const k of '123456789←0✓')button(k,()=>digit(k),'',$('keys'));
  displayCode();
  pop('Свериться с билетом',()=>{$('err').innerHTML='Зал 3 &nbsp; · &nbsp; Ряд 6 &nbsp; · &nbsp; Место 8'});
  pop('Отойти',walk,'plain');
}
function displayCode(){$('code').textContent=code.padEnd(3,'_')}
function digit(k){
  if(mode!=='panel'||!$('code'))return;
  if(k==='←')code=code.slice(0,-1);
  else if(k==='✓'){
    if(code.length<3){$('err').textContent='Нужно три цифры.';return}
    if(advance(4,+code)){project();return}
    code='';codeErrors++;fx('knock');
    $('err').textContent=codeErrors>1?'На билете — 3, 6, 8.':'Не подходит. Зал, ряд, место…';
  }else if(code.length<3)code+=k;
  displayCode();
}
function project(){
  fx('projector');setMode('movie');s.cut='screen';audio.setTension(.44);s.pitch=0;
  s.light=false;$('light').classList.remove('on');inMovie=false;
}
function turn(){
  advance(5);s.yaw=0;s.pitch=.05;walk(false);fx('knock');audio.setTension(.88);
  s.ghostPos={x:3.75,y:0,z:-5.95};toast('За спиной скрипнуло кресло…',2.2);
}
function witness(){
  setMode('scare');s.cut='ghost';fx('shock');audio.setTension(1);
}
function stopScreen(){
  advance(6);s.yaw=Math.PI-.5;s.pitch=.06;flash(650,'#070608',1);
  dialog([
    ['Знакомый голос','Ну что, придумал ответ получше?'],
    ['Максим','Это… мой голос.'],
    ['Алиса  ·  из динамика','Макс, слышишь? На проекторе есть рычаг. Потяни на себя!']
  ],()=>walk(),false);
}
function rewind(){
  setMode('rewind');s.rewinding=true;audio.setTension(.9);fx('rewind');
  $('game').classList.add('burn');
}
function secondTake(){
  s.rewinding=false;$('game').classList.remove('burn');advance(7);s.yaw=0;s.pitch=0;
  flash(570);walk(false);fx('heartbeat');toast('22:47   ·   В руке всё тот же билет.',3.3);
}
function remember(){
  const remembered=s.answer===1?'«А рядом кто?» Помнишь, что я ответила?':'«Я вообще-то на работе». Ты даже очки поправил точно так же.';
  function choose(go){
    advance(8,go?1:2);
    if(go){
      const rows=[['Максим','Пойдём домой. Я тебя провожу.'],['Алиса','У меня есть одно условие. Если я сейчас что-то ляпну… позволь мне самой извиниться. Ладно?']];
      if(s.photo)rows.push(['Максим','У меня наша фотография осталась.'],['Алиса','Сохрани. Завтра покажешь мне, если я тоже начну забывать.']);
      rows.push(['Алиса','А теперь пошли, пока я не расплакалась.']);
      dialog(rows,()=>{walk();toast('Выход за спиной, напротив кассы.')});
    }else{
      dialog([['Максим','Давай ещё раз. Я знаю, что сказать.'],['Алиса','Я уже сорок семь раз слышала, как ты это говоришь.'],
      ['Алиса','Держи. Последний. Если возьмёшь, мы опять всё начнём сначала.',[
      ['Взять билет',repeat],['Убрать руку и отойти',walk]]]],walk);
    }
  }
  dialog([
    ['Алиса','Макс, я тебе место оставила.'],
    ['Максим','Я уже…'],
    ['Алиса',remembered],
    ['Максим','Откуда ты знаешь?'],
    ['Алиса','Я каждый раз надеюсь, что ты останешься со мной до утра. А ты всё пытаешься получше начать вечер.',[
      ['Пойдём домой. Я тебя провожу.',()=>choose(true)],
      ['Давай ещё раз. Я знаю, что сказать.',()=>choose(false)]]]
  ],walk);
}
function repeat(){advance(10);fx('rewind');finish()}
function finish(){
  const i=s.phase-10;
  fx('stop');fx('end');audio.setTension(i===2?.85:0);
  flash(750,'#090609',1);
  const ends=[
   ['До завтра','Под одним зонтом вы добираетесь до её подъезда. Алиса берёт тебя за руку. Часы на остановке впервые показывают 22:48.'],
   ['На память','У подъезда Алиса подписывает снимок. «Наш первый дождь». Утром на обороте оказывается вторая строчка твоим почерком. «И наше первое завтра».'],
   ['Последний билет','Касса снова открыта. Улыбка Алисы застыла. «Макс, я тебе место оставила». В зале кто-то медленно аплодирует.']
  ];
  panel('Конец пролога   /   Финал '+(i+1)+' из 3',ends[i][0],'<p>'+ends[i][1]+'</p>',home);
  pop('Сыграть ещё раз',()=>begin(0));pop('Главное меню',home,'plain');
}
const labels=()=>['',s.phase===9?'Взять последний билет':'Поговорить с Алисой','Открыть зал № 3','Осмотреть место 8',
  s.phase===6?'Перемотать плёнку':s.phase===3?'Установить плёнку':'Осмотреть проектор',
  s.photo?'Посмотреть снимок':'Фотобудка',s.phase===8?'Уйти вместе':'Выйти на улицу'];
function interact(){
  if(mode!=='walk')return;
  if(s.phase===5){s.yaw=Math.PI;return}
  switch(focus){
    case 1:
      if(s.phase===0)return greet();
      if(s.phase===7)return remember();
      if(s.phase===9)return dialog([['Алиса','Макс… Ты точно этого хочешь?',[
        ['Взять билет',repeat],['Отойти',walk]]]],walk);
      return dialog([['Алиса',s.phase===8?'Только не забудь зонт.':s.phase===3?'Досмотри до конца, ладно?':'Зал справа. Шестой ряд, восьмое место. Я тут подожду.']],walk);
    case 2:
      if(advance(2)){fx('door');walk();toast('Первое кресло у прохода справа.',3)}
      else toast(s.phase>=7?'За дверью кто-то задержал дыхание.':'Закрыто. Сначала загляну в кассу.');
      break;
    case 3:return pickup();
    case 4:
      if(s.phase===3)return keypad();
      if(s.phase===6)return rewind();
      toast('Нужна катушка. Алиса говорила про восьмое место.');break;
    case 5:
      if(s.photo||s.phase>=1&&s.phase<=3)return photo(!s.photo);
      toast(s.phase===0?'Сначала поздороваюсь с Алисой.':'Из щели для фотографий торчит чёрная плёнка.');break;
    case 6:if(advance(9))finish();else toast('Сначала нужно вернуться к Алисе.');break;
    default:toast(objective[s.phase],1.7);
  }
}
function toggleLamp(){s.light=!s.light;$('light').classList.toggle('on',s.light);fx('light')}
function readInput(e){
  const k=e.code;
  if(e.ctrlKey||e.metaKey||e.altKey)return;
  if(k==='F11'&&document.fullscreenEnabled){e.preventDefault();if(!e.repeat)$('full').click();return}
  if(e.target.id==='sensitivity'&&k.startsWith('Arrow'))return;
  if((k==='Enter'||k==='Space')&&e.target.matches('button:focus-visible')&&mode!=='walk')return;
  if(['Space','ArrowUp','ArrowLeft','ArrowRight','ArrowDown','Enter','KeyE'].includes(k))e.preventDefault();
  if(e.repeat)return;
  if(k==='KeyM'){$('sound').click();return}
  if(mode==='title'){if(k==='Enter'||k==='Space')$('start').click();return}
  if(mode==='panel'&&$('code')&&k!=='Escape'){
    if(/^\d$/.test(e.key))digit(e.key);
    if(k==='Backspace')digit('←');
    if(k==='Enter'||k==='NumpadEnter')digit('✓');return;
  }
  if(mode==='walk'){
    keys.add(k);
    if(k==='KeyF')toggleLamp();
    if(k==='KeyI'&&s.phase)ticket();
    if(k==='Escape'||k==='KeyP')pause();
    if(['KeyE','Enter','Space'].includes(k))interact();
  }else if(mode==='talk'||mode==='panel'){
    if(k==='Escape'&&mode==='panel')back();
    else if(k==='KeyI'&&mode==='panel'&&$('paper').querySelector('.ticket'))back();
    else if(k==='Digit1'||k==='Digit2'||k==='Digit3')options[+k.slice(-1)-1]?.();
    else if(['Enter','Space','KeyE'].includes(k)){
      if(mode==='talk')nextLine();
      else if(document.activeElement?.matches('#paper button'))document.activeElement.click();
      else options[0]?.();
    }
  }
}
addEventListener('keydown',readInput);addEventListener('keyup',e=>keys.delete(e.code));
addEventListener('blur',resetInput);
document.addEventListener('visibilitychange',()=>{resetInput(); if(document.hidden&&mode==='walk')pause()});
$('how').onclick=()=>controls(true);$('start').onclick=()=>begin(stored);$('new').onclick=restartPrompt;
$('pauseGame').onclick=pause;$('inventory').onclick=ticket;$('light').onclick=toggleLamp;
$('sound').onclick=()=>{mute=!mute;if(!mute)audio.start();setMute()};
$('full').hidden=!document.fullscreenEnabled;
$('full').onclick=async()=>{try{if(document.fullscreenElement)await document.exitFullscreen();else await $('game').requestFullscreen()}catch{}};
$('prompt').onclick=interact;
document.addEventListener('pointerlockchange',()=>{
  const locked=document.pointerLockElement===canvas;
  const wasLocked=$('game').classList.contains('locked');
  $('game').classList.toggle('locked',locked);
  if(wasLocked&&!locked&&mode==='walk')pause();
});
function look(dx,dy,scale){scale*=sensitivity/100;s.yaw+=dx*scale;s.pitch=clamp(s.pitch-dy*scale,-1.13,1.06)}
document.addEventListener('mousemove',e=>{
  if(mode==='walk'&&document.pointerLockElement===canvas)look(e.movementX,e.movementY,.0027);
});
canvas.onpointerdown=e=>{
  if(mode!=='walk')return;
  if(document.pointerLockElement===canvas){if(e.button===0)interact();return}
  gesture={x:e.clientX,y:e.clientY,id:e.pointerId,total:0};
  canvas.setPointerCapture(e.pointerId);
};
canvas.onpointermove=e=>{
  if(gesture?.id!==e.pointerId||mode!=='walk')return;
  const dx=e.clientX-gesture.x,dy=e.clientY-gesture.y;
  gesture.x=e.clientX;gesture.y=e.clientY;gesture.total+=Math.abs(dx)+Math.abs(dy);
  look(dx,dy,.004);
};
canvas.onpointerup=e=>{
  if(gesture?.id!==e.pointerId||mode!=='walk')return;
  if(gesture.total<9){
    if(focus||s.phase===5)interact();
    else lock();
  }
  gesture=null;
};
canvas.onpointercancel=()=>gesture=null;
function move(dt){
  const held=k=>Number(keys.has(k));
  s.yaw+=(held('ArrowRight')-held('ArrowLeft'))*dt*2.02;
  s.pitch=clamp(s.pitch+(held('ArrowUp')-held('ArrowDown'))*dt*1.55,-1.13,1.06);
  if((held('ArrowLeft')||held('ArrowRight'))&&Math.abs(s.pitch)>.12&&!held('ArrowUp')&&!held('ArrowDown'))s.pitch*=Math.exp(-dt*1.6);
  const canMove=s.phase!==5;
  focus=core.tick(dt,canMove?held('KeyD')-held('KeyA'):0,canMove?held('KeyW')-held('KeyS'):0,s.yaw);
  const x=core.pos_x(),z=core.pos_z(),dist=Math.hypot(x-s.x,z-s.z);
  s.speed+=(Number(dist>0.0005)-s.speed)*Math.min(1,dt*10);
  if((s.z< -5)!==(z< -5)){s.z=z;showGoal()}
  s.x=x;s.z=z;s.bob+=dist*5.8;stepLen+=dist;
  if(stepLen>.94){fx('step');stepLen=0}
  if(s.phase===5){
    if(Math.cos(s.yaw)<-.74||s.elapsed>10){witness();return}
    if(s.elapsed>lastStep+.94){fx('heartbeat');lastStep=s.elapsed}
    if(s.elapsed>3.5){$('toast').textContent='Обернись  ·  Нажми E';$('toast').hidden=false}
    focus=0;
  }else lastStep=0;
  if(focus){
    const label=labels()[focus];
    if(label!==promptText){$('prompt').innerHTML='<kbd>E</kbd>'+label;promptText=label}
  }
  $('prompt').hidden=!focus;
  $('help').style.opacity=s.t-started<12?'1':'0';
}
function frame(now){
  const real=(now-lastTime)*.001;const dt=clamp(real,0,.12);lastTime=now;
  requestAnimationFrame(frame);
  if(mode==='title'||document.hidden||!world||paused)return;
  s.dt=dt;s.elapsed+=Math.min(real,.35);s.t+=Math.min(real,.35);
  if(s.t>=toastUntil)$('toast').hidden=true;
  if(mode==='walk')move(dt);
  if(mode==='talk'&&s.t-lastTalk>Math.min(4,$('line').textContent.length*.05))s.speaking=false;
  if(mode==='movie'){
    const t=s.elapsed;
    if(t>5.32&&!inMovie){inMovie=true;fx('heartbeat');audio.setTension(.82)}
    const subtitle=t>2.7&&t<5?'Я же только что взял у неё этот билет…':t>6&&t<8.8?'Стой. А кто там за нами?':'';
    $('sceneCaption').textContent=subtitle;$('sceneCaption').hidden=!subtitle;
    if(t>10){turn()}
  }
  if(mode==='scare'){
    s.ghostPos.z=-5.95-Math.pow(Math.min(1,s.elapsed/1.55),3)*1.05;
    if(s.elapsed>1.7)stopScreen();
  }
  if(mode==='rewind'){
    $('sceneCaption').hidden=false;
    $('sceneCaption').textContent='◀◀   22:47:'+String(Math.max(0,59-Math.floor(27*s.elapsed))).padStart(2,'0');
    if(s.elapsed>2.22)secondTake();
  }
  audio.setRoom(s.z< -5);
  const m=world.draw(s);
  const mark=$('mark');
  if(m&&mode==='walk'&&(!focus||focus!==[1,2,3,4,0,0,4,1,6,1][s.phase])){
    mark.hidden=false;mark.style.left=m[0]+'%';mark.style.top=m[1]+'%';
    mark.classList.toggle('off',m[2]!=null);
    mark.style.transform='translate(-50%,-50%) rotate('+(m[2]??45)+'deg)';
  }else mark.hidden=true;
}
async function init(){
  setMute();
  const grain=document.createElement('canvas');grain.width=grain.height=150;
  const g=grain.getContext('2d'),n=g.createImageData(150,150);
  for(let i=0;i<n.data.length;i+=4){n.data[i]=n.data[i+1]=n.data[i+2]=Math.random()*115;n.data[i+3]=180}
  g.putImageData(n,0,0);$('grain').style.backgroundImage='url('+grain.toDataURL()+')';
  const data=globalThis.ONE_MORE_WASM?Uint8Array.from(atob(globalThis.ONE_MORE_WASM),c=>c.charCodeAt(0)):await (await fetch('engine.wasm')).arrayBuffer();
  core=(await WebAssembly.instantiate(data,{})).instance.exports;
  core.load(stored);stored=core.status();
  world=createWorld(canvas,core);
  world.draw(s);home();requestAnimationFrame(frame);
}
init().catch(e=>{
  console.error(e);$('startText').textContent='Ошибка запуска';
  $('chapter').textContent='Для игры нужен браузер с WebGL 2 и WebAssembly.';
});
