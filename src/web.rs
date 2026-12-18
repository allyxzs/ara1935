//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1935 — Freezer Meal Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:#f8fafc;
background:radial-gradient(900px 520px at 10% -10%,#34d39933,transparent),radial-gradient(820px 520px at 112% 112%,#34d39926,transparent),#07090d;min-height:100vh}
.wrap{max-width:1180px;margin:auto;padding:22px 18px 40px}
header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill strong{padding:8px 12px;letter-spacing:.08em}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:700;cursor:pointer}
.pill button.on{background:#34d399;color:#111827}
h1{font-size:clamp(30px,5vw,54px);margin:22px 0 6px;line-height:1.05}
.sub{color:#cbd5e1;max-width:760px;line-height:1.6;margin:0}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 24px 60px rgba(0,0,0,.35)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:18px}
.kpi{border-radius:22px;padding:18px;background:linear-gradient(150deg,rgba(255,255,255,.10),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.13)}
.kpi small{color:#a8b3c2;text-transform:uppercase;letter-spacing:.09em;font-weight:700}
.kpi b{display:block;font-size:44px;margin-top:6px;color:#34d399}
h2{margin:0 0 14px;font-size:22px}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;align-items:center;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.055);margin-top:10px;border:1px solid rgba(255,255,255,.07)}
.row .d{color:#a8b3c2}.tag{border-radius:999px;padding:4px 12px;font-weight:800;font-size:13px;background:#34d3992e;color:#34d399;border:1px solid #34d39966}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#0b0f16;color:#f1f5f9;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:#34d399;color:#111827;cursor:pointer;margin-top:12px;font-size:16px}
.note{color:#9fb0c3;font-size:14px;line-height:1.6;margin-top:16px}

.drawer{border:2px solid rgba(255,255,255,.16);border-radius:20px;padding:14px;margin-top:12px;background:linear-gradient(180deg,rgba(255,255,255,.10),rgba(255,255,255,.02))}
.drawer h3{margin:0 0 10px;color:#a8b3c2;font-size:13px;letter-spacing:.14em;text-transform:uppercase}
.packs{display:flex;flex-wrap:wrap;gap:10px}
.pack{flex:1 1 150px;border-radius:14px;padding:12px;background:rgba(52,211,153,.14);border:1px solid rgba(52,211,153,.45)}
.pack b{display:block;font-size:26px;color:#34d399}.pack span{color:#cbd5e1;font-size:13px}
.handle{height:8px;width:120px;margin:12px auto 0;border-radius:99px;background:rgba(255,255,255,.35)}

</style></head><body><div class="wrap">
<header><div class="pill"><strong>ARA 1935</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="kpis">
<div class="kpi"><small data-i18n="k1"></small><b id="k1">–</b></div>
<div class="kpi"><small data-i18n="k2"></small><b id="k2">–</b></div>
<div class="kpi"><small data-i18n="k3"></small><b id="k3">–</b></div></div>
<section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div></section>
<section class="card"><h2 data-i18n="results"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input" spellcheck="false"></textarea><br>
<button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note" role="status"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en":{"try":"Try your own data","run":"Run planner","results":"Results in detail","ok":"Planner updated with your data.","err":"Invalid JSON or values — check the example format.","title":"Freezer Meal Planner","hero":"Freezer drawers — use-first queue","subtitle":"Inventory your freezer packs, see the days each one has left and thaw in the right order. Private, offline, trilingual.","k1":"Packs","k2":"Portions","k3":"Use first","tryhint":"Paste JSON like the example with items (name, category, portions, frozen_days_ago, shelf_days) and plan locally.","limits":"Food-safety note: shelf days are your planning estimates, not a safety guarantee. When in doubt, throw it out, and follow official food-safety guidance for thawing and reheating.","drawer":"Drawer","ok_status":"ok","use_soon":"use soon","expired":"expired"},"pt":{"try":"Teste com seus dados","run":"Rodar planejador","results":"Resultados em detalhe","ok":"Planejador atualizado com seus dados.","err":"JSON ou valores inválidos — confira o formato do exemplo.","title":"Planejador de Refeições do Freezer","hero":"Gavetas do freezer — fila de uso prioritário","subtitle":"Inventarie os pacotes do freezer, veja os dias restantes de cada um e descongele na ordem certa. Privado, offline, trilíngue.","k1":"Pacotes","k2":"Porções","k3":"Usar primeiro","tryhint":"Cole JSON como o exemplo com items (name, category, portions, frozen_days_ago, shelf_days) e planeje localmente.","limits":"Nota de segurança alimentar: os prazos são suas estimativas de planejamento, não garantia de segurança. Na dúvida, descarte, e siga as orientações oficiais para descongelar e reaquecer.","drawer":"Gaveta","ok_status":"ok","use_soon":"usar logo","expired":"vencido"},"es":{"try":"Prueba con tus datos","run":"Ejecutar planificador","results":"Resultados en detalle","ok":"Planificador actualizado con tus datos.","err":"JSON o valores no válidos — revisa el formato del ejemplo.","title":"Planificador de Comidas del Congelador","hero":"Cajones del congelador — fila de uso prioritario","subtitle":"Inventaría los paquetes del congelador, mira los días que le quedan a cada uno y descongela en el orden correcto. Privado, sin conexión, trilingüe.","k1":"Paquetes","k2":"Porciones","k3":"Usar primero","tryhint":"Pega JSON como el ejemplo con items (name, category, portions, frozen_days_ago, shelf_days) y planifica localmente.","limits":"Nota de seguridad alimentaria: los plazos son tus estimaciones de planificación, no una garantía de seguridad. Ante la duda, deséchalo, y sigue las indicaciones oficiales para descongelar y recalentar.","drawer":"Cajón","ok_status":"ok","use_soon":"usar pronto","expired":"vencido"}};
let lang=localStorage.getItem("ara1935-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 ["k1","k2","k3"].forEach((k,i)=>document.getElementById(k).textContent=data.kpis[i]);
 document.getElementById("hero").innerHTML=heroHTML(data.rows,t);
 document.getElementById("rows").innerHTML=data.rows.map(r=>
  '<div class="row"><strong>'+esc(r.name)+'</strong><span class="d">'+esc(r.detail)+'</span><span class="tag">'+esc(t[r.tag]||r.tag)+'</span></div>').join("");}

function heroHTML(rows,t){const groups=[rows.slice(0,2),rows.slice(2,4),rows.slice(4)];
 return groups.map((g,i)=>'<div class="drawer"><h3>'+esc(t.drawer)+" "+(i+1)+'</h3><div class="packs">'+
  g.map(r=>'<div class="pack"><strong>'+esc(r.name)+'</strong><b>'+r.value+'</b><span>'+esc(t[r.tag]||r.tag)+'</span></div>').join("")+
  '</div><div class="handle"></div></div>').join("");}

document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1935-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{
 const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw new Error(await r.text()); data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({"items": [{"name": "Tomato sauce", "category": "sauce", "portions": 4, "frozen_days_ago": 30, "shelf_days": 120}, {"name": "Chicken portions", "category": "protein", "portions": 6, "frozen_days_ago": 80, "shelf_days": 90}, {"name": "Frozen peas", "category": "vegetable", "portions": 8, "frozen_days_ago": 20, "shelf_days": 180}]},null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();}).catch(()=>apply());
apply();
</script></body></html>
"#;
