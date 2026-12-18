use crate::json::{self, esc};
use crate::nucleo::{analisar, demo_request, Resultado};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19150;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1915 — Sauce Emulsion Lab</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#34d39933,transparent),radial-gradient(820px 520px at 112% 112%,#a3e6352b,transparent),#070b14;color:#eef4fb}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#34d399,#a3e635);color:#0a0e16}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px;line-height:1.08}.sub{color:#a9bccd;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:30px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0;margin-top:20px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #34d399}
.row small{color:#a9bccd;flex-basis:100%}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050a12;color:#eef4fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#34d399,#a3e635);color:#0a0e16;cursor:pointer;margin-top:12px}
.note{color:#93a7ba;font-size:14px;line-height:1.55;margin-top:14px}
.hero{display:grid;grid-template-columns:minmax(220px,340px) 1fr;gap:22px;align-items:center}
.swirl{position:relative;width:min(320px,80vw);aspect-ratio:1;margin:auto;border-radius:50%;background:conic-gradient(from 20deg,#34d399,#a3e635,transparent 55%,#34d399 78%,transparent);animation:spin 14s linear infinite;box-shadow:0 0 60px #34d39955}
.swirl:before{content:"";position:absolute;inset:14%;border-radius:50%;background:conic-gradient(from 200deg,#a3e635,transparent 60%,#34d399);opacity:.85}
.swirl:after{content:"";position:absolute;inset:34%;border-radius:50%;background:#070b14;border:2px solid #34d399}
@keyframes spin{to{transform:rotate(360deg)}}
.bigpct{font-size:clamp(48px,8vw,84px);font-weight:800;line-height:1;color:#34d399}
@media(max-width:700px){.hero{grid-template-columns:1fr}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1915</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="hero"></h2>
<div class="hero"><div class="swirl" role="img" aria-label="emulsion swirl"></div><div><div class="bigpct" id="hero-pct">–</div><p class="note" id="hero-label"></p></div></div>
<h2 data-i18n="results"></h2><p class="note"><strong id="headline">–</strong></p><div id="rows"></div></section>
<div class="kpis"><div class="kpi"><span data-i18n="k1"></span><b id="k1">–</b></div><div class="kpi"><span data-i18n="k2"></span><b id="k2">–</b></div><div class="kpi"><span data-i18n="k3"></span><b id="k3">–</b></div><div class="kpi"><span data-i18n="k4"></span><b id="k4">–</b></div></div>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en":{"title":"Sauce Emulsion Lab","subtitle":"Vinaigrettes, dressings and pan sauces: ratio, stability and rescue — private and offline.","hero":"Whisk emulsion swirl","results":"Lab bench notes","try":"Run your emulsion","tryhint":"Paste JSON like the example (oil_ml, acid_ml, emulsifier, whisk_min, temp_c) and test locally.","run":"Whisk it","ok":"Emulsion analysed.","err":"Invalid JSON or values.","limits":"Honest limits: kitchen heuristic, not food science. Raw yolk carries salmonella risk; refrigerate and eat within a few days.","k1":"Stability","k2":"Oil : acid","k3":"Droplet size","k4":"Max oil held"},"pt":{"title":"Laboratório de Emulsões","subtitle":"Vinagretes, molhos e molhos de frigideira: razão, estabilidade e resgate — privado e offline.","hero":"Redemoinho do fouet","results":"Notas da bancada","try":"Teste sua emulsão","tryhint":"Cole JSON como o exemplo (oil_ml, acid_ml, emulsifier, whisk_min, temp_c) e teste localmente.","run":"Bater","ok":"Emulsão analisada.","err":"JSON ou valores inválidos.","limits":"Limites honestos: heurística de cozinha, não ciência de alimentos. Gema crua tem risco de salmonela; refrigere e consuma em poucos dias.","k1":"Estabilidade","k2":"Óleo : ácido","k3":"Gotícula","k4":"Óleo máximo"},"es":{"title":"Laboratorio de Emulsiones","subtitle":"Vinagretas, aderezos y salsas de sartén: razón, estabilidad y rescate — privado y sin conexión.","hero":"Remolino del batidor","results":"Notas del laboratorio","try":"Prueba tu emulsión","tryhint":"Pega JSON como el ejemplo (oil_ml, acid_ml, emulsifier, whisk_min, temp_c) y prueba localmente.","run":"Batir","ok":"Emulsión analizada.","err":"JSON o valores no válidos.","limits":"Límites honestos: heurística de cocina, no ciencia de alimentos. La yema cruda conlleva riesgo de salmonela; refrigera y consume en pocos días.","k1":"Estabilidad","k2":"Aceite : ácido","k3":"Gota","k4":"Aceite máximo"}};
let lang=localStorage.getItem("ara1915-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function el(id){return document.getElementById(id);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n]||"";});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 if(data)render();}
function render(){var d=data;
 el("headline").textContent=d.headline;
 el("hero-pct").textContent=Math.round(d.hero_pct)+"%";
 el("hero-label").textContent=d.hero_label;
 for(var i=0;i<4;i++)el("k"+(i+1)).textContent=d.kpi_values[i];
 
 el("rows").innerHTML=d.rows.map(function(r){return '<div class="row"><strong>'+r.label+'</strong><span>'+r.value+'</span>'+(r.note?'<small>'+r.note+'</small>':"")+'</div>';}).join("");}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1915-lang",lang);apply();};});
el("run").onclick=async function(){try{var r=await fetch("/api/emulsion",{method:"POST",headers:{"Content-Type":"application/json"},body:el("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); el("msg").textContent=I18N[lang].ok;}
 catch(e){el("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});
el("input").value=JSON.stringify({"oil_ml": 180, "acid_ml": 60, "emulsifier": "mustard", "whisk_min": 3, "temp_c": 20},null,2);
apply();
</script></body></html>
"##;

pub fn result_json(res: &Resultado) -> String {
    let kpis: Vec<String> = res
        .kpi_values
        .iter()
        .map(|k| format!("\"{}\"", esc(k)))
        .collect();
    let rows: Vec<String> = res
        .rows
        .iter()
        .map(|(l, v, note)| {
            format!(
                "{{\"label\":\"{}\",\"value\":\"{}\",\"note\":\"{}\"}}",
                esc(l),
                esc(v),
                esc(note)
            )
        })
        .collect();
    format!(
        "{{\"headline\":\"{}\",\"hero_pct\":{:.1},\"hero_label\":\"{}\",\"kpi_values\":[{}],\"rows\":[{}]}}",
        esc(&res.headline),
        res.hero_pct,
        esc(&res.hero_label),
        kpis.join(","),
        rows.join(",")
    )
}

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code,
        ctype,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1915 Sauce Emulsion Lab at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let raw = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = raw.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let line = head.lines().next().unwrap_or("");
        let mut it = line.split_whitespace();
        let method = it.next().unwrap_or("");
        let path = it.next().unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(
                &mut stream,
                200,
                "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1915\",\"porta\":{}}}", PORT),
            ),
            ("GET", "/api/demo") => match analisar(&demo_request()) {
                Ok(res) => respond(&mut stream, 200, "application/json", &result_json(&res)),
                Err(e) => respond(&mut stream, 500, "application/json", &format!("{{\"error\":\"{}\"}}", esc(&e))),
            },
            ("POST", "/api/emulsion") => {
                let parsed = json::parse(body).and_then(|req| analisar(&req));
                match parsed {
                    Ok(res) => respond(&mut stream, 200, "application/json", &result_json(&res)),
                    Err(e) => respond(&mut stream, 400, "application/json", &format!("{{\"error\":\"{}\"}}", esc(&e))),
                }
            }
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
