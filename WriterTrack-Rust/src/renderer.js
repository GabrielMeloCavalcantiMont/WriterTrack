const $ = id => document.getElementById(id);
let goal = 2, sessionSeconds = 0, snapshot = null, timer = null, timerRunning = false;
const invoke = (...args) => window.__TAURI__.core.invoke(...args);
const listen = (...args) => window.__TAURI__.event.listen(...args);
function fmt(n){return Number(n||0).toLocaleString('pt-BR')}
function toast(message){const t=$('toast');t.textContent=message;t.classList.add('show');setTimeout(()=>t.classList.remove('show'),2600)}
function render(data){
  snapshot=data;
  $('fileName').textContent=data.path.split(/[\\/]/).pop();
  $('fileStatus').textContent=data.supported ? `${data.format} · monitoramento local ativado` : `${data.format} · ${data.message}`;
  $('pages').textContent=data.supported?fmt(data.pages):'—';
  $('words').textContent=data.supported?fmt(data.words):'—';
  $('sentences').textContent=data.supported?fmt(data.sentences):'—';
  $('lastUpdated').textContent='Última leitura: '+new Date(data.timestamp).toLocaleTimeString('pt-BR');
  if(data.deltaWords>0 || data.deltaPages>0) toast(`Alteração detectada: +${fmt(data.deltaWords)} palavras · +${fmt(data.deltaPages)} páginas`);
  renderWeek(data.history||[]);
}
function renderWeek(history){
  const box=$('weekChart');box.innerHTML='';
  const days=['Dom','Seg','Ter','Qua','Qui','Sex','Sáb'], now=new Date(), vals=[];
  for(let i=6;i>=0;i--){const d=new Date(now);d.setDate(now.getDate()-i);const key=d.toISOString().slice(0,10);const item=history.find(x=>x.day===key);vals.push({label:days[d.getDay()],pages:item?.pages||0});}
  const max=Math.max(1,...vals.map(v=>v.pages));
  vals.forEach(v=>{const el=document.createElement('div');el.className='day';const wrap=document.createElement('div');wrap.className='bar-wrap';const bar=document.createElement('div');bar.className='bar';bar.style.height=(v.pages?Math.max(5,v.pages/max*78):3)+'px';bar.title=v.pages+' páginas';wrap.append(bar);const label=document.createElement('small');label.textContent=v.label;el.append(wrap,label);box.append(el);});
}
function renderGoal(history){
  const today=new Date().toISOString().slice(0,10), item=(history||[]).find(x=>x.day===today), pages=item?.pages||0;
  $('todayPages').textContent=fmt(pages);$('goalLabel').textContent=goal;
  $('progressFill').style.width=Math.min(100,pages/goal*100)+'%';
  $('goalMessage').textContent=pages>=goal?'Meta diária concluída. Excelente trabalho!':`Faltam ${Math.max(0,goal-pages)} página(s) para sua meta.`;
}
function paintTimer(){const h=String(Math.floor(sessionSeconds/3600)).padStart(2,'0'),m=String(Math.floor(sessionSeconds%3600/60)).padStart(2,'0'),s=String(sessionSeconds%60).padStart(2,'0');$('time').textContent=h==='00'?`${m}:${s}`:`${h}:${m}:${s}`;}
function tick(){if(timerRunning){sessionSeconds++;paintTimer();}}
$('startTimer').onclick=()=>{if(!timerRunning){timerRunning=true;$('timerStatus').textContent='sessão em andamento';$('startTimer').disabled=true;$('pauseTimer').disabled=false;if(!timer)timer=setInterval(tick,1000);}};
$('pauseTimer').onclick=()=>{timerRunning=false;$('timerStatus').textContent='sessão pausada';$('startTimer').disabled=false;$('startTimer').textContent='Retomar';$('pauseTimer').disabled=true;};
$('resetTimer').onclick=()=>{timerRunning=false;sessionSeconds=0;paintTimer();$('timerStatus').textContent='cronômetro pausado';$('startTimer').disabled=false;$('startTimer').textContent='Iniciar sessão';$('pauseTimer').disabled=true;};
$('selectFile').onclick=async()=>{try{const path=await invoke('choose_file');if(path)toast('Manuscrito conectado.');}catch(e){toast(String(e));}};
$('refresh').onclick=async()=>{try{const d=await invoke('refresh');if(d)render(d);}catch(e){toast(String(e));}};
$('editGoal').onclick=async()=>{const v=prompt('Quantas páginas deseja escrever por dia?',String(goal));if(v===null)return;const n=Number(v);if(!Number.isFinite(n)||n<1||n>100){toast('Informe uma meta entre 1 e 100 páginas.');return;}goal=await invoke('set_goal',{goal:n});renderGoal(snapshot?.history||[]);toast('Meta diária atualizada.');};
(async()=>{
  await listen('file-update',e=>{render(e.payload);renderGoal(e.payload.history||[]);});
  await listen('app-error',e=>toast(String(e.payload)));
  const state=await invoke('get_state');goal=state.daily_goal||2;renderGoal(state.history||[]);renderWeek(state.history||[]);
  if(state.snapshot)render(state.snapshot);else if(state.file_path)$('fileName').textContent=state.file_path.split(/[\\/]/).pop();
  $('pauseTimer').disabled=true;
})();
