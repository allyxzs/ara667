//! Núcleo do ARA 667 — Pesquisa de Satisfação Automática.
//!
//! Gatilhos por evento da jornada local decidem QUANDO perguntar
//! (compra entregue, atendimento encerrado, 7 dias de uso…), com
//! regras anti-cansaço: cooldown entre pesquisas, teto por cliente e
//! nada de perguntar duas vezes pelo mesmo evento. As respostas
//! viram NPS, CSAT, distribuição de notas e comentários classificados
//! por tema e sentimento — tudo calculado nesta máquina. Nada é
//! enviado de verdade: o plano de disparo é uma simulação local
//! rotulada, e segredos nos comentários são mascarados.

use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 6670;
pub const DATA_REFERENCIA: &str = "2026-12-15";

/// Eventos da jornada que podem disparar uma pesquisa.
pub const EVENTOS: [&str; 6] = [
    "compra_entregue",
    "atendimento_encerrado",
    "primeira_semana_uso",
    "renovacao",
    "cancelamento",
    "visita_loja",
];

#[derive(Debug, Clone)]
pub struct RegraGatilho {
    pub evento: String,
    pub tipo: String, // "nps" | "csat"
    pub atraso_dias: i64,
    pub pergunta: String,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub regras: Vec<RegraGatilho>,
    pub cooldown_dias: i64,
    pub max_por_cliente: usize,
}

