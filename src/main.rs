//! ARA 667 — Pesquisa de Satisfação Automática (CLI + servidor local
//! 127.0.0.1:6670). Nenhuma pesquisa é enviada de verdade: o plano de
//! disparo é simulação local rotulada.

use ara667::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 667 Pesquisa de Satisfação Automática — pesquisas no momento certo da jornada.

Uso: ara667 <comando> [opções]

Comandos:
  demo                          demonstração offline (jornada e respostas fictícias)
  demo --json                   a mesma demo em JSON
  planejar JORNADA.json         plano de disparo por gatilhos da jornada
                                (simulação local: nada é enviado) [--json]
  calcular RESPOSTAS.json       NPS, CSAT, distribuição e comentários por tema
                                [--json]
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             termômetro web em 127.0.0.1:6670
  --version / --help

JORNADA.json:   {\"eventos\":[{\"cliente\":\"Marina\",\"evento\":\"compra_entregue\",\"dia\":-40}]}
                eventos: compra_entregue, atendimento_encerrado,
                primeira_semana_uso, renovacao, cancelamento, visita_loja
RESPOSTAS.json: {\"respostas\":[{\"cliente\":\"Marina\",\"tipo\":\"nps\",\"nota\":10,
                \"comentario\":\"…\"}]}
Demo, testes e CI são 100% offline. Segredos sempre mascarados (••••).
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho)
        .map_err(|e| format!("não li {}: {e}", nucleo::mascarar(caminho)))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = vec![0u8; 1024 * 1024];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    let caminho = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, caminho) {
        ("GET", "/") => responder(
            &mut fluxo,
            "200 OK",
            "text/html; charset=utf-8",
            &web::pagina(),
        ),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara667\",\"nome\":\"Pesquisa de Satisfação Automática\",\"versao\":\"{}\",\"porta\":{}}}",
                nucleo::VERSAO,
                nucleo::PORTA
            ),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"demo\":{}}}", nucleo::demo_json()),
        ),
        ("POST", "/api/calcular") => {
            let resultado = json::parse(&corpo)
                .and_then(|raiz| nucleo::parse_respostas(&raiz))
                .map(|respostas| nucleo::calcular(&respostas));
            match resultado {
                Ok(r) => responder(
                    &mut fluxo,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &format!(
                        "{{\"ok\":true,\"resultado\":{}}}",
                        nucleo::resultado_json(&r)
                    ),
                ),
                Err(e) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"ok\":false,\"erro\":{}}}", json::texto(&e)),
                ),
            }
        }
        ("POST", "/api/planejar") => {
            let resultado = json::parse(&corpo).and_then(|raiz| {
                let config = nucleo::parse_config(&raiz)?;
                let eventos = nucleo::parse_eventos(&raiz)?;
                Ok(nucleo::planejar(&eventos, &config))
            });
            match resultado {
                Ok(disparos) => responder(
                    &mut fluxo,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &format!(
                        "{{\"ok\":true,\"plano\":{}}}",
                        nucleo::disparos_json(&disparos)
                    ),
                ),
                Err(e) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"ok\":false,\"erro\":{}}}", json::texto(&e)),
                ),
            }
        }
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"ok\":false,\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 667 Pesquisa de Satisfação Automática em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    let quer_json = resto.iter().any(|a| a == "--json");
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara667 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            if quer_json {
                println!("{{\"ok\":true,\"demo\":{}}}", nucleo::demo_json());
            } else {
                print!("{}", nucleo::relatorio_demo());
            }
            Ok(())
        }
        "planejar" => {
            let caminho = resto
                .iter()
                .find(|a| !a.starts_with("--"))
                .ok_or("informe o arquivo JORNADA.json")?;
            let raiz = json::parse(&ler_arquivo(caminho)?)?;
            let config = nucleo::parse_config(&raiz)?;
            let eventos = nucleo::parse_eventos(&raiz)?;
            let disparos = nucleo::planejar(&eventos, &config);
            if quer_json {
                println!(
                    "{{\"ok\":true,\"plano\":{}}}",
                    nucleo::disparos_json(&disparos)
                );
            } else {
                println!("Plano de disparo (simulação local — nada foi enviado):");
                for d in &disparos {
                    println!(
                        "  dia {:>3} → disparo dia {:>3} · {:<12} {:<22} {:<10} {}",
                        d.dia_evento,
                        d.dia_disparo,
                        nucleo::mascarar(&d.cliente),
                        d.evento,
                        d.status,
                        if d.status == "suprimido" {
                            format!("({})", d.motivo)
                        } else {
                            format!("[{}] {}", d.tipo.to_uppercase(), d.pergunta)
                        }
                    );
                }
                let agendados = disparos.iter().filter(|d| d.status == "agendado").count();
                println!(
                    "{} eventos · {} pesquisas agendadas · {} suprimidas",
                    disparos.len(),
                    agendados,
                    disparos.len() - agendados
                );
            }
            Ok(())
        }
        "calcular" => {
            let caminho = resto
                .iter()
                .find(|a| !a.starts_with("--"))
                .ok_or("informe o arquivo RESPOSTAS.json")?;
            let raiz = json::parse(&ler_arquivo(caminho)?)?;
            let respostas = nucleo::parse_respostas(&raiz)?;
            let r = nucleo::calcular(&respostas);
            if quer_json {
                println!(
                    "{{\"ok\":true,\"resultado\":{}}}",
                    nucleo::resultado_json(&r)
                );
            } else {
                println!("Respostas: {}", r.total_respostas);
                println!(
                    "NPS {} ({} respostas: {} promotores, {} neutros, {} detratores)",
                    r.nps, r.nps_respostas, r.promotores, r.neutros, r.detratores
                );
                println!(
                    "CSAT {}% ({} respostas, média {:.2}, {} satisfeitos com 4–5)",
                    r.csat, r.csat_respostas, r.csat_media, r.satisfeitos
                );
                println!("Temperatura do termômetro: {}/100", r.temperatura);
                println!("Comentários por tema:");
                for (tema, total, pos, neg) in &r.temas {
                    println!(
                        "  {tema:<14} {total} comentário(s) · {pos} positivo(s) · {neg} negativo(s)"
                    );
                }
            }
            Ok(())
        }
        "grafico" => {
            let destino = resto
                .first()
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {}", nucleo::mascarar(&e));
            ExitCode::from(1)
        }
    }
}
