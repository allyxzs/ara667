//! JSON mínimo recursivo (só stdlib): objetos, listas, textos,
//! números, booleanos e null — o suficiente para ler a jornada e as
//! respostas locais e para montar a API. Sem crates externas.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(mapa) => mapa.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

struct Leitor {
    chars: Vec<char>,
    i: usize,
}

impl Leitor {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        self.pular();
        if self.espiar() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperado '{c}' na posição {}", self.i))
        }
    }
    fn ler_texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut s = String::new();
        while let Some(c) = self.espiar() {
            self.i += 1;
            match c {
                '"' => return Ok(s),
                '\\' => {
                    let e = self.espiar().ok_or("escape incompleto")?;
                    self.i += 1;
                    match e {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'b' => s.push('\u{0008}'),
                        'f' => s.push('\u{000c}'),
                        'u' => {
                            let hex: String =
                                self.chars.iter().skip(self.i).take(4).collect();
                            let n = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            s.push(char::from_u32(n).unwrap_or('�'));
                            self.i += 4;
                        }
                        outro => s.push(outro),
                    }
                }
                outro => s.push(outro),
            }
        }
        Err("texto não fechado".to_string())
    }
    fn ler_valor(&mut self) -> Result<Valor, String> {
        self.pular();
        match self.espiar() {
            Some('{') => {
                self.i += 1;
                let mut mapa = BTreeMap::new();
                loop {
                    self.pular();
                    if self.espiar() == Some('}') {
                        self.i += 1;
                        return Ok(Valor::Objeto(mapa));
                    }
                    let chave = self.ler_texto()?;
                    self.esperar(':')?;
                    let valor = self.ler_valor()?;
                    mapa.insert(chave, valor);
                    self.pular();
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return Ok(Valor::Objeto(mapa));
                        }
                        _ => return Err("esperado ',' ou '}'".to_string()),
                    }
                }
            }
            Some('[') => {
                self.i += 1;
                let mut lista = Vec::new();
                loop {
                    self.pular();
                    if self.espiar() == Some(']') {
                        self.i += 1;
                        return Ok(Valor::Lista(lista));
                    }
                    lista.push(self.ler_valor()?);
                    self.pular();
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some(']') => {
                            self.i += 1;
                            return Ok(Valor::Lista(lista));
                        }
                        _ => return Err("esperado ',' ou ']'".to_string()),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.ler_texto()?)),
            Some(_) => {
                let inicio = self.i;
                while let Some(c) = self.espiar() {
                    if matches!(c, ',' | '}' | ']' | ' ' | '\n' | '\t' | '\r') {
                        break;
                    }
                    self.i += 1;
                }
                let bruto: String = self.chars[inicio..self.i].iter().collect();
                match bruto.as_str() {
                    "true" => Ok(Valor::Bool(true)),
                    "false" => Ok(Valor::Bool(false)),
                    "null" => Ok(Valor::Nulo),
                    _ => bruto
                        .parse::<f64>()
                        .map(Valor::Numero)
                        .map_err(|_| format!("valor inválido: {bruto}")),
                }
            }
            None => Err("fim inesperado do JSON".to_string()),
        }
    }
}

pub fn parse(entrada: &str) -> Result<Valor, String> {
    let mut leitor = Leitor {
        chars: entrada.chars().collect(),
        i: 0,
    };
    let valor = leitor.ler_valor()?;
    leitor.pular();
    if leitor.i < leitor.chars.len() {
        return Err(format!("sobra depois do JSON na posição {}", leitor.i));
    }
    Ok(valor)
}