impl Default for Config {
    fn default() -> Self {
        let regra = |evento: &str, tipo: &str, atraso: i64, pergunta: &str| RegraGatilho {
            evento: evento.to_string(),
            tipo: tipo.to_string(),
            atraso_dias: atraso,
            pergunta: pergunta.to_string(),
        };
        Config {
            regras: vec![
                regra("compra_entregue", "csat", 1,
                      "Como foi sua experiência com a entrega? (1 a 5)"),
                regra("atendimento_encerrado", "csat", 0,
                      "Como você avalia o atendimento que recebeu? (1 a 5)"),
                regra("primeira_semana_uso", "nps", 0,
                      "De 0 a 10, quanto você recomendaria a gente a um amigo?"),
                regra("renovacao", "nps", 2,
                      "De 0 a 10, quanto você recomendaria a gente a um amigo?"),
                regra("cancelamento", "csat", 1,
                      "Como foi o processo de cancelamento? (1 a 5)"),
                regra("visita_loja", "csat", 0,
                      "Como foi sua visita à loja hoje? (1 a 5)"),
            ],
            cooldown_dias: 30,
            max_por_cliente: 4,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EventoJornada {
    pub cliente: String,
    pub evento: String,
    pub dia: i64, // dias desde a referência (pode ser negativo)
}

#[derive(Debug, Clone)]
pub struct Disparo {
    pub cliente: String,
    pub evento: String,
    pub tipo: String,
    pub pergunta: String,
    pub dia_evento: i64,
    pub dia_disparo: i64,
    pub status: String, // "agendado" | "suprimido"
    pub motivo: String,
}

#[derive(Debug, Clone)]
pub struct Resposta {
    pub cliente: String,
    pub tipo: String, // "nps" | "csat"
    pub nota: i64,
    pub comentario: String,
    pub evento: String,
}

/// Mascara e-mails, CPF, telefone, cartão e token=… em qualquer saída.
pub fn mascarar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for palavra in texto.split_inclusive(|c: char| c.is_whitespace()) {
        let limpa = palavra.trim();
        let resto = &palavra[limpa.len()..];
        let minuscula = limpa.to_lowercase();
        if limpa.contains('@') && limpa.contains('.') {
            saida.push_str("•••@•••");
        } else if minuscula.starts_with("token=")
            || minuscula.starts_with("senha=")
            || minuscula.starts_with("chave=")
        {
            let chave = limpa.split('=').next().unwrap_or("token");
            saida.push_str(&format!("{chave}=••••"));
        } else if limpa.chars().filter(|c| c.is_ascii_digit()).count() >= 10
            && limpa.chars().all(|c| c.is_ascii_digit() || ".-()".contains(c))
        {
            saida.push_str("••••-••••");
        } else {
            saida.push_str(limpa);
        }
        saida.push_str(resto);
    }
    saida
}

fn texto_obrigatorio(obj: &Valor, chave: &str, contexto: &str) -> Result<String, String> {
    obj.get(chave)
        .and_then(|v| v.texto())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{contexto}: campo '{chave}' obrigatório"))
}

pub fn parse_eventos(raiz: &Valor) -> Result<Vec<EventoJornada>, String> {
    let lista = raiz
        .get("eventos")
        .and_then(|v| v.lista())
        .ok_or("esperado {\"eventos\": [...]}")?;
    let mut eventos = Vec::new();
    for (i, item) in lista.iter().enumerate() {
        let cliente = texto_obrigatorio(item, "cliente", &format!("evento {i}"))?;
        let evento = texto_obrigatorio(item, "evento", &format!("evento {i}"))?;
        if !EVENTOS.contains(&evento.as_str()) {
            return Err(format!(
                "evento desconhecido: {evento} (válidos: {})",
                EVENTOS.join(", ")
            ));
        }
        let dia = item
            .get("dia")
            .and_then(|v| v.numero())
            .ok_or_else(|| format!("evento {i}: campo 'dia' obrigatório (número)"))?;
        eventos.push(EventoJornada {
            cliente,
            evento,
            dia: dia as i64,
        });
    }
    if eventos.is_empty() {
        return Err("nenhum evento na jornada".to_string());
    }
    Ok(eventos)
}

pub fn parse_respostas(raiz: &Valor) -> Result<Vec<Resposta>, String> {
    let lista = raiz
        .get("respostas")
        .and_then(|v| v.lista())
        .ok_or("esperado {\"respostas\": [...]}")?;
    let mut respostas = Vec::new();
    for (i, item) in lista.iter().enumerate() {
        let tipo = texto_obrigatorio(item, "tipo", &format!("resposta {i}"))?;
        if tipo != "nps" && tipo != "csat" {
            return Err(format!("resposta {i}: tipo deve ser nps ou csat"));
        }
        let nota = item
            .get("nota")
            .and_then(|v| v.numero())
            .ok_or_else(|| format!("resposta {i}: campo 'nota' obrigatório"))?
            as i64;
        let (min, max) = if tipo == "nps" { (0, 10) } else { (1, 5) };
        if nota < min || nota > max {
            return Err(format!(
                "resposta {i}: nota {nota} fora da escala {tipo} ({min}–{max})"
            ));
        }
        respostas.push(Resposta {
            cliente: item
                .get("cliente")
                .and_then(|v| v.texto())
                .unwrap_or("anônimo")
                .to_string(),
            tipo,
            nota,
            comentario: item
                .get("comentario")
                .and_then(|v| v.texto())
                .unwrap_or("")
                .trim()
                .to_string(),
            evento: item
                .get("evento")
                .and_then(|v| v.texto())
                .unwrap_or("")
                .to_string(),
        });
    }
    if respostas.is_empty() {
        return Err("nenhuma resposta para calcular".to_string());
    }
    Ok(respostas)
}

pub fn parse_config(raiz: &Valor) -> Result<Config, String> {
    let mut config = Config::default();
    if let Some(n) = raiz.get("cooldown_dias").and_then(|v| v.numero()) {
        if n < 0.0 {
            return Err("cooldown_dias não pode ser negativo".to_string());
        }
        config.cooldown_dias = n as i64;
    }
    if let Some(n) = raiz.get("max_por_cliente").and_then(|v| v.numero()) {
        if n < 1.0 {
            return Err("max_por_cliente precisa ser ≥ 1".to_string());
        }
        config.max_por_cliente = n as usize;
    }
    if let Some(regras) = raiz.get("regras").and_then(|v| v.lista()) {
        if regras.is_empty() {
            return Err("regras não pode ser lista vazia".to_string());
        }
        let mut novas = Vec::new();
        for (i, item) in regras.iter().enumerate() {
            let evento = texto_obrigatorio(item, "evento", &format!("regra {i}"))?;
            if !EVENTOS.contains(&evento.as_str()) {
                return Err(format!("regra {i}: evento desconhecido: {evento}"));
            }
            let tipo = texto_obrigatorio(item, "tipo", &format!("regra {i}"))?;
            if tipo != "nps" && tipo != "csat" {
                return Err(format!("regra {i}: tipo deve ser nps ou csat"));
            }
            novas.push(RegraGatilho {
                evento,
                tipo,
                atraso_dias: item
                    .get("atraso_dias")
                    .and_then(|v| v.numero())
                    .unwrap_or(0.0) as i64,
                pergunta: item
                    .get("pergunta")
                    .and_then(|v| v.texto())
                    .unwrap_or("Como foi sua experiência?")
                    .to_string(),
            });
        }
        config.regras = novas;
    }
    Ok(config)
}

/// Plano de disparo: para cada evento da jornada, agenda a pesquisa no
/// momento certo — ou suprime com motivo (cooldown, teto por cliente,
/// evento repetido). Determinístico: ordena por dia e cliente.
pub fn planejar(eventos: &[EventoJornada], config: &Config) -> Vec<Disparo> {
    let mut ordenados: Vec<&EventoJornada> = eventos.iter().collect();
    ordenados.sort_by(|a, b| {
        a.dia
            .cmp(&b.dia)
            .then(a.cliente.cmp(&b.cliente))
            .then(a.evento.cmp(&b.evento))
    });
    let mut disparos = Vec::new();
    let mut ultimo_disparo: BTreeMap<String, i64> = BTreeMap::new();
    let mut contagem: BTreeMap<String, usize> = BTreeMap::new();
    let mut ja_perguntado: Vec<(String, String, i64)> = Vec::new();
    for evento in ordenados {
        let Some(regra) = config.regras.iter().find(|r| r.evento == evento.evento) else {
            continue;
        };
        let dia_disparo = evento.dia + regra.atraso_dias;
        let repetido = ja_perguntado.iter().any(|(c, e, d)| {
            c == &evento.cliente && e == &evento.evento && dia_disparo - d < config.cooldown_dias
        });
        let (status, motivo) = if repetido {
            (
                "suprimido",
                "mesmo evento já pesquisado dentro do cooldown".to_string(),
            )
        } else if contagem.get(&evento.cliente).copied().unwrap_or(0)
            >= config.max_por_cliente
        {
            (
                "suprimido",
                format!("teto de {} pesquisas por cliente atingido", config.max_por_cliente),
            )
        } else if let Some(ultimo) = ultimo_disparo.get(&evento.cliente) {
            if dia_disparo - ultimo < config.cooldown_dias {
                (
                    "suprimido",
                    format!(
                        "cooldown de {} dias (última pesquisa no dia {})",
                        config.cooldown_dias, ultimo
                    ),
                )
            } else {
                ("agendado", "momento certo da jornada".to_string())
            }
        } else {
            ("agendado", "momento certo da jornada".to_string())
        };
        if status == "agendado" {
            ultimo_disparo.insert(evento.cliente.clone(), dia_disparo);
            *contagem.entry(evento.cliente.clone()).or_insert(0) += 1;
            ja_perguntado.push((
                evento.cliente.clone(),
                evento.evento.clone(),
                dia_disparo,
            ));
        }
        disparos.push(Disparo {
            cliente: evento.cliente.clone(),
            evento: evento.evento.clone(),
            tipo: regra.tipo.clone(),
            pergunta: regra.pergunta.clone(),
            dia_evento: evento.dia,
            dia_disparo,
            status: status.to_string(),
            motivo,
        });
    }
    disparos
}

/// NPS = % promotores (9–10) − % detratores (0–6), de −100 a 100.
pub fn calcular_nps(notas: &[i64]) -> (i64, usize, usize, usize) {
    let promotores = notas.iter().filter(|n| **n >= 9).count();
    let neutros = notas.iter().filter(|n| (7..=8).contains(*n)).count();
    let detratores = notas.iter().filter(|n| **n <= 6).count();
    if notas.is_empty() {
        return (0, 0, 0, 0);
    }
    let total = notas.len() as f64;
    let nps = ((promotores as f64 / total) - (detratores as f64 / total)) * 100.0;
    (nps.round() as i64, promotores, neutros, detratores)
}

/// CSAT = % de notas 4–5; média acompanha.
pub fn calcular_csat(notas: &[i64]) -> (i64, f64, usize) {
    if notas.is_empty() {
        return (0, 0.0, 0);
    }
    let satisfeitos = notas.iter().filter(|n| **n >= 4).count();
    let media = notas.iter().sum::<i64>() as f64 / notas.len() as f64;
    let csat = (satisfeitos as f64 / notas.len() as f64 * 100.0).round() as i64;
    (csat, (media * 100.0).round() / 100.0, satisfeitos)
}

const TEMAS: [(&str, &[&str]); 6] = [
    ("entrega", &["entrega", "entregou", "prazo", "atraso", "atrasou", "frete", "chegou"]),
    ("atendimento", &["atendimento", "atendente", "suporte", "demorou responder", "responderam"]),
    ("preço", &["preco", "caro", "barato", "valor", "custo", "desconto"]),
    ("produto", &["produto", "qualidade", "defeito", "quebrou", "material"]),
    ("site/app", &["site", "app", "aplicativo", "travou", "login", "senha"]),
    ("pagamento", &["pagamento", "pix", "cartao", "boleto", "cobraram", "cobranca"]),
];

const POSITIVAS: [&str; 10] = [
    "otimo", "excelente", "perfeito", "adoro", "adorei", "rapido",
    "maravilhoso", "recomendo", "satisfeito", "feliz",
];
const NEGATIVAS: [&str; 10] = [
    "pessimo", "horrivel", "ruim", "demorou", "atraso", "atrasou",
    "quebrou", "defeito", "caro", "nunca",
];

pub fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'è' | 'É' | 'Ê' => 'e',
            'í' | 'ì' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ù' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            outro => outro.to_ascii_lowercase(),
        })
        .collect()
}

