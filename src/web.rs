//! Trilingual page for ARA 1291 (EN default, PT, ES).
//! Layout: side rail with a channel checklist + big conic-gradient score
//! ring + ranked bottleneck list. Yellow local-presence diagnosis theme.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1291 — Local Marketing Consultant</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#713f12,transparent),radial-gradient(820px 520px at 112% 112%,#422006,transparent),#171204;color:#fefce8}
.wrap{max-width:1240px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(250,204,21,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fef3c7;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#facc15,#f59e0b);color:#422006}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#fde68a;max-width:760px;line-height:1.55}
.layout{display:grid;grid-template-columns:290px minmax(270px,380px) minmax(0,1fr);gap:16px;margin-top:18px;align-items:start}
@media(max-width:1020px){.layout{grid-template-columns:1fr 1fr}.rail{grid-row:span 2}}
@media(max-width:680px){.layout{grid-template-columns:minmax(0,1fr)}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(250,204,21,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px)}
.card h2{margin:0 0 6px;font-size:21px}.hint{color:#e7c98a;font-size:14px;line-height:1.5;margin:0 0 14px}
.check{display:flex;align-items:center;gap:11px;padding:10px 12px;border-radius:15px;background:rgba(255,255,255,.05);margin-top:8px;flex-wrap:wrap}
.box{flex:0 0 auto;width:28px;height:28px;border-radius:9px;display:grid;place-items:center;font-weight:900;border:2px solid #facc15;color:#422006;background:#facc15;box-shadow:0 0 14px rgba(250,204,21,.55)}
.box.mid{background:transparent;color:#facc15;box-shadow:none}.box.bad{background:transparent;border-color:#ef4444;color:#fca5a5;box-shadow:none}
.check strong{flex:1 1 auto;min-width:0}.check span{color:#fde68a;font-weight:800}
.ringwrap{display:flex;flex-direction:column;align-items:center;text-align:center;gap:10px}
.ring{--p:0;width:min(260px,72vw);aspect-ratio:1;border-radius:50%;display:grid;place-items:center;background:conic-gradient(#facc15 calc(var(--p)*1%),rgba(255,255,255,.13) 0);box-shadow:0 0 44px rgba(250,204,21,.35)}
.ring>div{width:76%;aspect-ratio:1;border-radius:50%;background:#1d1503;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:12px}
.ring b{font-size:clamp(46px,8vw,66px);line-height:1;color:#fde047}.ring small{color:#fde68a;font-weight:700;letter-spacing:.08em;text-transform:uppercase}
.biz{font-size:22px;font-weight:800;overflow-wrap:anywhere}.level{display:inline-block;border-radius:999px;padding:7px 16px;background:linear-gradient(90deg,#facc15,#f59e0b);color:#422006;font-weight:900}
.wins{display:flex;flex-wrap:wrap;gap:8px;justify-content:center}.wins span{border:1px solid rgba(250,204,21,.6);color:#fde68a;border-radius:999px;padding:6px 12px;font-size:13px;font-weight:700}
.gaprow{display:flex;gap:14px;padding:15px 16px;border-radius:18px;background:rgba(255,255,255,.06);margin-top:10px;border:1px solid rgba(255,255,255,.09);flex-wrap:wrap}
.rank{flex:0 0 auto;width:40px;height:40px;border-radius:50%;display:grid;place-items:center;background:rgba(250,204,21,.16);border:2px solid #facc15;color:#fde047;font-weight:900}
.gaprow .body{flex:1 1 220px;min-width:0}.gaprow strong{font-size:17px}.gaprow p{margin:5px 0;color:#f5e3b3;line-height:1.5}
.meta{display:flex;flex-wrap:wrap;gap:8px;color:#e7c98a;font-size:13px}.meta b{color:#fefce8}
.badge{border-radius:999px;background:#facc15;color:#422006;padding:3px 10px;font-weight:900;font-size:12px}
.bar{height:9px;border-radius:99px;background:rgba(255,255,255,.14);margin-top:9px;overflow:hidden}.bar i{display:block;height:100%;background:linear-gradient(90deg,#f59e0b,#fde047)}
.try{margin-top:16px}textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(250,204,21,.35);background:#1d1503;color:#fefce8;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:900;background:linear-gradient(90deg,#facc15,#f59e0b);color:#422006;cursor:pointer;margin-top:12px}
.note{color:#e7c98a;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1291</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<main class="layout">
<aside class="card rail"><h2 data-i18n="checklist"></h2><p class="hint" data-i18n="checklist_hint"></p><div id="checks"></div></aside>
<section class="card ringwrap"><div class="biz" id="biz">–</div>
<div class="ring" id="ring"><div><small data-i18n="score_label"></small><b id="overall">–</b><small>/ 100</small></div></div>
<span class="level" id="level">–</span><p class="hint" data-i18n="overall_note"></p>
<h2 data-i18n="quick_wins"></h2><div class="wins" id="wins"></div></section>
<section class="card"><h2 data-i18n="bottlenecks"></h2><p class="hint" data-i18n="bottlenecks_hint"></p><div id="rows"></div></section>
</main>
<section class="card try"><h2 data-i18n="try"></h2><p class="hint" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{
title:"Local Marketing Consultant",
subtitle:"A local-presence diagnosis for neighborhood businesses: channel checklist, one honest score ring, and the bottlenecks ranked by what to fix first — private and offline.",
checklist:"Channel checklist",
checklist_hint:"Every channel scored 0–100. Checked means healthy, exclamation means shaky, cross means it is costing customers.",
score_label:"Presence score",
overall_note:"Weighted by channel impact, so a weak Google profile hurts more than a weak sign.",
quick_wins:"Quick wins",
bottlenecks:"Bottlenecks, ranked",
bottlenecks_hint:"Priority = gap × impact ÷ effort. Fix from the top: biggest customer gain for the least work.",
try:"Diagnose your business",
tryhint:"Paste JSON with business and channels (score 0–100, impact and effort 1–10) and diagnose locally.",
analyze:"Diagnose",
ok:"Diagnosis updated.",
err:"Invalid JSON, unknown channel, or values out of range.",
limits:"Honest limits: a local organizer based on scores you provide. It does not read Google, social networks or review sites, and it does not replace a marketing professional who knows your street.",
strong:"strong",
fair:"fair",
weak:"weak",
critical:"critical",
priority:"priority",
gap:"gap",
impact:"impact",
effort:"effort",
score_word:"score",
quick_win:"quick win",
no_quick:"No quick wins — start at the top anyway.",
channel_google_profile:"Google profile",
channel_reviews:"Reviews",
channel_website:"Website",
channel_social:"Social media",
channel_whatsapp:"WhatsApp",
channel_photos:"Photos",
channel_hours:"Opening hours",
channel_local_seo:"Local SEO",
channel_offers:"Offers",
channel_signage:"Storefront signage",
action_google_profile:"Claim and complete the Google profile: category, services and service area.",
action_reviews:"Ask happy customers for reviews and reply to every review within a day.",
action_website:"Put address, hours and a tap-to-call button above the fold on mobile.",
action_social:"Post three times a week: product, people and neighborhood stories.",
action_whatsapp:"Add a WhatsApp catalog and a greeting message with hours and menu.",
action_photos:"Upload 15 bright photos: storefront, interior, team and best sellers.",
action_hours:"Confirm opening hours everywhere, including holidays.",
action_local_seo:"Add neighborhood keywords to titles and keep name, address and phone identical everywhere.",
action_offers:"Publish one clear weekly offer with price and end date.",
action_signage:"Make the storefront sign readable from across the street, day and night."
},
pt:{
title:"Consultor de Marketing Local",
subtitle:"Diagnóstico de presença local para negócios de bairro: checklist de canais, um anel de score honesto e os gargalos ranqueados pelo que corrigir primeiro — privado e offline.",
checklist:"Checklist de canais",
checklist_hint:"Cada canal com nota 0–100. Marcado é saudável, exclamação é instável, xis é o que está custando clientes.",
score_label:"Score de presença",
overall_note:"Ponderado pelo impacto do canal: um perfil fraco no Google pesa mais que um letreiro fraco.",
quick_wins:"Vitórias rápidas",
bottlenecks:"Gargalos ranqueados",
bottlenecks_hint:"Prioridade = lacuna × impacto ÷ esforço. Corrija de cima para baixo: maior ganho de clientes pelo menor trabalho.",
try:"Diagnostique seu negócio",
tryhint:"Cole JSON com business e channels (score 0–100, impact e effort 1–10) e diagnostique localmente.",
analyze:"Diagnosticar",
ok:"Diagnóstico atualizado.",
err:"JSON inválido, canal desconhecido ou valores fora da faixa.",
limits:"Limites honestos: organizador local a partir de notas que você fornece. Ele não lê o Google, redes sociais nem sites de avaliação, e não substitui um profissional de marketing que conhece a sua rua.",
strong:"forte",
fair:"razoável",
weak:"fraco",
critical:"crítico",
priority:"prioridade",
gap:"lacuna",
impact:"impacto",
effort:"esforço",
score_word:"nota",
quick_win:"vitória rápida",
no_quick:"Sem vitórias rápidas — comece pelo topo mesmo assim.",
channel_google_profile:"Perfil no Google",
channel_reviews:"Avaliações",
channel_website:"Site",
channel_social:"Redes sociais",
channel_whatsapp:"WhatsApp",
channel_photos:"Fotos",
channel_hours:"Horários",
channel_local_seo:"SEO local",
channel_offers:"Ofertas",
channel_signage:"Fachada e letreiro",
action_google_profile:"Reivindique e complete o perfil no Google: categoria, serviços e área de atendimento.",
action_reviews:"Peça avaliações a clientes felizes e responda todas em até um dia.",
action_website:"Ponha endereço, horários e botão de ligar visíveis sem rolar no celular.",
action_social:"Publique três vezes por semana: produto, pessoas e histórias do bairro.",
action_whatsapp:"Adicione catálogo no WhatsApp e mensagem de saudação com horários e cardápio.",
action_photos:"Suba 15 fotos claras: fachada, interior, equipe e campeões de venda.",
action_hours:"Confirme os horários em todo lugar, inclusive feriados.",
action_local_seo:"Adicione palavras do bairro aos títulos e mantenha nome, endereço e telefone idênticos em todo lugar.",
action_offers:"Publique uma oferta semanal clara, com preço e data de fim.",
action_signage:"Deixe o letreiro legível do outro lado da rua, de dia e de noite."
},
es:{
title:"Consultor de Marketing Local",
subtitle:"Diagnóstico de presencia local para negocios de barrio: lista de canales, un anillo de puntuación honesto y los cuellos de botella ordenados por qué corregir primero — privado y sin conexión.",
checklist:"Lista de canales",
checklist_hint:"Cada canal con nota 0–100. Marcado es sano, exclamación es inestable, cruz es lo que está costando clientes.",
score_label:"Puntuación de presencia",
overall_note:"Ponderado por el impacto del canal: un perfil débil en Google pesa más que un letrero débil.",
quick_wins:"Victorias rápidas",
bottlenecks:"Cuellos de botella ordenados",
bottlenecks_hint:"Prioridad = brecha × impacto ÷ esfuerzo. Corrige desde arriba: mayor ganancia de clientes por el menor trabajo.",
try:"Diagnostica tu negocio",
tryhint:"Pega JSON con business y channels (score 0–100, impact y effort 1–10) y diagnostica localmente.",
analyze:"Diagnosticar",
ok:"Diagnóstico actualizado.",
err:"JSON no válido, canal desconocido o valores fuera de rango.",
limits:"Límites honestos: organizador local a partir de notas que aportas. No lee Google, redes sociales ni sitios de reseñas, y no sustituye a un profesional de marketing que conoce tu calle.",
strong:"fuerte",
fair:"aceptable",
weak:"débil",
critical:"crítico",
priority:"prioridad",
gap:"brecha",
impact:"impacto",
effort:"esfuerzo",
score_word:"nota",
quick_win:"victoria rápida",
no_quick:"Sin victorias rápidas: empieza por arriba de todos modos.",
channel_google_profile:"Perfil de Google",
channel_reviews:"Reseñas",
channel_website:"Sitio web",
channel_social:"Redes sociales",
channel_whatsapp:"WhatsApp",
channel_photos:"Fotos",
channel_hours:"Horarios",
channel_local_seo:"SEO local",
channel_offers:"Ofertas",
channel_signage:"Fachada y letrero",
action_google_profile:"Reclama y completa el perfil de Google: categoría, servicios y zona de atención.",
action_reviews:"Pide reseñas a clientes felices y responde todas en un día.",
action_website:"Pon dirección, horarios y botón de llamada visibles sin desplazar en el móvil.",
action_social:"Publica tres veces por semana: producto, personas e historias del barrio.",
action_whatsapp:"Añade catálogo de WhatsApp y mensaje de saludo con horarios y menú.",
action_photos:"Sube 15 fotos claras: fachada, interior, equipo y más vendidos.",
action_hours:"Confirma los horarios en todas partes, incluidos festivos.",
action_local_seo:"Añade palabras del barrio a los títulos y mantén nombre, dirección y teléfono idénticos en todas partes.",
action_offers:"Publica una oferta semanal clara, con precio y fecha de fin.",
action_signage:"Haz el letrero legible desde el otro lado de la calle, de día y de noche."
}};
let lang=localStorage.getItem("ara1291-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function mark(s){return s>=70?["","✓"]:s>=45?["mid","!"]:["bad","×"];}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("biz").textContent=data.business;
 document.getElementById("overall").textContent=data.overall.toFixed(2);
 document.getElementById("ring").style.setProperty("--p",data.overall);
 document.getElementById("level").textContent=t[data.level];
 document.getElementById("checks").innerHTML=data.ranking.map(x=>{const m=mark(x.score);
  return '<div class="check"><span class="box '+m[0]+'">'+m[1]+'</span><strong>'+t["channel_"+x.channel]+'</strong><span>'+x.score+'</span></div>';}).join("");
 document.getElementById("wins").innerHTML=data.quick_wins.length
  ? data.quick_wins.map(c=>"<span>"+t["channel_"+c]+"</span>").join("")
  : "<span>"+t.no_quick+"</span>";
 const max=Math.max(...data.ranking.map(x=>x.priority),1);
 document.getElementById("rows").innerHTML=data.ranking.map((x,i)=>
  '<div class="gaprow"><div class="rank">'+(i+1)+'</div><div class="body"><strong>'+t["channel_"+x.channel]+'</strong> '
  +(x.quick_win?'<span class="badge">'+t.quick_win+'</span>':"")
  +"<p>"+t[x.action]+"</p>"
  +'<div class="meta"><span>'+t.priority+' <b>'+x.priority.toFixed(2)+'</b></span><span>'+t.score_word+' <b>'+x.score+'</b></span><span>'+t.gap+' <b>'+x.gap+'</b></span><span>'+t.impact+' <b>'+x.impact+'</b></span><span>'+t.effort+' <b>'+x.effort+'</b></span></div>'
  +'<div class="bar"><i style="width:'+(x.priority/max*100)+'%"></i></div></div></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1291-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/diagnose",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({business:"Horizonte Bakery & Cafe",channels:[{channel:"google_profile",score:42,impact:9,effort:3},{channel:"photos",score:28,impact:7,effort:2},{channel:"reviews",score:35,impact:8,effort:4}]},null,2);
apply();
</script></body></html>
"#;
