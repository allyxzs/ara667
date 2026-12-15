//! UI-objeto do ARA 667: um termômetro gigante de satisfação de
//! feira — tubo de vidro com líquido que sobe até a temperatura
//! calculada, bulbo redondo, escala com carinhas (da detratora à
//! promotora), placa de madeira e, ao lado, a prancheta da jornada
//! com os disparos agendados/suprimidos e os comentários por tema.
//! HTML/CSS/JS inline, sem CDN; o JS chama POST /api/calcular.

use crate::nucleo;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Carinha SVG simples: boca de arco para cima/baixo conforme a nota.
fn carinha(nota: i64, rotulo: &str) -> String {
    let (cor, boca) = match nota {
        0..=2 => ("#b5533c", "M14 30 Q22 22 30 30"),
        3..=4 => ("#c96a3b", "M14 29 Q22 25 30 29"),
        5..=6 => ("#c9932b", "M14 28 L30 28"),
        7..=8 => ("#7d9b4a", "M14 25 Q22 32 30 25"),
        _ => ("#2e7d6b", "M13 24 Q22 34 31 24"),
    };
    format!(
        "<figure class=\"carinha\"><svg width=\"44\" height=\"44\" viewBox=\"0 0 44 44\">\
         <circle cx=\"22\" cy=\"22\" r=\"19\" fill=\"#fbf4e2\" stroke=\"{cor}\" stroke-width=\"3\"/>\
         <circle cx=\"15\" cy=\"18\" r=\"2.6\" fill=\"#3d2c17\"/>\
         <circle cx=\"29\" cy=\"18\" r=\"2.6\" fill=\"#3d2c17\"/>\
         <path d=\"{boca}\" fill=\"none\" stroke=\"#3d2c17\" stroke-width=\"2.6\" stroke-linecap=\"round\"/>\
         </svg><figcaption>{rotulo}</figcaption></figure>"
    )
}