/// Classifica um comentário: tema dominante + sentimento por palavras.
pub fn classificar_comentario(comentario: &str) -> (String, String) {
    let texto = format!(" {} ", normalizar(comentario));
    let mut melhor_tema = "geral";
    let mut melhor_pontos = 0usize;
    for (tema, palavras) in TEMAS {
        let pontos = palavras
            .iter()
            .filter(|p| texto.contains(&format!(" {p}")) || texto.contains(&format!(" {p} ")))
            .count();
        if pontos > melhor_pontos {
            melhor_pontos = pontos;
            melhor_tema = tema;
        }
    }
    let pos = POSITIVAS.iter().filter(|p| texto.contains(*p)).count();
    let neg = NEGATIVAS.iter().filter(|p| texto.contains(*p)).count();
    let sentimento = if pos > neg {
        "positivo"
    } else if neg > pos {
        "negativo"
    } else {
        "neutro"
    };
    (melhor_tema.to_string(), sentimento.to_string())
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub total_respostas: usize,
    pub nps: i64,
    pub nps_respostas: usize,
    pub promotores: usize,
    pub neutros: usize,
    pub detratores: usize,
    pub csat: i64,
    pub csat_respostas: usize,
    pub csat_media: f64,
    pub satisfeitos: usize,
    pub distribuicao_nps: BTreeMap<i64, usize>,
    pub distribuicao_csat: BTreeMap<i64, usize>,
    pub temas: Vec<(String, usize, usize, usize)>, // tema, total, pos, neg
    pub comentarios: Vec<(String, String, String)>, // mascarado, tema, sentimento
    /// Temperatura do termômetro: 0..100 a partir de NPS e CSAT.
    pub temperatura: i64,
}

