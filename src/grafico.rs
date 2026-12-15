//! Gráfico SVG determinístico gerado pelo próprio agente (demo):
//! distribuição de notas NPS e CSAT com o termômetro ao lado.

use crate::nucleo;

pub fn grafico_svg() -> String {
    let r = nucleo::demo_resultado();
    let mut barras = String::new();
    let mut y = 108;
    // NPS 0..10
    barras.push_str(&format!(
        "<text x=\"36\" y=\"{}\" font-size=\"15\" fill=\"#3d2c17\">notas NPS (0–10)</text>\n",
        y - 8
    ));
    for nota in 0..=10i64 {
        let n = r.distribuicao_nps[&nota];
        let cor = match nota {
            0..=6 => "#b5533c",
            7..=8 => "#c9932b",
            _ => "#2e7d6b",
        };
        let largura = 64 * n;
        barras.push_str(&format!(
            "<text x=\"52\" y=\"{}\" font-size=\"13\" fill=\"#3d2c17\" text-anchor=\"end\">{nota}</text>\
             <rect x=\"62\" y=\"{y}\" width=\"{}\" height=\"17\" rx=\"3\" fill=\"{cor}\"/>\
             <text x=\"{}\" y=\"{}\" font-size=\"13\" fill=\"#3d2c17\">{n}</text>\n",
            y + 14,
            largura.max(3),
            72 + largura.max(3),
            y + 14
        ));
        y += 23;
    }
    y += 16;
    barras.push_str(&format!(
        "<text x=\"36\" y=\"{}\" font-size=\"15\" fill=\"#3d2c17\">notas CSAT (1–5)</text>\n",
        y - 8
    ));
    for nota in 1..=5i64 {
        let n = r.distribuicao_csat[&nota];
        let cor = if nota >= 4 { "#2e7d6b" } else if nota == 3 { "#c9932b" } else { "#b5533c" };
        let largura = 64 * n;
        barras.push_str(&format!(
            "<text x=\"52\" y=\"{}\" font-size=\"13\" fill=\"#3d2c17\" text-anchor=\"end\">{nota}</text>\
             <rect x=\"62\" y=\"{y}\" width=\"{}\" height=\"17\" rx=\"3\" fill=\"{cor}\"/>\
             <text x=\"{}\" y=\"{}\" font-size=\"13\" fill=\"#3d2c17\">{n}</text>\n",
            y + 14,
            largura.max(3),
            72 + largura.max(3),
            y + 14
        ));
        y += 23;
    }
    // Termômetro à direita: tubo + bulbo com a temperatura da demo.
    let altura_liquido = 380 * r.temperatura / 100;
    let topo_liquido = 108 + (380 - altura_liquido);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"640\" \
         viewBox=\"0 0 820 640\" font-family=\"Georgia, serif\">\n\
         <rect width=\"820\" height=\"640\" fill=\"#f3ead8\"/>\n\
         <text x=\"36\" y=\"44\" font-size=\"24\" fill=\"#3d2c17\">ARA 667 · termômetro da demo</text>\n\
         <text x=\"36\" y=\"70\" font-size=\"14\" fill=\"#7a6440\">NPS {nps} · CSAT {csat}% · \
         {total} respostas fictícias · temperatura {temperatura}/100</text>\n\
         {barras}\
         <rect x=\"648\" y=\"108\" width=\"54\" height=\"380\" rx=\"27\" fill=\"#fbf7ea\" \
         stroke=\"#8a6d2c\" stroke-width=\"4\"/>\n\
         <rect x=\"656\" y=\"{topo_liquido}\" width=\"38\" height=\"{altura_liquido}\" rx=\"14\" fill=\"#b5533c\"/>\n\
         <circle cx=\"675\" cy=\"516\" r=\"52\" fill=\"#b5533c\" stroke=\"#8a6d2c\" stroke-width=\"4\"/>\n\
         <text x=\"675\" y=\"524\" font-size=\"22\" fill=\"#fff8e6\" text-anchor=\"middle\">{temperatura}°</text>\n\
         <text x=\"675\" y=\"592\" font-size=\"13\" fill=\"#7a6440\" text-anchor=\"middle\">satisfação</text>\n\
         <text x=\"36\" y=\"616\" font-size=\"13\" fill=\"#7a6440\">vermelho = detrator · \
         âmbar = neutro · verde = promotor/satisfeito · cálculo local, nada enviado</text>\n\
         </svg>\n",
        nps = r.nps,
        csat = r.csat,
        total = r.total_respostas,
        temperatura = r.temperatura,
    )
}
