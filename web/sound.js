// One More Take — original score and foley, synthesized on the audio clock.
// Low-volume felt piano: [time in seconds, MIDI key, touch].
const phrase = [
  [0,50,.64], [.13,57,.43], [.9,65,.83], [2.3,64,.68], [3,60,.5],
  [5.8,46,.55], [6,53,.36], [6.22,62,.9], [9.1,57,.44], [10,65,.5],
  [13,48,.56], [13.14,55,.43], [14.2,67,.85], [15,65,.53], [16.5,60,.55],
  [19,45,.68], [19.12,52,.4], [20,64,.73], [21.48,62,.52], [23,61,.32],
  [27,50,.6], [27.12,57,.36], [28.37,62,.7], [30.6,69,.51], [31.39,65,.51],
  [34,43,.6], [34.1,50,.42], [35.4,62,.64], [37,58,.45],
  [40,45,.47], [40.13,52,.46], [40.77,60,.51], [42.18,61,.44], [45.4,62,.63],
];
const rand = (min,max) => min + Math.random()*(max-min);
const pitch = key => 440 * 2**((key-69)/12);

export class Sound {
  constructor() {
    this.hall = this.muted = this.foot = false;
    this.tension = 0;
    this.rolling = true;
    this.volumes = {master:.8,voice:.72,score:.72,fx:.88};
    this.title=false;
  }
  start() {
    const Context = globalThis.AudioContext || globalThis.webkitAudioContext;
    if (!Context || this.failed) return;
    try {
      if (!this.ctx) {
        this.ctx = new Context();
        this.init();
      }
      this.resume();
    } catch {
      this.failed = true;
      this.dispose();
    }
  }
  resume() {
    if (this.ctx && this.ctx.state !== 'running' && !document.hidden)
      this.ctx.resume().catch(()=>{});
  }
  dispose() {
    clearInterval(this.timer);
    if(this.visibility) document.removeEventListener('visibilitychange',this.visibility);
    this.ctx?.close().catch(()=>{});
    this.ctx = null;
  }
  gain(dest, amount=0) {
    const g=this.ctx.createGain();
    g.gain.value=amount;
    g.connect(dest);
    return g;
  }
  pan(dest, value) {
    if(!value || !this.ctx.createStereoPanner) return dest;
    const p = this.ctx.createStereoPanner();
    p.pan.value=value;
    p.connect(dest);
    return p;
  }
  init() {
    const c=this.ctx, sr=c.sampleRate;
    this.master=this.gain(c.destination);
    const limit=c.createDynamicsCompressor();
    limit.threshold.value=-14;
    limit.ratio.value=5;
    limit.knee.value=9;
    limit.connect(this.master);

    // Room decay and discrete early reflections. Rain is already outdoors.
    const ir=c.createBuffer(2, Math.floor(sr*1.75), sr);
    for(let ch=0; ch<2; ch++) {
      const a=ir.getChannelData(ch);
      for(let i=Math.floor(sr*.032); i<a.length; i++)
        a[i]=rand(-.004,.004)*Math.exp(-i/(sr*.34));
      for(const t of [.042,.072,.117,.164]) a[Math.floor(sr*(t+rand(-.005,.005)))]=.085;
    }
    const verb=c.createConvolver();
    verb.normalize=false;
    verb.buffer=ir;
    verb.connect(limit);
    this.fx=this.gain(limit,1);
    this.voice=this.gain(limit,1);
    this.score=this.gain(limit,1);
    this.room=this.gain(this.fx,1);
    this.room.connect(verb);
    this.music=this.gain(this.score);
    this.drone=this.gain(this.score);
    this.rain=this.gain(this.fx);
    this.motor=this.gain(this.room);

    // Reuse the same noise bank, starting each sound at a different offset.
    this.noise=c.createBuffer(1,5*sr,sr);
    const samples=this.noise.getChannelData(0);
    for(let i=0; i<samples.length; i++) samples[i]=rand(-1,1);
    for(const side of [-1,1]) {
      const air=this.pan(this.rain,.73*side);
      for(const [hz,level] of [[440,.115],[2820,.028]]) {
        const source=this.noiseNode(hz,1.2,this.gain(air,level));
        source.playbackRate.value=rand(.92,1.06);
        source.start(0,rand(0,4));
      }
    }
    // A mechanical double click on each frame of 24fps film.
    const tape=c.createBuffer(1,3*sr,sr), loop=tape.getChannelData(0);
    for(let frame=0;frame<72;frame++) {
      const start=Math.floor((frame+rand(0,.025))*sr/24);
      const volume=rand(.19,.31);
      for(let i=0;i<sr*.012;i++) {
        const first=i/sr, spike=volume*Math.exp(-first*430);
        loop[start+i]=spike*(rand(-.5,.5)+Math.sin(3000*first));
        loop[start+i+Math.floor(sr*.017)]=spike*rand(-.3,.3);
      }
    }
    const reel=c.createBufferSource();
    reel.buffer=tape;
    reel.loop=true;
    reel.connect(this.pan(this.motor,-.37));
    reel.start();
    for(const [hz,v] of [[50,.05],[99.8,.021],[100.2,.015],[146,.008]])
      this.bed(this.motor,hz,v);
    for(const [hz,v] of [[55,.036],[73.42,.043],[73.97,.027],[109.6,.018],[155,.011],[220.4,.007]])
      this.bed(this.drone,hz,v);
    this.mix();
    this.nextPhrase=c.currentTime+.42;
    this.nextStorm=c.currentTime+rand(7,14);
    this.nextDrop=c.currentTime+rand(.6,1.7);
    this.index=0;
    this.tick();
    this.timer=setInterval(()=>this.tick(),400);
    this.visibility=()=>{
      if(document.hidden) c.suspend().catch(()=>{});
      else this.resume();
    };
    document.addEventListener('visibilitychange',this.visibility);
  }
  bed(bus,hz,volume) {
    const wave=this.ctx.createOscillator();
    const amp=this.gain(bus,volume);
    wave.frequency.value=hz;
    const swell=this.ctx.createOscillator();
    swell.frequency.value=rand(.06,.23);
    swell.connect(this.gain(amp.gain,volume*.34));
    wave.connect(amp);
    wave.start();
    swell.start();
  }
  mix() {
    if(!this.ctx) return;
    const now=this.ctx.currentTime, h=this.hall, t=this.tension;
    const ease=(node,v,tau)=>node.gain.setTargetAtTime(v,now,tau);
    ease(this.master, this.muted ? 0 : this.volumes.master, .025);
    for(const bus of ['voice','score','fx'])ease(this[bus],this.volumes[bus],.018);
    ease(this.rain, h ? .24 : .92, .48);
    ease(this.music, this.title ? .9 : (h ? .37 : 1)*(1-t)**2, .65);
    ease(this.motor, this.rolling ? (h ? .47 : .13) : 0, .15);
    ease(this.drone, .07 + (h ? .22 : 0) + t*.64, .6);
  }
  // Short voiced pulses shaped by vowel resonances. Each glyph chooses
  // the timbre, while the line controls pitch and prosody.
  blip(who,letter,index,emotion,end=false) {
    if(!this.ctx||this.muted||!this.volumes.voice||!this.volumes.master)return;
    const c=this.ctx, t=c.currentTime+.003;
    const alice=who.startsWith('Алиса'),echo=who==='Знакомый голос';
    const vowel=letter.toLowerCase();
    const formants=/[ияеэы]/.test(vowel)?[385,1930]:/[оуюё]/.test(vowel)?[475,965]:[720,1350];
    const inflection=emotion==='urgent'?1.18:emotion==='afraid'?.89:emotion==='warm'?1.06:1;
    const hz=(alice?199:echo?89:119)*inflection*(1+.055*Math.sin(index*1.4)+rand(-.035,.035));
    const duration=echo?.108:emotion==='urgent'?.062:.081;
    const gain=this.gain(this.voice);
    gain.gain.setValueAtTime(0,t);
    gain.gain.linearRampToValueAtTime(alice?.16:.18,t+.009);
    gain.gain.linearRampToValueAtTime(.093,t+duration*.64);
    gain.gain.linearRampToValueAtTime(0,t+duration);
    const voice=c.createOscillator();
    voice.type='sawtooth';
    voice.frequency.setValueAtTime(hz,t);
    voice.frequency.exponentialRampToValueAtTime(hz*(end?.81:alice?1.12:1.04),t+duration);
    for(const [i,h] of formants.entries()){
      const f=c.createBiquadFilter();f.type='bandpass';f.Q.value=i?4:2;
      f.frequency.value=h*(alice?1.15:echo?.8:1);
      voice.connect(f);f.connect(this.gain(gain,i?.49:1));
    }
    voice.start(t);voice.stop(t+duration);
    this.tone(t,hz,duration,.042,hz*.91,.008,this.voice,0,'triangle');
    this.hiss(t,alice?2100:1280,duration,.035,.012,this.voice);
    if(echo){
      this.tone(t,hz*1.44,.15,.036,69,.006,this.voice,-.24,'sawtooth');
      this.tone(t+.086,hz*.94,.17,.05,hz*.57,.022,this.voice,.36,'triangle');
    }
  }
  setMuted(v) {
    if(this.muted===!!v) return;
    this.muted=!!v;
    if(!this.muted) this.resume();
    this.mix();
  }
  setRoom(v) {
    if(this.hall===!!v) return;
    this.hall=!!v;
    this.mix();
  }
  setTension(level) {
    const v=Math.round(Math.max(0,Math.min(1,Number(level)||0))*50)/50;
    if(this.tension===v) return;
    this.tension=v;
    this.mix();
  }
  tick() {
    const now=this.ctx.currentTime;
    while(this.nextPhrase+phrase[this.index][0]<now+1.05) {
      const [offset,key,dyn]=phrase[this.index++];
      if(this.nextPhrase+offset>=now-.08) {
        this.note(this.nextPhrase+offset, key, dyn, this.music);
        if (key<=50) {
          // Slow, gently detuned string swells under the piano's low notes.
          const f=pitch(key+12);
          for(const side of [-1,1]) {
            this.tone(this.nextPhrase+offset+.2,f+side*.5,6.6,.009,
              f+side*.22,2.3,this.music,side*.72,'triangle');
          }
        }
      }
      if(this.index===phrase.length) {
        this.index=0;
        this.nextPhrase+=52;
        if(this.nextPhrase<now) this.nextPhrase=now+.2;
      }
    }
    if(now>=this.nextStorm) {
      this.hiss(now,86,5,.85,.48,this.rain,.42,.9);
      this.hiss(now+.36,155,3.7,.43,.79,this.rain,-.4,.8);
      this.nextStorm=now+rand(21,44);
    }
    if(now>=this.nextDrop) {
      const p=rand(-.92,.92);
      this.hiss(now,rand(950,2900),.09,.04,.002,this.rain,p);
      this.hiss(now+.067,1180,.06,.021,.003,this.rain,p);
      this.nextDrop=now+rand(.48,2);
    }
  }
  noiseNode(hz,q,dest) {
    const s=this.ctx.createBufferSource(), f=this.ctx.createBiquadFilter();
    f.type='bandpass';
    f.frequency.value=hz;
    f.Q.value=q;
    s.buffer=this.noise;
    s.loop=true;
    s.connect(f);
    f.connect(dest);
    return s;
  }
  env(time,seconds,peak,attack,dest,pan) {
    const g=this.gain(this.pan(dest,pan));
    g.gain.setValueAtTime(0,time);
    g.gain.linearRampToValueAtTime(peak,time+attack);
    g.gain.exponentialRampToValueAtTime(.00001,time+seconds);
    g.gain.linearRampToValueAtTime(0,time+seconds+.025);
    return g;
  }
  hiss(t,hz,dur,amp,a=.003,bus=this.room,pan=0,q=1.2) {
    const s=this.noiseNode(hz,q,this.env(t,dur,amp,a,bus,pan));
    s.start(t,rand(0,4));
    s.stop(t+dur+.04);
  }
  tone(t,hz,dur,amp,end=hz,attack=.009,bus=this.room,pan=0,type='sine') {
    const s=this.ctx.createOscillator();
    s.type=type;
    s.frequency.setValueAtTime(hz,t);
    if(end!==hz) s.frequency.exponentialRampToValueAtTime(end,t+dur);
    s.connect(this.env(t,dur,amp,attack,bus,pan));
    s.start(t);
    s.stop(t+dur+.04);
  }
  note(t,key,dyn,bus=this.room) {
    const f=pitch(key);
    const p=(key-58)/52;
    for(const [ratio,level,life] of [[1,.066,4.9],[1.003,.027,4.2],[2.003,.02,2.6],[3.011,.009,1.22],[4.018,.005,.8]]) {
      const h=ratio*f;
      this.tone(t,h,life,dyn*level,h*.999,.016,bus,p);
    }
    this.hiss(t,850,.13,.039*dyn,.005,bus,p);
  }
  effect(key) {
    if(['stop','start','projector','rewind'].includes(key)) {
      this.rolling=key==='start'||key==='projector';
      this.mix();
    }
    if(!this.ctx||this.muted) return;
    const t=this.ctx.currentTime+.005;
    const n=(dt,...args)=>this.tone(t+dt,...args);
    const h=(dt,...args)=>this.hiss(t+dt,...args);
    switch(key) {
      case 'step': {
        if(t<(this.nextStep??0)) break;
        this.nextStep=t+.135;
        this.foot=!this.foot;
        const p=this.foot ? .22 : -.22;
        const low=this.hall?92:127;
        h(0,low,.31,.63,.008,this.room,p);
        h(.036,this.hall?510:800,.25,rand(.08,.13),.018,this.room,p);
        n(0,rand(95,118),.184,.054,53,.008,this.room,p);
        break;
      }
      case 'ticket':
        h(0,2370,.15,.17);
        h(.09,4100,.29,.14,.04);
        n(.13,375,.09,.027,180);
        break;
      case 'door':
        h(0,523,.18,.46);
        n(.05,190,.25,.053,72);
        n(.17,254,.78,.024,158,.11,this.room,.17,'triangle');
        n(.23,530,.59,.014,348,.13);
        h(.21,722,.96,.12,.19);
        h(.81,118,.38,.95,.008);
        n(.81,80,.42,.096,48);
        break;
      case 'photo':
        h(0,2390,.15,.33);
        h(.11,1200,.18,.26);
        n(.22,247,.76,.029,330,.12,this.room,0,'triangle');
        h(.2,2100,.91,.075,.26);
        break;
      case 'choice':
        h(0,1350,.066,.096);
        n(0,622,.11,.028,536,.003);
        break;
      case 'light':
        h(0,1040,.12,.27);
        h(.04,2470,.086,.11);
        n(0,277,.11,.049,130,.003);
        break;
      case 'heartbeat':
        n(0,92,.31,.15,42,.018);
        n(.17,83,.33,.118,38,.025);
        h(0,96,.4,.44,.022);
        break;
      case 'rewind':
        h(0,1280,2.3,.15,1.22);
        h(0,257,2.55,.32,1.25);
        for(let i=0;i<25;i++) h(.066*i,1780+55*i,.057,.096);
        n(0,103,1.98,.062,655,1.35,this.room,-.32,'triangle');
        n(.15,195,1.77,.021,1340,1.18,this.room,.31);
        h(1.72,366,.39,.41);
        break;
      case 'shock':
        n(0,122,1.8,.19,32,.026);
        n(.04,311,1.77,.052,269,.13);
        n(.04,315,1.55,.039,289,.11);
        h(.03,671,1.13,.25,.012);
        h(0,112,1.54,.75,.015);
        break;
      case 'chime':
        this.note(t,74,.82);
        this.note(t+.28,69,.56);
        break;
      case 'start':
      case 'projector':
        h(0,450,.29,.41);
        n(0,48,.8,.102,103,.29,this.room,0,'triangle');
        h(.17,1620,.47,.123,.03);
        break;
      case 'stop':
        n(0,147,.76,.102,27,.01,this.room,0,'triangle');
        h(.21,412,.31,.41);
        h(.29,830,.11,.21);
        break;
      case 'knock':
        for(const dt of [0,.19,.57]) {
          h(dt,316,.21,.45,.004,this.room,-.4);
          n(dt,158,.37,.098,95,.004,this.room,-.4);
        }
        break;
      case 'end':
        [50,57,65,64,62].forEach((key,i)=>this.note(t+[0,.14,.63,1.37,2.12][i],key,.82));
        break;
    }
  }
}