pub fn calcular(respostas: &[Resposta]) -> Resultado {
    let notas_nps: Vec<i64> = respostas
        .iter()
        .filter(|r| r.tipo == "nps")
        .map(|r| r.nota)
        .collect();
    let notas_csat: Vec<i64> = respostas
        .iter()
        .filter(|r| r.tipo == "csat")
        .map(|r| r.nota)
        .collect();
    let (nps, promotores, neutros, detratores) = calcular_nps(&notas_nps);
    let (csat, csat_media, satisfeitos) = calcular_csat(&notas_csat);
    let mut distribuicao_nps = BTreeMap::new();
    for n in 0..=10 {
        distribuicao_nps.insert(n, notas_nps.iter().filter(|x| **x == n).count());
    }
    let mut distribuicao_csat = BTreeMap::new();
    for n in 1..=5 {
        distribuicao_csat.insert(n, notas_csat.iter().filter(|x| **x == n).count());
    }
    let mut temas_map: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    let mut comentarios = Vec::new();
    for r in respostas {
        if r.comentario.is_empty() {
            continue;
        }
        let (tema, sentimento) = classificar_comentario(&r.comentario);
        let entrada = temas_map.entry(tema.clone()).or_insert((0, 0, 0));
        entrada.0 += 1;
        match sentimento.as_str() {
            "positivo" => entrada.1 += 1,
            "negativo" => entrada.2 += 1,
            _ => {}
        }
        comentarios.push((mascarar(&r.comentario), tema, sentimento));
    }
    let mut temas: Vec<(String, usize, usize, usize)> = temas_map
        .into_iter()
        .map(|(tema, (t, p, n))| (tema, t, p, n))
        .collect();
    temas.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    // Temperatura: média do NPS reescalado (−100..100 → 0..100) com o CSAT.
    let temperatura = match (notas_nps.is_empty(), notas_csat.is_empty()) {
        (false, false) => (((nps + 100) / 2) + csat) / 2,
        (false, true) => (nps + 100) / 2,
        (true, false) => csat,
        (true, true) => 0,
    };
    Resultado {
        total_respostas: respostas.len(),
        nps,
        nps_respostas: notas_nps.len(),
        promotores,
        neutros,
        detratores,
        csat,
        csat_respostas: notas_csat.len(),
        csat_media,
        satisfeitos,
        distribuicao_nps,
        distribuicao_csat,
        temas,
        comentarios,
        temperatura,
    }
}

