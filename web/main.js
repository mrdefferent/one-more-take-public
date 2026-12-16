import {inventory} from './inventory.js';
import {createWorld,stillPath} from './world.js';
import {Sound} from './sound.js';

const $=id=>document.getElementById(id);
const canvas=$('view'), audio=new Sound(), keys=new Set();
const saveKey='take-s1',muteKey='take-quiet';
const get=k=>{try{return localStorage.getItem(k)}catch{return null}};
function put(k,v){try{localStorage.setItem(k,v);return true}catch{return false}}
const clamp=(v,min,max)=>Math.max(min,Math.min(max,v));
let sensitivity=clamp(Number(get('take-sensitivity'))||100,25,250);
let inMenu=true,pauseState=null,mode='title',core,world,stored=Number(get(saveKey))||0;
let lineIndex,lines,callback,options=[],back,code='',codeErrors=0,lastStep=0;
let focus=0,lastTime=0,gesture;
let started=0,toastUntil=0,stepLen=0,paused=false;
let promptText='',inMovie=false,clickDelay=0;
const state={
  x:0,z:4.2,yaw:-.17,pitch:.01,t:0,dt:0,elapsed:0,bob:0,speed:0,light:false,
  phase:0,answer:0,photo:false,cut:null,speaking:false,rewinding:false,ghostPos:{x:3.75,y:0,z:-6.15}
};
const s=state;
const bag=inventory(inspect);
for(const id of Object.keys(audio.volumes)){
  const value=get('take-'+id);
  if(value!==null&&Number.isFinite(+value))audio.volumes[id]=clamp(+value/100,0,1);
  else if(id==='master'&&get(muteKey)==='1')audio.volumes.master=0;
}
function startAudio(){
  audio.start();
  if(audio.ctx?.state==='running'){
    document.removeEventListener('pointerdown',startAudio,true);
    document.removeEventListener('keydown',startAudio,true);
  }
}
document.addEventListener('pointerdown',startAudio,true);
document.addEventListener('keydown',startAudio,true);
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
  $('game').classList.toggle('burn',next==='rewind');
  $('title').hidden=next!=='title';
  $('hud').hidden=next!=='walk';$('talk').hidden=next!=='talk';
  $('modal').hidden=next!=='panel';$('toast').hidden=true;$('sceneCaption').hidden=true;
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
  bag.sync(s);showGoal();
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
  inMenu=true;paused=false;pauseState=null;
  s.rewinding=false;$('game').classList.remove('burn');
  setMode('title');audio.title=true;audio.setRoom(true);
  audio.setMuted(false);audio.setTension(.44);audio.rolling=true;audio.mix();
  $('new').hidden=!stored;$('startText').textContent=stored?'Продолжить':'Начать игру';
  for(const id of ['start','load','how'])$(id).disabled=false;
}
function begin(save,record){
  inMenu=false;paused=false;pauseState=null;audio.title=false;audio.start();audio.setMuted(false);
  fx('stop');fx('chime');resetInput();
  $('game').classList.remove('burn');
  core.load(save);
  const restored=record?.exact&&core.restore_position(record.x,record.z);
  sync();
  s.light=!!record?.light;$('light').classList.toggle('on',s.light);
  bag.reset(record?.slot);bag.sync(s);
  s.yaw=s.phase===6?-1.95:s.phase===9?0:s.phase===8?Math.PI:s.phase===1?.5:s.phase>=2?0:-.19;
  s.pitch=0;s.bob=0;stepLen=0;s.rewinding=false;started=s.t;codeErrors=0;
  if(s.phase===4){project();return}
  if(s.phase===3)s.yaw=-2.15;
  if(restored){s.yaw=record.yaw;s.pitch=record.pitch}
  if(s.phase===6)fx('start');
  walk();
  $('help').textContent='WASD   Идти    ·    Мышь   Осмотр    ·    E   Действие    ·    Tab   Инвентарь    ·    F   Фонарик    ·    Esc   Пауза';
  flash(750,'#0a0807',1);
  if(record)toast('Игра загружена');
  else if(!save)toast('22:47   ·   Дождь барабанит по стеклу. Смена почти закончилась.',4.4);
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
function settings(fromHome){
  const leave=fromHome?home:pauseMenu;
  if(!fromHome)audio.setMuted(false);
  panel('Последний сеанс','Настройки','',leave);
  function slider(id,label,value,min,max,apply){
    const row=document.createElement('label');row.className='fader';
    row.innerHTML=label+'<output>'+value+' %</output><input type="range" id="'+id+'" min="'+min+'" max="'+max+'" value="'+value+'">';
    const input=row.querySelector('input');input.setAttribute('aria-label',label);
    input.oninput=()=>{
      const n=input.valueAsNumber;
      row.querySelector('output').textContent=n+' %';put('take-'+id,String(n));apply(n);
    };
    $('paper').append(row);return input;
  }
  slider('sensitivity','Чувствительность мыши',sensitivity,25,250,n=>sensitivity=n);
  for(const [id,label] of [['master','Общая громкость'],['score','Музыка'],['fx','Эффекты'],['voice','Голоса']]){
    const input=slider(id,label,Math.round(audio.volumes[id]*100),0,100,n=>{
      audio.volumes[id]=n/100;audio.mix();
    });
    input.onchange=()=>{
      if(id==='voice')audio.blip('Алиса','а',1,'warm');
      if(id==='fx')fx('choice');
    };
  }
  pop('Управление',()=>controls(fromHome));
  pop('Назад',leave,'plain');
}
function controls(fromHome){
  const leave=()=>settings(fromHome);
  panel('Настройки','Управление',
    '<dl><dt>W A S D</dt><dd>Идти</dd><dt>Мышь</dt><dd>Осмотр</dd><dt>E</dt><dd>Действие</dd><dt>ЛКМ</dt><dd>Выбрать реплику</dd><dt>Tab</dt><dd>Инвентарь</dd><dt>Колёсико</dt><dd>Выбрать слот</dd><dt>ПКМ</dt><dd>Использовать предмет</dd><dt>F</dt><dd>Фонарик</dd><dt>Esc</dt><dd>Пауза</dd></dl>'+
    '<p>Если курсор свободен, зажми левую кнопку и веди мышью для обзора.</p>',leave);
  pop('Назад',leave);
}
function exitGame(){
  if(/Electron\//.test(navigator.userAgent)){window.close();return}
  home();audio.setMuted(true);
  if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});
  panel('Кинотеатр «Октябрь»','Сеанс окончен','<p>Теперь можно закрыть вкладку браузера.</p>',home);
  pop('Вернуться в меню',home);
}
function resume(){
  const prev=pauseState;if(!prev)return;
  paused=false;pauseState=null;audio.setMuted(false);
  setMode(prev.mode);s.cut=prev.cut;s.elapsed=prev.elapsed;
  $('sceneCaption').hidden=prev.captionHidden;
  if(prev.mode==='talk')options=prev.options;
  if(prev.mode==='walk')lock();
}
function pause(){
  if(paused||!['walk','talk','movie','scare','rewind'].includes(mode))return;
  pauseState={mode,cut:s.cut,elapsed:s.elapsed,options,captionHidden:$('sceneCaption').hidden};
  paused=true;audio.setMuted(true);
  pauseMenu();
}
function pauseMenu(){
  audio.setMuted(true);
  panel('Последний сеанс','Пауза','',resume);
  pop('Продолжить',resume);
  pop('Сохранить',()=>slots(true));
  pop('Загрузить',()=>slots(false));
  pop('Настройки',()=>settings(false));
  pop('Выход в главное меню',home,'plain');
  pop('Выход на рабочий стол',exitGame,'plain');
}
function readSlot(index){
  try{
    const v=JSON.parse(get('take-slot-'+index));
    if(!v||!Number.isInteger(v.state)||v.state<0||v.state>127)return null;
    const stage=v.state&15,answer=(v.state>>4)&3;
    if(stage>9||stage===5||(stage===0?v.state!==0:![1,2].includes(answer)))return null;
    if(![v.x,v.z,v.yaw,v.pitch,v.date].every(Number.isFinite))return null;
    return v;
  }catch{return null}
}
function slots(save){
  const leave=paused?pauseMenu:home;
  const exact=pauseState?.mode==='walk'&&s.phase!==5;
  const note=save&&!exact?'<p>В этой сцене сохранится последняя сюжетная точка.</p>':'';
  panel('Кинотеатр «Октябрь»',save?'Сохранить':'Загрузить',note,leave);
  for(let i=1;i<=3;i++){
    const old=readSlot(i);
    const write=()=>{
      const data={state:stored,exact,x:s.x,z:s.z,yaw:s.yaw,pitch:s.pitch,
        light:s.light,slot:bag.index,date:Date.now()};
      if(put('take-slot-'+i,JSON.stringify(data))){
        panel('Слот 0'+i,'Игра сохранена','',pauseMenu);
        pop('Продолжить',resume);pop('К паузе',pauseMenu,'plain');
      }else{
        panel('Слот 0'+i,'Не удалось сохранить','<p>Проверь доступ к локальному хранилищу и свободное место.</p>',leave);
        pop('Назад',leave);
      }
    };
    const select=()=>{
      if(!save){if(old)begin(old.state,old);return}
      if(!old)return write();
      const cancel=()=>slots(true);
      panel('Слот 0'+i,'Заменить сохранение?','<p>Предыдущая запись в этом слоте будет удалена.</p>',cancel);
      pop('Отмена',cancel);pop('Заменить',write);
    };
    const b=pop('',select,'slot action');b.disabled=!save&&!old;
    b.innerHTML='<strong>0'+i+'</strong><span></span>';
    const line=b.lastElementChild;
    line.textContent=old?objective[old.state&15]:'Пусто';
    if(old){
      const detail=document.createElement('small');
      detail.textContent=(old.exact?(old.z< -5?'Зал № 3':'Фойе'):'Сюжетная точка')+'  ·  '+new Date(old.date).toLocaleString('ru-RU');
      line.append(detail);
    }
  }
  pop('Назад',leave,'plain');
}
function inspect(index){
  if(mode!=='walk'||s.phase===5)return;
  if(index===0)ticket();
  if(index===1)photo(false);
  if(index===2){
    if(focus===4)return keypad();
    panel('Инвентарь','Плёнка','<p>На крышке записка. «Макс, если ты опять всё забыл, посмотри до конца. А.»</p>');
    pop('Убрать',walk);
  }
  if(index===3)toggleLamp();
}
function restartPrompt(){
  panel('Новая игра','Начать сначала?','<p>Текущий дубль и воспоминания Алисы будут сброшены.</p>',home);
  pop('Начать заново',()=>begin(0));pop('Отмена',home);
}
function dialog(script,done,portrait=true){
  setMode('talk');s.cut=portrait?'alice':null;lines=script;lineIndex=0;callback=done;
  showLine();
}
let textCursor=null;
function showLine(){
  const row=lines[lineIndex];
  if(!row){s.speaking=false;callback();return}
  const [who,sentence,choices]=row;
  const emotion=sentence.includes('!')?'urgent':
    s.phase>=5||sentence.includes('…')?'afraid':who==='Алиса'?'warm':'calm';
  textCursor={who,sentence,choices,emotion,pos:0,next:0,blip:-1};
  s.speaking=who==='Алиса';clickDelay=performance.now()+110;
  $('speaker').textContent=who;$('line').textContent='';
  $('replies').replaceChildren();$('more').hidden=true;options=[];
  typeLine(0);
}
function typeLine(dt){
  const row=textCursor;if(!row)return;
  row.next-=dt;
  let sounded=false;
  while(row.next<=0&&row.pos<row.sentence.length){
    const ch=row.sentence[row.pos++];
    const voiced=/[а-яё]/i.test(ch);
    if(voiced&&!sounded&&row.pos-row.blip>=2){
      audio.blip(row.who,ch,row.pos,row.emotion,row.pos>row.sentence.length-4);
      row.blip=row.pos;sounded=true;
    }
    row.next+=/[.!?…]/.test(ch)?.175:/[,—]/.test(ch)?.1:row.emotion==='urgent'?.027:row.emotion==='afraid'?.046:.035;
  }
  $('line').textContent=row.sentence.slice(0,row.pos);
  if(row.pos===row.sentence.length)finishLine();
}
function finishLine(){
  const {sentence,choices}=textCursor;textCursor=null;s.speaking=false;
  $('line').textContent=sentence;$('more').hidden=!!choices;
  if(choices)choices.forEach(([label,fn],i)=>{
    const b=button('',fn,'', $('replies'));const k=document.createElement('kbd');k.textContent=i+1;
    b.append(k,document.createTextNode(label));options.push(fn);
  });
}
function nextLine(){
  if(mode!=='talk'||options.length||performance.now()<clickDelay)return;
  if(textCursor){finishLine();return}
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
  if(e.target.type==='range'&&k.startsWith('Arrow'))return;
  if(k==='Tab'&&mode==='walk'){e.preventDefault();if(!e.repeat)bag.toggle();return}
  if(k==='Escape'&&mode!=='panel'&&mode!=='title'){if(!e.repeat)pause();return}
  if((k==='Enter'||k==='Space')&&e.target.matches('button:focus-visible')&&mode!=='walk')return;
  if(['Space','ArrowUp','ArrowLeft','ArrowRight','ArrowDown','Enter','KeyE'].includes(k))e.preventDefault();
  if(e.repeat)return;
  if(mode==='title'){if(k==='Enter'||k==='Space')$('start').click();return}
  if(mode==='panel'&&$('code')&&k!=='Escape'){
    if(/^\d$/.test(e.key))digit(e.key);
    if(k==='Backspace')digit('←');
    if(k==='Enter'||k==='NumpadEnter')digit('✓');return;
  }
  if(mode==='walk'){
    keys.add(k);
    if(k==='KeyF')toggleLamp();
    if(['KeyE','Enter','Space'].includes(k))interact();
  }else if(mode==='talk'||mode==='panel'){
    if(k==='Escape'&&mode==='panel')back();
    else if(mode==='talk'&&['Digit1','Digit2'].includes(k))options[+k.slice(-1)-1]?.();
    else if(['Enter','Space','KeyE'].includes(k)){
      if(mode==='talk')nextLine();
      else if(document.activeElement?.matches('#paper button'))document.activeElement.click();
      else options[0]?.();
    }
  }
}
addEventListener('keydown',readInput);addEventListener('keyup',e=>keys.delete(e.code));
addEventListener('blur',resetInput);
document.addEventListener('visibilitychange',()=>{resetInput(); if(document.hidden)pause()});
$('how').onclick=()=>settings(true);$('load').onclick=()=>slots(false);$('quit').onclick=exitGame;$('start').onclick=()=>begin(stored);$('new').onclick=restartPrompt;
$('pauseGame').onclick=pause;$('light').onclick=toggleLamp;
addEventListener('wheel',e=>{
  if(mode!=='walk'||!e.deltaY||e.ctrlKey)return;
  e.preventDefault();bag.cycle(e.deltaY,s.t);
},{passive:false});
canvas.oncontextmenu=e=>e.preventDefault();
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
  if(e.button===2){bag.inspect();return}
  if(e.button!==0)return;
  if(document.pointerLockElement===canvas){interact();return}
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
  bag.tick(s.t);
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
  if(document.hidden||!world||paused)return;
  if(inMenu){world.title(now*.001);return}
  s.dt=dt;s.elapsed+=Math.min(real,.35);s.t+=Math.min(real,.35);
  if(s.t>=toastUntil)$('toast').hidden=true;
  if(mode==='walk')move(dt);
  if(mode==='talk')typeLine(dt);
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
  const grain=document.createElement('canvas');grain.width=grain.height=150;
  const g=grain.getContext('2d'),n=g.createImageData(150,150);
  for(let i=0;i<n.data.length;i+=4){n.data[i]=n.data[i+1]=n.data[i+2]=Math.random()*115;n.data[i+3]=180}
  g.putImageData(n,0,0);$('grain').style.backgroundImage='url('+grain.toDataURL()+')';
  const data=globalThis.ONE_MORE_WASM?Uint8Array.from(atob(globalThis.ONE_MORE_WASM),c=>c.charCodeAt(0)):await (await fetch('engine.wasm')).arrayBuffer();
  core=(await WebAssembly.instantiate(data,{})).instance.exports;
  core.load(stored);stored=core.status();
  world=createWorld(canvas,core);
  home();world.title(0);requestAnimationFrame(frame);
  if(/Electron\//.test(navigator.userAgent))audio.start();
}
init().catch(e=>{
  console.error(e);$('startText').textContent='Ошибка запуска';
  $('chapter').textContent='Для игры нужен браузер с WebGL 2 и WebAssembly.';
});
