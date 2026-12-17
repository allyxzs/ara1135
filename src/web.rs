//! Trilingual page for ARA 1135 (EN default, PT, ES): cyan/violet iris hero.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1135 — Vision Companion</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#164e63,transparent),radial-gradient(860px 560px at 112% 112%,#4c1d95,transparent),#070714;color:#ecfeff}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(165,243,252,.25);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#cffafe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#22d3ee,#a78bfa);color:#0b0b1e}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#c7d2fe;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(165,243,252,.22);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.hero{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:20px;align-items:center}
.iriswrap{display:flex;flex-direction:column;align-items:center;gap:10px}
.iris{width:min(300px,78vw);height:auto;filter:drop-shadow(0 0 26px rgba(34,211,238,.45))}
.ring{transition:stroke-dashoffset .12s linear}
.count{font-size:44px;font-weight:800;font-variant-numeric:tabular-nums}
.rule{display:flex;flex-wrap:wrap;gap:10px;align-items:stretch}
.rule .n{flex:1 1 120px;text-align:center;border-radius:24px;padding:16px 8px;background:rgba(255,255,255,.06);border:1px solid rgba(167,139,250,.4)}
.rule .n b{display:block;font-size:clamp(44px,7vw,72px);line-height:1;background:linear-gradient(90deg,#22d3ee,#a78bfa);-webkit-background-clip:text;background-clip:text;color:transparent}
.rule .n span{color:#c7d2fe;font-size:14px}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#22d3ee,#a78bfa);color:#0b0b1e;cursor:pointer;margin-top:12px}
.btn.ghost{background:rgba(255,255,255,.09);color:#cffafe;border:1px solid rgba(165,243,252,.35)}
.big{display:flex;flex-wrap:wrap;gap:16px;align-items:center}
.score{font-size:clamp(56px,9vw,92px);font-weight:900;line-height:1;background:linear-gradient(90deg,#22d3ee,#e879f9);-webkit-background-clip:text;background-clip:text;color:transparent}
.tag{border-radius:999px;padding:8px 16px;font-weight:800;background:rgba(167,139,250,.22);border:1px solid #a78bfa;color:#ede9fe}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:12px;margin-top:16px}
.stat{border-radius:20px;padding:14px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.12)}
.stat b{display:block;font-size:30px}.stat span{color:#a5b4fc;font-size:13px}
.comp{margin-top:12px}.comp .lab{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px}
.bar{height:14px;border-radius:99px;background:rgba(255,255,255,.13);overflow:hidden;margin-top:6px}
.bar i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,#22d3ee,#a78bfa)}
.sched{display:flex;flex-wrap:wrap;gap:8px;margin-top:10px}
.sched span{border-radius:999px;padding:6px 12px;background:rgba(34,211,238,.14);border:1px solid rgba(34,211,238,.45);font-variant-numeric:tabular-nums}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:12px}
label{display:block;color:#c7d2fe;font-size:14px}
input[type=number]{width:100%;margin-top:6px;border-radius:14px;border:1px solid rgba(165,243,252,.3);background:#0b0b1e;color:#ecfeff;padding:11px;font-size:16px}
.check{display:flex;gap:10px;align-items:center;border-radius:14px;padding:12px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.12)}
.urgent{display:none;border-radius:22px;padding:18px;margin-top:18px;background:rgba(239,68,68,.16);border:2px solid #ef4444;color:#fee2e2;line-height:1.55}
.urgent.show{display:block}.urgent b{font-size:20px}
.note{color:#a5b4fc;font-size:14px;line-height:1.6;margin-top:16px}
ul{line-height:1.65}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1135</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="urgent" id="urgent"><b data-i18n="urgent_title"></b><div data-i18n="urgent_sudden_vision_change"></div></div>
<section class="card hero">
<div class="iriswrap">
<svg class="iris" viewBox="0 0 240 240" role="img" aria-label="iris">
<defs><radialGradient id="ig" cx="50%" cy="50%" r="50%"><stop offset="55%" stop-color="#0b0b1e"/><stop offset="72%" stop-color="#7c3aed"/><stop offset="92%" stop-color="#22d3ee"/><stop offset="100%" stop-color="#164e63"/></radialGradient></defs>
<circle cx="120" cy="120" r="112" fill="rgba(255,255,255,.05)" stroke="rgba(165,243,252,.5)" stroke-width="2"/>
<circle cx="120" cy="120" r="88" fill="url(#ig)"/>
<circle id="ring" class="ring" cx="120" cy="120" r="102" fill="none" stroke="#22d3ee" stroke-width="7" stroke-linecap="round" stroke-dasharray="641" stroke-dashoffset="0" transform="rotate(-90 120 120)"/>
<circle id="pupil" cx="120" cy="120" r="34" fill="#05050f" stroke="#a78bfa" stroke-width="3"/>
<circle cx="104" cy="102" r="9" fill="#ffffff" opacity=".9"/><circle cx="138" cy="140" r="4" fill="#a5f3fc" opacity=".8"/>
</svg>
<div class="count" id="count">20.0s</div>
<div><button class="btn" id="start20" data-i18n="start20"></button>
<button class="btn ghost" id="reset20" data-i18n="reset"></button></div>
<p class="note" id="countmsg"></p>
</div>
<div>
<h2 data-i18n="rule_title"></h2>
<div class="rule">
<div class="n"><b>20</b><span data-i18n="rule_min"></span></div>
<div class="n"><b>20</b><span data-i18n="rule_sec"></span></div>
<div class="n"><b>20</b><span data-i18n="rule_feet"></span></div>
</div>
<p class="note" data-i18n="rule_hint"></p>
<div class="big"><div class="score" id="score">–</div><div><span class="tag" id="level">–</span>
<div class="note" data-i18n="score"></div></div></div>
<div class="stats">
<div class="stat"><b id="adherence">–</b><span data-i18n="adherence"></span></div>
<div class="stat"><b id="breaks">–</b><span data-i18n="breaks_of"></span></div>
<div class="stat"><b id="next">–</b><span data-i18n="next_break"></span></div>
</div>
</div>
</section>
<section class="card"><h2 data-i18n="components"></h2><div id="comps"></div>
<h3 data-i18n="warnings_title"></h3><ul id="warnings"></ul>
<h3 data-i18n="schedule_title"></h3><p class="note" data-i18n="schedule_hint"></p><div class="sched" id="sched"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<div class="grid">
<label><span data-i18n="f_screen"></span><input type="number" id="f_screen_hours" step="0.5" min="0" max="24" value="8.5"></label>
<label><span data-i18n="f_breaks"></span><input type="number" id="f_breaks_taken" step="1" min="0" max="200" value="14"></label>
<label><span data-i18n="f_longest"></span><input type="number" id="f_longest_stretch_min" step="1" min="0" max="1440" value="75"></label>
<label><span data-i18n="f_current"></span><input type="number" id="f_current_stretch_min" step="1" min="0" max="1440" value="35"></label>
<label><span data-i18n="f_outdoor"></span><input type="number" id="f_outdoor_min" step="1" min="0" max="1440" value="45"></label>
<label><span data-i18n="f_sleep"></span><input type="number" id="f_sleep_hours" step="0.5" min="0" max="24" value="6.5"></label>
<label class="check"><input type="checkbox" id="f_blink_reminder"><span data-i18n="f_blink"></span></label>
<label class="check"><input type="checkbox" id="f_sudden_vision_change"><span data-i18n="f_sudden"></span></label>
</div>
<button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{
title:"Vision Companion",
subtitle:"A calm companion for your eyes: 20-20-20 breaks, outdoor light, sleep and blink habits — private and offline, on your machine only.",
rule_title:"The 20 · 20 · 20 rule",
rule_min:"minutes of screen",
rule_sec:"seconds looking away",
rule_feet:"feet away (about 6 m)",
rule_hint:"Every 20 minutes, look at something about 20 feet (6 metres) away for 20 seconds. Press start and let the iris count the 20 seconds for you.",
start20:"Start 20s look-away",
reset:"Reset",
countdown_done:"Done — blink a few times and carry on gently.",
score:"routine score (0–100)",
adherence:"20-20-20 adherence",
breaks_of:"breaks taken / expected",
next_break:"minutes to next break",
due_now:"due now",
min_unit:"min",
components:"Score by component",
comp_breaks:"Breaks and blinking",
comp_stretch:"Longest uninterrupted stretch",
comp_outdoor:"Outdoor time (goal 120 min)",
comp_sleep:"Sleep (7–9 h)",
warnings_title:"Gentle warnings",
schedule_title:"Break schedule",
schedule_hint:"Offsets in minutes from the start of screen time, one break every 20 minutes.",
try:"Assess your day",
tryhint:"Fill in today and assess locally. Nothing leaves this machine.",
f_screen:"Screen hours",
f_breaks:"Breaks taken",
f_longest:"Longest stretch (min)",
f_current:"Current stretch (min)",
f_outdoor:"Outdoor minutes",
f_sleep:"Sleep hours",
f_blink:"I use a blink reminder",
f_sudden:"Sudden vision change today",
analyze:"Assess my routine",
ok:"Assessment updated.",
err:"Check the values and try again.",
urgent_title:"Urgent: seek eye care now",
limits:"Honest limits: a local routine companion based on numbers you provide. It does not diagnose anything and does not replace an ophthalmologist or optometrist. Sudden vision loss, flashes of light, a curtain or shadow over vision, or eye pain need urgent medical care.",
good:"good",
fair:"fair",
attention:"needs attention",
poor:"poor",
urgent_sudden_vision_change:"You reported a sudden vision change. Seek urgent ophthalmic care immediately — do not wait for a routine appointment.",
break_due_now:"A 20-20-20 break is due now: look far away for 20 seconds.",
breaks_low:"Breaks are below 70% of the 20-20-20 rhythm. Short, frequent pauses beat rare long ones.",
stretch_long:"Your longest uninterrupted stretch passed 40 minutes. Cap stretches near 20 minutes when you can.",
outdoor_low:"Outdoor time is under 60 minutes. Daylight and distance viewing rest the focusing muscle.",
sleep_low:"Sleep is under 7 hours. Tired eyes and a tired body recover together.",
sleep_high:"Sleep is over 9 hours. If that is unusual for you, mention it at your next check-up.",
blink_reminder_off:"No blink reminder yet. We blink far less at screens; a gentle reminder helps.",
screen_high:"Screen time passed 10 hours. Plan longer distance breaks and dim the room glare.",
keep_it_up:"Lovely rhythm — keep the breaks, daylight and sleep coming."
},
pt:{
title:"Companheiro de Visão",
subtitle:"Um companheiro calmo para os seus olhos: pausas 20-20-20, luz ao ar livre, sono e piscadas — privado e offline, só na sua máquina.",
rule_title:"A regra 20 · 20 · 20",
rule_min:"minutos de tela",
rule_sec:"segundos olhando longe",
rule_feet:"pés de distância (uns 6 m)",
rule_hint:"A cada 20 minutos, olhe para algo a cerca de 6 metros por 20 segundos. Aperte iniciar e deixe a íris contar os 20 segundos por você.",
start20:"Iniciar pausa de 20s",
reset:"Reiniciar",
countdown_done:"Pronto — pisque algumas vezes e siga com calma.",
score:"score da rotina (0–100)",
adherence:"aderência ao 20-20-20",
breaks_of:"pausas feitas / esperadas",
next_break:"minutos até a próxima pausa",
due_now:"agora",
min_unit:"min",
components:"Score por componente",
comp_breaks:"Pausas e piscadas",
comp_stretch:"Maior período contínuo",
comp_outdoor:"Tempo ao ar livre (meta 120 min)",
comp_sleep:"Sono (7–9 h)",
warnings_title:"Avisos gentis",
schedule_title:"Agenda de pausas",
schedule_hint:"Deslocamentos em minutos desde o início do tempo de tela, uma pausa a cada 20 minutos.",
try:"Avalie seu dia",
tryhint:"Preencha o dia de hoje e avalie localmente. Nada sai desta máquina.",
f_screen:"Horas de tela",
f_breaks:"Pausas feitas",
f_longest:"Maior período contínuo (min)",
f_current:"Período atual sem pausa (min)",
f_outdoor:"Minutos ao ar livre",
f_sleep:"Horas de sono",
f_blink:"Uso lembrete de piscar",
f_sudden:"Mudança súbita de visão hoje",
analyze:"Avaliar minha rotina",
ok:"Avaliação atualizada.",
err:"Confira os valores e tente de novo.",
urgent_title:"Urgente: procure atendimento oftalmológico agora",
limits:"Limites honestos: companheiro local de rotina a partir dos números que você fornece. Não diagnostica nada e não substitui oftalmologista nem optometrista. Perda súbita de visão, flashes de luz, cortina ou sombra sobre a visão, ou dor ocular precisam de atendimento urgente.",
good:"bom",
fair:"razoável",
attention:"precisa de atenção",
poor:"fraco",
urgent_sudden_vision_change:"Você relatou mudança súbita de visão. Procure atendimento oftalmológico urgente imediatamente — não espere uma consulta de rotina.",
break_due_now:"Uma pausa 20-20-20 é devida agora: olhe longe por 20 segundos.",
breaks_low:"As pausas estão abaixo de 70% do ritmo 20-20-20. Pausas curtas e frequentes vencem as raras e longas.",
stretch_long:"Seu maior período contínuo passou de 40 minutos. Tente limitar os períodos a cerca de 20 minutos.",
outdoor_low:"O tempo ao ar livre está abaixo de 60 minutos. Luz do dia e olhar distante descansam o músculo do foco.",
sleep_low:"O sono está abaixo de 7 horas. Olhos cansados e corpo cansado se recuperam juntos.",
sleep_high:"O sono passou de 9 horas. Se isso é incomum para você, comente na próxima consulta.",
blink_reminder_off:"Ainda sem lembrete de piscar. Piscamos bem menos diante de telas; um lembrete gentil ajuda.",
screen_high:"O tempo de tela passou de 10 horas. Planeje pausas mais longas olhando longe e reduza o brilho do ambiente.",
keep_it_up:"Ritmo lindo — continue com as pausas, a luz do dia e o sono."
},
es:{
title:"Compañero de Visión",
subtitle:"Un compañero tranquilo para tus ojos: pausas 20-20-20, luz al aire libre, sueño y parpadeos — privado y sin conexión, solo en tu máquina.",
rule_title:"La regla 20 · 20 · 20",
rule_min:"minutos de pantalla",
rule_sec:"segundos mirando lejos",
rule_feet:"pies de distancia (unos 6 m)",
rule_hint:"Cada 20 minutos, mira algo a unos 6 metros durante 20 segundos. Pulsa iniciar y deja que el iris cuente los 20 segundos por ti.",
start20:"Iniciar pausa de 20s",
reset:"Reiniciar",
countdown_done:"Listo — parpadea unas veces y sigue con calma.",
score:"puntuación de la rutina (0–100)",
adherence:"adherencia al 20-20-20",
breaks_of:"pausas hechas / esperadas",
next_break:"minutos hasta la próxima pausa",
due_now:"ahora",
min_unit:"min",
components:"Puntuación por componente",
comp_breaks:"Pausas y parpadeos",
comp_stretch:"Período continuo más largo",
comp_outdoor:"Tiempo al aire libre (meta 120 min)",
comp_sleep:"Sueño (7–9 h)",
warnings_title:"Avisos amables",
schedule_title:"Agenda de pausas",
schedule_hint:"Desplazamientos en minutos desde el inicio del tiempo de pantalla, una pausa cada 20 minutos.",
try:"Evalúa tu día",
tryhint:"Completa el día de hoy y evalúa localmente. Nada sale de esta máquina.",
f_screen:"Horas de pantalla",
f_breaks:"Pausas hechas",
f_longest:"Período continuo más largo (min)",
f_current:"Período actual sin pausa (min)",
f_outdoor:"Minutos al aire libre",
f_sleep:"Horas de sueño",
f_blink:"Uso recordatorio de parpadear",
f_sudden:"Cambio súbito de visión hoy",
analyze:"Evaluar mi rutina",
ok:"Evaluación actualizada.",
err:"Revisa los valores e inténtalo de nuevo.",
urgent_title:"Urgente: busca atención oftalmológica ahora",
limits:"Límites honestos: compañero local de rutina a partir de los números que aportas. No diagnostica nada y no sustituye a un oftalmólogo ni a un optometrista. La pérdida súbita de visión, destellos de luz, una cortina o sombra sobre la visión, o dolor ocular necesitan atención urgente.",
good:"bueno",
fair:"aceptable",
attention:"necesita atención",
poor:"bajo",
urgent_sudden_vision_change:"Reportaste un cambio súbito de visión. Busca atención oftalmológica urgente de inmediato — no esperes una cita de rutina.",
break_due_now:"Toca una pausa 20-20-20 ahora: mira lejos durante 20 segundos.",
breaks_low:"Las pausas están por debajo del 70% del ritmo 20-20-20. Las pausas cortas y frecuentes ganan a las raras y largas.",
stretch_long:"Tu período continuo más largo pasó de 40 minutos. Intenta limitar los períodos a unos 20 minutos.",
outdoor_low:"El tiempo al aire libre está por debajo de 60 minutos. La luz del día y mirar lejos descansan el músculo del enfoque.",
sleep_low:"El sueño está por debajo de 7 horas. Ojos cansados y cuerpo cansado se recuperan juntos.",
sleep_high:"El sueño pasó de 9 horas. Si es inusual para ti, coméntalo en tu próximo control.",
blink_reminder_off:"Aún sin recordatorio de parpadear. Parpadeamos mucho menos ante pantallas; un recordatorio amable ayuda.",
screen_high:"El tiempo de pantalla pasó de 10 horas. Planifica pausas más largas mirando lejos y reduce el brillo del ambiente.",
keep_it_up:"Ritmo precioso — sigue con las pausas, la luz del día y el sueño."
}};
let lang=localStorage.getItem("ara1135-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],a=data;
 document.getElementById("score").textContent=a.score.toFixed(1);
 document.getElementById("level").textContent=t[a.level];
 document.getElementById("adherence").textContent=a.adherence_pct.toFixed(1)+"%";
 document.getElementById("breaks").textContent=a.breaks_taken+" / "+a.expected_breaks;
 document.getElementById("next").textContent=a.minutes_to_next_break<=0?t.due_now:a.minutes_to_next_break.toFixed(0)+" "+t.min_unit;
 document.getElementById("urgent").classList.toggle("show",!!a.urgent);
 const comps=[["comp_breaks",a.components.breaks],["comp_stretch",a.components.stretch],["comp_outdoor",a.components.outdoor],["comp_sleep",a.components.sleep]];
 document.getElementById("comps").innerHTML=comps.map(c=>'<div class="comp"><div class="lab"><strong>'+t[c[0]]+'</strong><span>'+c[1].toFixed(1)+'</span></div><div class="bar"><i style="width:'+c[1]+'%"></i></div></div>').join("");
 document.getElementById("warnings").innerHTML=a.warnings.map(w=>"<li>"+t[w]+"</li>").join("");
 document.getElementById("sched").innerHTML=a.break_schedule_min.map(m=>"<span>"+m+" "+t.min_unit+"</span>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1135-lang",lang);apply();});
let timer=null,left=20;
function drawCount(){document.getElementById("count").textContent=left.toFixed(1)+"s";
 document.getElementById("ring").style.strokeDashoffset=String(641*(1-left/20));
 document.getElementById("pupil").setAttribute("r",String(34+10*(1-left/20)));}
function stopCount(){if(timer){clearInterval(timer);timer=null;}}
document.getElementById("start20").onclick=()=>{stopCount();left=20;document.getElementById("countmsg").textContent="";drawCount();
 timer=setInterval(()=>{left=Math.max(0,left-0.1);drawCount();
  if(left<=0){stopCount();document.getElementById("countmsg").textContent=I18N[lang].countdown_done;}},100);};
document.getElementById("reset20").onclick=()=>{stopCount();left=20;document.getElementById("countmsg").textContent="";drawCount();};
function num(id){return parseFloat(document.getElementById(id).value);}
document.getElementById("run").onclick=async()=>{try{
 const body={screen_hours:num("f_screen_hours"),breaks_taken:Math.round(num("f_breaks_taken")),
 longest_stretch_min:num("f_longest_stretch_min"),current_stretch_min:num("f_current_stretch_min"),
 outdoor_min:num("f_outdoor_min"),sleep_hours:num("f_sleep_hours"),
 blink_reminder:document.getElementById("f_blink_reminder").checked,
 sudden_vision_change:document.getElementById("f_sudden_vision_change").checked};
 const r=await fetch("/api/assess",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
drawCount();apply();
</script></body></html>
"##;