// --- demonstração determinística (jornada e respostas fictícias) ---

pub const DEMO_EVENTOS_JSON: &str = r#"{"eventos":[
 {"cliente":"Marina","evento":"compra_entregue","dia":-40},
 {"cliente":"Marina","evento":"atendimento_encerrado","dia":-38},
 {"cliente":"Marina","evento":"primeira_semana_uso","dia":-33},
 {"cliente":"Marina","evento":"renovacao","dia":-2},
 {"cliente":"João","evento":"visita_loja","dia":-5},
 {"cliente":"João","evento":"compra_entregue","dia":-4},
 {"cliente":"João","evento":"atendimento_encerrado","dia":-1},
 {"cliente":"Lúcia","evento":"cancelamento","dia":-3},
 {"cliente":"Lúcia","evento":"atendimento_encerrado","dia":-1}
]}"#;

pub const DEMO_RESPOSTAS_JSON: &str = r#"{"respostas":[
 {"cliente":"Marina","tipo":"csat","nota":5,"evento":"compra_entregue","comentario":"Entrega rápida, chegou antes do prazo. Ótimo!"},
 {"cliente":"Marina","tipo":"nps","nota":10,"evento":"primeira_semana_uso","comentario":"Adorei o produto, recomendo demais"},
 {"cliente":"João","tipo":"csat","nota":4,"evento":"visita_loja","comentario":"Atendimento bom, mas a fila demorou"},
 {"cliente":"João","tipo":"csat","nota":2,"evento":"compra_entregue","comentario":"A entrega atrasou três dias, péssimo"},
 {"cliente":"Lúcia","tipo":"csat","nota":3,"evento":"cancelamento","comentario":"Processo ok, preço era o problema, muito caro"},
 {"cliente":"anônimo","tipo":"nps","nota":9,"evento":"primeira_semana_uso","comentario":"Site fácil, pagamento por pix perfeito"},
 {"cliente":"anônimo","tipo":"nps","nota":7,"evento":"renovacao","comentario":"Bom, mas o app travou uma vez"},
 {"cliente":"anônimo","tipo":"nps","nota":4,"evento":"renovacao","comentario":"Produto quebrou em um mês, defeito de material"},
 {"cliente":"anônimo","tipo":"nps","nota":10,"evento":"primeira_semana_uso","comentario":"Suporte excelente, responderam rápido"},
 {"cliente":"anônimo","tipo":"csat","nota":5,"evento":"atendimento_encerrado","comentario":"Atendente maravilhoso, resolveu tudo. Meu e-mail é marina@exemplo.com"}
]}"#;

