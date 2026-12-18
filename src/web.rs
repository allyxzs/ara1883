//! Local HTTP server on 127.0.0.1 only (std TcpListener).
use crate::nucleo::{analyze_text, demo_result};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 18830;

pub fn page_html() -> &'static str {
    PAGE_HTML
}

const PAGE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1883 — Event Transport Planner</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(1000px 600px at 80% -10%,#e879f933,transparent),#070b14;color:#e5e7eb}
main{max-width:1080px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;justify-content:space-between;gap:16px;flex-wrap:wrap;align-items:flex-start}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.kicker{color:#e879f9;font-weight:800;letter-spacing:.18em}
.sub{color:#cbd5e1;max-width:640px;line-height:1.5}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button,.btn{background:#ffffff14;color:#fff;border:1px solid #ffffff33;border-radius:999px;padding:9px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:#e879f9;color:#111827}.btn.primary{background:#e879f9;color:#111827;border:0}
.card{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:24px;padding:20px;margin-top:18px;backdrop-filter:blur(10px)}
.chip{background:#0f172acc;border:1px solid #e879f988;border-radius:999px;padding:7px 12px;font-size:13px;font-weight:700}
.hero{min-height:210px}
.hero-items{display:grid;grid-template-columns:repeat(auto-fit,minmax(120px,1fr));gap:14px}
.gate{position:relative;height:150px;border-radius:18px;background:linear-gradient(180deg,#1e293b,#0f172a);border:1px solid #e879f9;padding:12px;overflow:hidden}
.gate:before,.gate:after{content:"";position:absolute;top:58px;width:52%;height:10px;border-radius:6px;background:#e879f9;transform-origin:left center;animation:arm 2.6s ease-in-out infinite alternate}
.gate:before{left:8px;transform:rotate(-24deg)}.gate:after{right:8px;transform-origin:right center;transform:rotate(24deg);animation-delay:.7s}
@keyframes arm{from{opacity:.45}to{opacity:1}}
.gate b{position:absolute;bottom:12px;left:12px;right:12px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px}
.row{text-align:left;background:#ffffff0d;border:1px solid #ffffff22;border-radius:20px;padding:16px;color:#fff;cursor:pointer;width:100%}
.row b{font-size:17px}.big{font-size:38px;font-weight:900;color:#e879f9;line-height:1.1}
.bar{height:10px;background:#ffffff1a;border-radius:99px;overflow:hidden;margin:10px 0}.bar i{display:block;height:100%;background:linear-gradient(90deg,#e879f9,#fff)}
.pill{border-radius:999px;padding:3px 10px;font-size:12px;font-weight:800;background:#ffffff1a}
.good{color:#4ade80}.warn{color:#facc15}.bad{color:#f87171}
textarea{width:100%;min-height:130px;background:#020617;color:#e2e8f0;border:1px solid #ffffff2a;border-radius:16px;padding:12px}
footer{color:#94a3b8;margin-top:22px}pre{white-space:pre-wrap;word-break:break-word}
</style></head><body><main>
<header><div><div class="kicker">ARA 1883</div><h1 id="title"></h1><p class="sub" id="subtitle"></p></div>
<div><div id="langLabel" style="margin-bottom:6px;color:#94a3b8"></div><div class="langs">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></div></header>
<section class="card"><h2 id="heroLabel"></h2><div class="hero"><div class="hero-items" id="heroItems"></div></div></section>
<section class="card"><div style="display:flex;gap:10px;flex-wrap:wrap">
<button class="btn primary" id="demoBtn"></button><button class="btn" id="analyzeBtn"></button></div>
<h2 id="resultsLabel"></h2><div class="grid" id="rows"></div>
<h3 id="totalLabel"></h3><pre id="summary"></pre>
<h3 id="detailLabel"></h3><p id="detail"></p></section>
<section class="card"><h2 id="inputLabel"></h2><textarea id="input"></textarea></section>
<footer id="footer"></footer></main>
<script>
const I18N = {
en: {title:"Event Transport Planner",subtitle:"How fast can the crowd actually leave? Gate throughput, clearance and surge lanes.",hero:"Crowd flow gates",demo:"Run demo",analyze:"Analyze sample",results:"Results",detail:"Detail",pick:"Select an item to see its detail.",total:"Summary",good:"good",warn:"attention",bad:"critical",input:"Sample input (JSON)",footer:"Local only on 127.0.0.1 — no cloud, no telemetry.",langLabel:"Language"},
pt: {title:"Event Transport Planner",subtitle:"Quão rápido a multidão consegue sair de verdade? Vazão dos portões, escoamento e faixas extras.",hero:"Portões de fluxo da multidão",demo:"Rodar demonstração",analyze:"Analisar exemplo",results:"Resultados",detail:"Detalhe",pick:"Selecione um item para ver o detalhe.",total:"Resumo",good:"bom",warn:"atenção",bad:"crítico",input:"Entrada de exemplo (JSON)",footer:"Só local em 127.0.0.1 — sem nuvem, sem telemetria.",langLabel:"Idioma"},
es: {title:"Event Transport Planner",subtitle:"¿Qué tan rápido puede salir realmente la multitud? Caudal de puertas, despeje y carriles extra.",hero:"Puertas de flujo de la multitud",demo:"Ejecutar demostración",analyze:"Analizar ejemplo",results:"Resultados",detail:"Detalle",pick:"Selecciona un elemento para ver su detalle.",total:"Resumen",good:"bueno",warn:"atención",bad:"crítico",input:"Entrada de ejemplo (JSON)",footer:"Solo local en 127.0.0.1 — sin nube, sin telemetría.",langLabel:"Idioma"}
};
const SAMPLE = {"gates": [{"name": "North Gate", "per_min": 420, "crowd": 18000, "open_min": 90, "mode": "metro"}, {"name": "South Gate", "per_min": 300, "crowd": 12600, "open_min": 90, "mode": "bus"}, {"name": "East Gate", "per_min": 180, "crowd": 7200, "open_min": 60, "mode": "walk"}, {"name": "West Gate", "per_min": 240, "crowd": 8400, "open_min": 75, "mode": "tram"}, {"name": "VIP Gate", "per_min": 90, "crowd": 2700, "open_min": 45, "mode": "taxi"}]};
let lang = localStorage.getItem("ara1883-lang") || "en";
if(!I18N[lang]) lang = "en";
let data = null;
function t(k){return I18N[lang][k];}
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  title.textContent = t("title"); subtitle.textContent = t("subtitle");
  heroLabel.textContent = t("hero"); demoBtn.textContent = t("demo");
  analyzeBtn.textContent = t("analyze"); resultsLabel.textContent = t("results");
  detailLabel.textContent = t("detail"); totalLabel.textContent = t("total");
  inputLabel.textContent = t("input"); footer.textContent = t("footer");
  langLabel.textContent = t("langLabel");
  document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on", b.dataset.lang===lang));
  const jn=document.getElementById("journalNote"); if(jn) jn.textContent=t("subtitle");
  render();
}
function render(){
  const hero=document.getElementById("heroItems"); hero.innerHTML="";
  const rows=document.getElementById("rows"); rows.innerHTML="";
  if(!data){ detail.textContent=t("pick"); return; }
  const max=Math.max(...data.rows.map(r=>Math.abs(r.value)),1);
  data.rows.forEach(r=>{
    const c=document.createElement("span");
    c.className = "gate";
    c.textContent = r.label;
    if("gates"==="gates") c.innerHTML="<b>"+r.label+"</b>";
    hero.appendChild(c);
    const b=document.createElement("button"); b.className="row";
    b.innerHTML="<b>"+r.label+"</b><div class='big'>"+r.value+"</div>"+
      "<div class='bar'><i style='width:"+Math.round(Math.abs(r.value)/max*100)+"%'></i></div>"+
      "<span class='pill "+r.status+"'>"+t(r.status)+"</span><p>"+r.detail+"</p>";
    b.onclick=()=>{detail.textContent=r.label+" — "+r.detail;};
    rows.appendChild(b);
  });
  summary.textContent = data.summary;
}
async function load(url,opts){ const r=await fetch(url,opts); data=await r.json(); render(); }
demoBtn.onclick=()=>load("/api/demo");
analyzeBtn.onclick=()=>load("/api/surge",{method:"POST",headers:{"Content-Type":"application/json"},body:input.value});
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{
  lang=b.dataset.lang; localStorage.setItem("ara1883-lang",lang); applyLang();
});
input.value=JSON.stringify(SAMPLE,null,2);
applyLang(); load("/api/demo");
</script></body></html>
"##;

/// Pure request handler: (status, content-type, body).
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE_HTML.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara1883\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => (200, "application/json", demo_result().to_json()),
        ("POST", "/api/surge") => match analyze_text(body) {
            Ok(res) => (200, "application/json", res.to_json()),
            Err(e) => (400, "text/plain", e),
        },
        _ => (404, "text/plain", "not found".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1883 at http://127.0.0.1:{PORTA}");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 65536];
        let read = stream.read(&mut buf).unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = request.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (status, content_type, payload) = handle(method, path, body);
        let response = format!(
            "HTTP/1.1 {status} OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        );
        let _ = stream.write_all(response.as_bytes());
    }
    Ok(())
}
