use ara667::{grafico, json, nucleo, web};

#[test]
fn demo_valores_conferidos() {
    let r = nucleo::demo_resultado();
    assert_eq!(r.total_respostas, 10);
    assert_eq!(r.nps, 40);
    assert_eq!(r.promotores, 3);
    assert_eq!(r.neutros, 1);
    assert_eq!(r.detratores, 1);
    assert_eq!(r.csat, 60);
    assert_eq!(r.satisfeitos, 3);
    assert!((r.csat_media - 3.80).abs() < 0.001);
    assert_eq!(r.temperatura, 65);
    let d = nucleo::demo_json();
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
    assert!(d.contains("\"enviado\":false"), "{d}");
}

#[test]
fn plano_respeita_cooldown_e_momento_certo() {
    let disparos = nucleo::demo_disparos();
    assert_eq!(disparos.len(), 9);
    let agendados: Vec<_> = disparos.iter().filter(|d| d.status == "agendado").collect();
    assert_eq!(agendados.len(), 4);
    // Marina: compra entregue agenda CSAT no dia seguinte; renovação
    // agenda NPS depois do cooldown; o meio é suprimido.
    let marina: Vec<_> = disparos.iter().filter(|d| d.cliente == "Marina").collect();
    assert_eq!(marina[0].status, "agendado");
    assert_eq!(marina[0].dia_disparo, -39);
    assert_eq!(marina[1].status, "suprimido");
    assert!(marina[1].motivo.contains("cooldown"));
    assert_eq!(marina[3].status, "agendado");
    assert_eq!(marina[3].tipo, "nps");
    assert_eq!(marina[3].dia_disparo, 0);
}

#[test]
fn teto_por_cliente_suprime() {
    let eventos: Vec<nucleo::EventoJornada> = (0..6)
        .map(|i| nucleo::EventoJornada {
            cliente: "Ana".to_string(),
            evento: "visita_loja".to_string(),
            dia: i * 40,
        })
        .collect();
    let disparos = nucleo::planejar(&eventos, &nucleo::Config::default());
    let agendados = disparos.iter().filter(|d| d.status == "agendado").count();
    assert_eq!(agendados, 4);
    assert!(disparos[4].motivo.contains("teto"));
}

#[test]
fn nps_e_csat_casos_extremos() {
    assert_eq!(nucleo::calcular_nps(&[10, 10, 9]).0, 100);
    assert_eq!(nucleo::calcular_nps(&[0, 1, 2]).0, -100);
    assert_eq!(nucleo::calcular_nps(&[7, 8]).0, 0);
    assert_eq!(nucleo::calcular_csat(&[5, 4, 1]).0, 67);
    assert_eq!(nucleo::calcular_csat(&[]).0, 0);
}

#[test]
fn comentarios_classificados_por_tema_e_sentimento() {
    assert_eq!(
        nucleo::classificar_comentario("A entrega atrasou, péssimo"),
        ("entrega".to_string(), "negativo".to_string())
    );
    assert_eq!(
        nucleo::classificar_comentario("Suporte excelente, responderam rápido"),
        ("atendimento".to_string(), "positivo".to_string())
    );
    assert_eq!(
        nucleo::classificar_comentario("Tudo normal por aqui"),
        ("geral".to_string(), "neutro".to_string())
    );
    let r = nucleo::demo_resultado();
    assert_eq!(r.temas[0].0, "atendimento");
    assert_eq!(r.temas[0].1, 3);
}

#[test]
fn segredos_mascarados_na_demo() {
    let d = nucleo::demo_json();
    assert!(!d.contains("marina@exemplo.com"), "e-mail vazou: {d}");
    assert!(d.contains("•••@•••"), "{d}");
    assert_eq!(nucleo::mascarar("token=abc123 ok"), "token=•••• ok");
}

#[test]
fn entradas_invalidas_dao_erro() {
    let raiz = json::parse(r#"{"eventos":[{"cliente":"Ana","evento":"voou","dia":0}]}"#).unwrap();
    assert!(nucleo::parse_eventos(&raiz).unwrap_err().contains("desconhecido"));
    let raiz = json::parse(r#"{"respostas":[{"tipo":"nps","nota":11}]}"#).unwrap();
    assert!(nucleo::parse_respostas(&raiz).unwrap_err().contains("fora da escala"));
    let raiz = json::parse(r#"{"respostas":[{"tipo":"csat","nota":0}]}"#).unwrap();
    assert!(nucleo::parse_respostas(&raiz).is_err());
    assert!(json::parse("{quebrado").is_err());
}

#[test]
fn json_recursivo_e_escapes() {
    let v = json::parse(r#"{"a":[1,"oi \"mundo\"",true,null],"b":{"c":2.5}}"#).unwrap();
    let lista = v.get("a").unwrap().lista().unwrap();
    assert_eq!(lista[1].texto(), Some("oi \"mundo\""));
    assert_eq!(v.get("b").unwrap().get("c").unwrap().numero(), Some(2.5));
    assert_eq!(json::texto("a\"b"), "\"a\\\"b\"");
}

#[test]
fn config_personalizada() {
    let raiz = json::parse(
        r#"{"cooldown_dias":7,"max_por_cliente":2,"regras":[
            {"evento":"visita_loja","tipo":"nps","atraso_dias":1,"pergunta":"Recomendaria?"}]}"#,
    )
    .unwrap();
    let config = nucleo::parse_config(&raiz).unwrap();
    assert_eq!(config.cooldown_dias, 7);
    assert_eq!(config.regras.len(), 1);
    assert_eq!(config.regras[0].tipo, "nps");
}

#[test]
fn grafico_e_pagina_deterministicos() {
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("65°"), "{svg}");
    let html = web::pagina();
    assert!(html.contains("termômetro gigante") || html.contains("SATISFAÇÃO"));
    assert!(html.contains("carinha"));
    assert!(html.contains("Prancheta da jornada"));
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::process::{Child, Command, Stdio};

    struct Guarda(Child);
    impl Drop for Guarda {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let porta = 16670;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara667"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir servidor");
    let _guarda = Guarda(filho);

    let pedir = |pedido: &str| -> String {
        for _ in 0..50 {
            if let Ok(mut fluxo) = TcpStream::connect(("127.0.0.1", porta)) {
                fluxo.write_all(pedido.as_bytes()).unwrap();
                let mut resposta = String::new();
                fluxo.read_to_string(&mut resposta).unwrap();
                return resposta;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("servidor não respondeu em 127.0.0.1:{porta}");
    };

    let health = pedir("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"agente\":\"ara667\""), "{health}");
    assert!(health.contains("\"porta\":6670"), "{health}");

    let demo = pedir("GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    assert!(demo.contains("\"nps\":40"), "{demo}");

    let corpo = r#"{"respostas":[{"tipo":"nps","nota":10,"comentario":"Ótimo"}]}"#;
    let post = pedir(&format!(
        "POST /api/calcular HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    ));
    assert!(post.contains("\"nps\":100"), "{post}");

    let pagina = pedir("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("SATISFAÇÃO"), "página sem termômetro");
    assert!(pagina.contains("carinha"), "página sem carinhas");

    let nao_achou = pedir("GET /api/inexistente HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    assert!(nao_achou.contains("404"), "{nao_achou}");
}