pub fn demo_disparos() -> Vec<Disparo> {
    let raiz = json::parse(DEMO_EVENTOS_JSON).expect("demo válida");
    let eventos = parse_eventos(&raiz).expect("demo válida");
    planejar(&eventos, &Config::default())
}

pub fn demo_resultado() -> Resultado {
    let raiz = json::parse(DEMO_RESPOSTAS_JSON).expect("demo válida");
    let respostas = parse_respostas(&raiz).expect("demo válida");
    calcular(&respostas)
}

pub fn disparos_json(disparos: &[Disparo]) -> String {
    let itens: Vec<String> = disparos
        .iter()
        .map(|d| {
            format!(
                "{{\"cliente\":{},\"evento\":{},\"tipo\":{},\"pergunta\":{},\"dia_evento\":{},\"dia_disparo\":{},\"status\":{},\"motivo\":{}}}",
                json::texto(&mascarar(&d.cliente)),
                json::texto(&d.evento),
                json::texto(&d.tipo),
                json::texto(&d.pergunta),
                d.dia_evento,
                d.dia_disparo,
                json::texto(&d.status),
                json::texto(&d.motivo),
            )
        })
        .collect();
    let agendados = disparos.iter().filter(|d| d.status == "agendado").count();
    format!(
        "{{\"simulacao_local\":true,\"enviado\":false,\"total\":{},\"agendados\":{},\"suprimidos\":{},\"disparos\":[{}]}}",
        disparos.len(),
        agendados,
        disparos.len() - agendados,
        itens.join(",")
    )
}