pub fn pagina() -> String {
    let r = nucleo::demo_resultado();
    let disparos = nucleo::demo_disparos();
    let dados = nucleo::demo_json().replace('<', "\\u003c");
    let carinhas: String = [
        (0, "0–2 detrator"),
        (4, "3–4"),
        (6, "5–6"),
        (8, "7–8 neutro"),
        (10, "9–10 promotor"),
    ]
    .iter()
    .map(|(nota, rotulo)| carinha(*nota, rotulo))
    .collect();
    let linhas_disparo: String = disparos
        .iter()
        .map(|d| {
            let selo = if d.status == "agendado" {
                format!("<span class=\"selo ok\">{} · dia {}</span>", d.tipo.to_uppercase(), d.dia_disparo)
            } else {
                "<span class=\"selo nao\">suprimida</span>".to_string()
            };
            format!(
                "<li>{selo} <strong>{}</strong> · {} <small>{}</small></li>",
                esc(&nucleo::mascarar(&d.cliente)),
                esc(&d.evento.replace('_', " ")),
                esc(&d.motivo)
            )
        })
        .collect();
    let linhas_tema: String = r
        .temas
        .iter()
        .map(|(tema, total, pos, neg)| {
            format!(
                "<li><strong>{}</strong> — {total} comentário(s) · \
                 <span class=\"pos\">{pos} positivo(s)</span> · \
                 <span class=\"neg\">{neg} negativo(s)</span></li>",
                esc(tema)
            )
        })
        .collect();
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 667 · Pesquisa de Satisfação Automática</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{ margin:0; font-family: Georgia, "Times New Roman", serif; color:#3d2c17;
    background: repeating-linear-gradient(0deg,#4a3b2a 0 52px,#443625 52px 104px);
    padding:24px 14px 44px; }}
  .feira {{ max-width:1060px; margin:0 auto; }}
  .placa {{ text-align:center; color:#f0e2c4; }}
  .placa h1 {{ margin:0; font-size:30px; font-weight:normal; letter-spacing:.03em; }}
  .placa p {{ margin:4px 0 0; font-style:italic; color:#d8c49a; font-size:15px; }}
  .cena {{ display:grid; grid-template-columns:340px 1fr; gap:22px; margin-top:20px; align-items:start; }}
  /* ---- termômetro gigante ---- */
  .termometro {{ background:linear-gradient(180deg,#8a5a33,#6f4525); border:4px solid #4a2d15;
    border-radius:170px 170px 18px 18px; padding:30px 26px 24px; text-align:center;
    box-shadow:0 18px 36px rgba(0,0,0,.5), inset 0 0 0 4px rgba(255,255,255,.08); }}
  .termometro h2 {{ margin:0 0 4px; color:#f0e2c4; font-size:17px; font-weight:normal;
    letter-spacing:.14em; }}
  .leitura {{ font-family:ui-monospace,Menlo,monospace; color:#ffe9a8; font-size:15px; margin-bottom:14px; }}
  .tubo-area {{ display:flex; justify-content:center; gap:14px; align-items:stretch; }}
  .escala {{ display:flex; flex-direction:column; justify-content:space-between;
    font-family:ui-monospace,Menlo,monospace; font-size:11px; color:#e6d3a8;
    padding:6px 0 64px; text-align:right; }}
  .tubo {{ width:54px; height:380px; border:4px solid #d8c49a; border-bottom:none;
    border-radius:27px 27px 0 0; background:linear-gradient(90deg,#e8e2d2,#fbf7ea 45%,#e8e2d2);
    position:relative; overflow:hidden; margin:0 auto; }}
  .liquido {{ position:absolute; left:8px; right:8px; bottom:0; height:{temperatura}%;
    background:linear-gradient(180deg,#e08a3c,#b5533c 55%,#8e2f2f);
    border-radius:14px 14px 0 0; transition:height .8s ease; }}
  .liquido::after {{ content:""; position:absolute; top:0; bottom:0; left:7px; width:8px;
    background:rgba(255,255,255,.45); border-radius:4px; }}
  .bulbo {{ width:104px; height:104px; margin:-14px auto 0; border-radius:50%;
    border:4px solid #d8c49a; position:relative; z-index:1;
    background:radial-gradient(circle at 36% 32%,#e08a3c,#b5533c 58%,#8e2f2f);
    box-shadow:0 10px 20px rgba(0,0,0,.4); }}
  .bulbo span {{ position:absolute; inset:0; display:flex; align-items:center; justify-content:center;
    font-family:ui-monospace,Menlo,monospace; font-size:21px; color:#fff8e6; }}
  .carinhas {{ display:flex; justify-content:space-between; margin-top:16px; }}
  .carinha {{ margin:0; text-align:center; }}
  .carinha figcaption {{ font-family:ui-monospace,Menlo,monospace; font-size:9.5px;
    color:#e6d3a8; margin-top:2px; }}
  .placar {{ display:flex; gap:12px; margin-top:16px; }}
  .placar div {{ flex:1; background:#fbf4e2; border:2px solid #4a2d15; border-radius:6px;
    padding:8px 4px; }}
  .placar b {{ display:block; font-size:24px; font-weight:normal; }}
  .placar small {{ font-family:ui-monospace,Menlo,monospace; font-size:10px;
    letter-spacing:.1em; color:#7a6440; }}
  /* ---- prancheta ---- */
  .prancheta {{ background:repeating-linear-gradient(0deg,#fbf4e2 0 27px,#f3ead2 27px 28px);
    border:1px solid #d8c49a; border-top:14px solid #8a5a33; border-radius:4px;
    padding:18px 22px; box-shadow:0 12px 26px rgba(0,0,0,.45); }}
  .prancheta h2 {{ margin:6px 0 8px; font-size:18px; font-weight:normal; }}
  .prancheta ul {{ margin:0 0 14px; padding-left:18px; font-size:14.5px; line-height:1.65; }}
  .prancheta small {{ color:#7a6440; font-style:italic; }}
  .selo {{ font-family:ui-monospace,Menlo,monospace; font-size:10.5px; letter-spacing:.06em;
    color:#fff8e6; padding:2px 8px; border-radius:9px; }}
  .selo.ok {{ background:#2e7d6b; }} .selo.nao {{ background:#b5533c; }}
  .pos {{ color:#2e7d6b; }} .neg {{ color:#b5533c; }}
  .colar textarea {{ width:100%; min-height:96px; font-family:ui-monospace,Menlo,monospace;
    font-size:12.5px; padding:10px; border:1px solid #cbbf9c; background:#fffdf4; color:#3d2c17; }}
  .colar button {{ font-family:inherit; font-size:14.5px; cursor:pointer; padding:9px 18px;
    margin-top:10px; border:2px solid #4a2d15; border-radius:4px; background:#c9932b; color:#2b1d0e; }}
  .erro {{ color:#a31621; font-size:14px; margin-left:10px; }}
  .rodape {{ text-align:center; color:#c9b18a; font-size:13px; margin-top:18px; font-style:italic; }}
  @media (max-width:840px) {{ .cena {{ grid-template-columns:1fr; }} }}
</style>
</head>
<body>
<div class="feira">
  <div class="placa">
    <h1>ARA 667 · Pesquisa de Satisfação Automática</h1>
    <p>o termômetro gigante pergunta no momento certo da jornada — e nada é enviado de verdade</p>
  </div>
  <div class="cena">
    <section class="termometro" aria-label="termômetro gigante de satisfação">
      <h2>SATISFAÇÃO</h2>
      <p class="leitura" id="leitura">temperatura {temperatura}/100 · demo local</p>
      <div class="tubo-area">
        <div class="escala"><span>100</span><span>75</span><span>50</span><span>25</span><span>0</span></div>
        <div>
          <div class="tubo"><div class="liquido" id="liquido"></div></div>
          <div class="bulbo"><span id="bulbo">{temperatura}°</span></div>
        </div>
        <div class="escala" style="text-align:left"><span>promotor</span><span></span><span>neutro</span><span></span><span>detrator</span></div>
      </div>
      <div class="carinhas">{carinhas}</div>
      <div class="placar">
        <div><b id="nps">{nps}</b><small>NPS</small></div>
        <div><b id="csat">{csat}%</b><small>CSAT</small></div>
        <div><b id="total">{total}</b><small>RESPOSTAS</small></div>
      </div>
    </section>
    <section class="prancheta">
      <h2>Prancheta da jornada — plano de disparo (simulação)</h2>
      <ul id="disparos">{linhas_disparo}</ul>
      <h2>Comentários por tema</h2>
      <ul id="temas">{linhas_tema}</ul>
      <div class="colar">
        <h2>Calcular com suas respostas</h2>
        <p style="font-size:14px;color:#5a4632">Cole o JSON local
          (<code>{{"respostas":[{{"tipo":"nps","nota":10,"comentario":"…"}}]}}</code>)
          e o termômetro se mexe. Nada sai desta máquina.</p>
        <textarea id="entrada" aria-label="JSON das respostas"></textarea>
        <button id="calcular" type="button">medir a temperatura</button>
        <span class="erro" id="erro"></span>
      </div>
    </section>
  </div>
  <p class="rodape">127.0.0.1:6670 · gatilhos e cálculo locais · nenhuma pesquisa enviada de verdade · segredos mascarados</p>
</div>
<script>
const INICIAL = {dados};
const $ = (id) => document.getElementById(id);
function esc(s){{ const d=document.createElement("div"); d.textContent=s; return d.innerHTML; }}
function desenhar(r){{
  $("liquido").style.height = r.temperatura + "%";
  $("bulbo").textContent = r.temperatura + "°";
  $("leitura").textContent = "temperatura " + r.temperatura + "/100 · " +
    r.promotores + " promotores · " + r.detratores + " detratores";
  $("nps").textContent = r.nps;
  $("csat").textContent = r.csat + "%";
  $("total").textContent = r.total_respostas;
  $("temas").innerHTML = r.temas.map(t =>
    "<li><strong>" + esc(t.tema) + "</strong> — " + t.total + " comentário(s) · " +
    '<span class="pos">' + t.positivos + ' positivo(s)</span> · ' +
    '<span class="neg">' + t.negativos + " negativo(s)</span></li>").join("");
}}
$("calcular").addEventListener("click", async () => {{
  $("erro").textContent = "";
  let corpo;
  try {{ corpo = JSON.parse($("entrada").value); }}
  catch (e) {{ $("erro").textContent = "JSON inválido: " + e.message; return; }}
  const r = await fetch("/api/calcular", {{ method:"POST",
    headers:{{ "content-type":"application/json" }}, body: JSON.stringify(corpo) }});
  const dados = await r.json();
  if (!r.ok) {{ $("erro").textContent = dados.erro || "erro ao calcular"; return; }}
  desenhar(dados.resultado);
}});
desenhar(INICIAL.resultado);
</script>
</body>
</html>
"#,
        temperatura = r.temperatura,
        nps = r.nps,
        csat = r.csat,
        total = r.total_respostas,
        carinhas = carinhas,
        linhas_disparo = linhas_disparo,
        linhas_tema = linhas_tema,
        dados = dados,
    )
}