pub fn resultado_json(r: &Resultado) -> String {
    let dist = |mapa: &BTreeMap<i64, usize>| -> String {
        let itens: Vec<String> = mapa
            .iter()
            .map(|(nota, n)| format!("\"{nota}\":{n}"))
            .collect();
        format!("{{{}}}", itens.join(","))
    };
    let temas: Vec<String> = r
        .temas
        .iter()
        .map(|(tema, total, pos, neg)| {
            format!(
                "{{\"tema\":{},\"total\":{},\"positivos\":{},\"negativos\":{}}}",
                json::texto(tema),
                total,
                pos,
                neg
            )
        })
        .collect();
    let comentarios: Vec<String> = r
        .comentarios
        .iter()
        .map(|(texto, tema, sentimento)| {
            format!(
                "{{\"comentario\":{},\"tema\":{},\"sentimento\":{}}}",
                json::texto(texto),
                json::texto(tema),
                json::texto(sentimento)
            )
        })
        .collect();
    format!(
        "{{\"total_respostas\":{},\"nps\":{},\"nps_respostas\":{},\"promotores\":{},\"neutros\":{},\"detratores\":{},\"csat\":{},\"csat_respostas\":{},\"csat_media\":{:.2},\"satisfeitos\":{},\"distribuicao_nps\":{},\"distribuicao_csat\":{},\"temperatura\":{},\"temas\":[{}],\"comentarios\":[{}]}}",
        r.total_respostas,
        r.nps,
        r.nps_respostas,
        r.promotores,
        r.neutros,
        r.detratores,
        r.csat,
        r.csat_respostas,
        r.csat_media,
        r.satisfeitos,
        dist(&r.distribuicao_nps),
        dist(&r.distribuicao_csat),
        r.temperatura,
        temas.join(","),
        comentarios.join(","),
    )
}

pub fn demo_json() -> String {
    format!(
        "{{\"data_referencia\":{},\"simulacao_local\":true,\"enviado\":false,\"plano\":{},\"resultado\":{}}}",
        json::texto(DATA_REFERENCIA),
        disparos_json(&demo_disparos()),
        resultado_json(&demo_resultado()),
    )
}

pub fn relatorio_demo() -> String {
    let disparos = demo_disparos();
    let r = demo_resultado();
    let mut linhas = vec![
        "ARA 667 · Pesquisa de Satisfação Automática — demonstração (offline)".to_string(),
        "O termômetro gigante pergunta no momento certo da jornada — e nada é enviado de verdade.".to_string(),
        format!("Data de referência: {DATA_REFERENCIA} · cooldown de 30 dias · teto de 4 pesquisas por cliente"),
        String::new(),
        "Plano de disparo (simulação local, nada enviado):".to_string(),
    ];
    for d in &disparos {
        linhas.push(format!(
            "  dia {:>3} → disparo dia {:>3} · {:<8} {:<22} {:<10} {}",
            d.dia_evento,
            d.dia_disparo,
            mascarar(&d.cliente),
            d.evento,
            d.status,
            if d.status == "suprimido" {
                format!("({})", d.motivo)
            } else {
                format!("[{}] {}", d.tipo.to_uppercase(), d.pergunta)
            }
        ));
    }
    let agendados = disparos.iter().filter(|d| d.status == "agendado").count();
    linhas.push(format!(
        "  {} eventos · {} pesquisas agendadas · {} suprimidas (anti-cansaço)",
        disparos.len(),
        agendados,
        disparos.len() - agendados
    ));
    linhas.push(String::new());
    linhas.push("Resultados das respostas (fictícias):".to_string());
    linhas.push(format!(
        "  NPS {} ({} respostas: {} promotores, {} neutros, {} detratores)",
        r.nps, r.nps_respostas, r.promotores, r.neutros, r.detratores
    ));
    linhas.push(format!(
        "  CSAT {}% ({} respostas, média {:.2}, {} satisfeitos com 4–5)",
        r.csat, r.csat_respostas, r.csat_media, r.satisfeitos
    ));
    linhas.push(format!(
        "  Temperatura do termômetro: {}/100",
        r.temperatura
    ));
    linhas.push("  Comentários por tema:".to_string());
    for (tema, total, pos, neg) in &r.temas {
        linhas.push(format!(
            "    {tema:<14} {total} comentário(s) · {pos} positivo(s) · {neg} negativo(s)"
        ));
    }
    linhas.push(String::new());
    linhas.push(
        "Nada saiu desta máquina: gatilhos, cálculo e classificação são locais."
            .to_string(),
    );
    linhas.join("\n") + "\n"
}
