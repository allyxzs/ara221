//! Núcleo do ARA 221 — Família Conectada.
//! A partir de um JSONL local (membros, rotinas por dia da semana,
//! recados e memórias) calcula a carga de rotinas por responsável,
//! conflitos de horário, recados não lidos por prioridade, memórias
//! recentes e sugestões de equilíbrio. Offline, determinístico e com
//! segredos mascarados em toda saída.

use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const REFERENCIA_DEMO: &str = "2026-12-16";
pub const DIAS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sab", "dom"];
pub const DIAS_NOMES: [&str; 7] = [
    "segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Membro {
    pub nome: String,
    pub papel: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rotina {
    pub titulo: String,
    pub responsavel: String,
    pub dia: String,
    pub inicio: String,
    pub fim: String,
    pub inicio_min: i64,
    pub fim_min: i64,
    pub categoria: String,
}

impl Rotina {
    pub fn duracao(&self) -> i64 {
        self.fim_min - self.inicio_min
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Recado {
    pub de: String,
    pub para: String,
    pub texto: String,
    pub prioridade: String, // alta | media | baixa
    pub lido: bool,
    pub quando: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Memoria {
    pub titulo: String,
    pub texto: String,
    pub autor: String,
    pub quando: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Familia {
    pub membros: Vec<Membro>,
    pub rotinas: Vec<Rotina>,
    pub recados: Vec<Recado>,
    pub memorias: Vec<Memoria>,
}

fn campo(m: &BTreeMap<String, Valor>, chave: &str) -> String {
    match m.get(chave) {
        Some(Valor::Texto(s)) => s.trim().to_string(),
        Some(Valor::Numero(n)) => format!("{n}"),
        _ => String::new(),
    }
}

/// Mascara segredos antes de qualquer saída: token=…, senha=…, Bearer …,
/// e-mails e sequências longas de dígitos (telefone/cartão completos).
pub fn mascarar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let palavras: Vec<&str> = texto.split(' ').collect();
    let mut i = 0;
    while i < palavras.len() {
        let p = palavras[i];
        let minuscula = p.to_lowercase();
        if minuscula == "bearer" && i + 1 < palavras.len() {
            saida.push_str(p);
            saida.push_str(" ••••");
            i += 2;
        } else if ["token=", "senha=", "password=", "apikey=", "api_key="]
            .iter()
            .any(|k| minuscula.contains(k))
        {
            let pos = p.find('=').unwrap();
            saida.push_str(&p[..=pos]);
            saida.push_str("••••");
            i += 1;
        } else if p.contains('@') && p.contains('.') {
            let (antes, depois) = p.split_once('@').unwrap();
            let inicial: String = antes.chars().take(1).collect();
            saida.push_str(&format!("{inicial}•••@{depois}"));
            i += 1;
        } else {
            let digitos = p.chars().filter(|c| c.is_ascii_digit()).count();
            let so_digitos = p
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '-' | '.'));
            if so_digitos && digitos >= 8 {
                let ultimos: String = p
                    .chars()
                    .rev()
                    .take(4)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                saida.push_str(&format!("••••{ultimos}"));
            } else {
                saida.push_str(p);
            }
            i += 1;
        }
        if i < palavras.len() {
            saida.push(' ');
        }
    }
    saida
}

/// "seg", "segunda", "sábado" → índice 0..6 (seg..dom).
pub fn normalizar_dia(bruto: &str) -> Option<usize> {
    let d = bruto.trim().to_lowercase();
    let sem_acento = d.replace('á', "a").replace('ç', "c").replace("-feira", "");
    DIAS.iter()
        .position(|&x| x == sem_acento)
        .or_else(|| match sem_acento.as_str() {
            "segunda" => Some(0),
            "terca" => Some(1),
            "quarta" => Some(2),
            "quinta" => Some(3),
            "sexta" => Some(4),
            "sabado" => Some(5),
            "domingo" => Some(6),
            _ => None,
        })
}

/// "07:30" → minutos desde a meia-noite. Erro se fora de 00:00–23:59.
pub fn hora_para_minutos(bruto: &str) -> Result<i64, String> {
    let (h, m) = bruto
        .trim()
        .split_once(':')
        .ok_or_else(|| format!("hora inválida {bruto:?} (use HH:MM)"))?;
    let h: i64 = h.parse().map_err(|_| format!("hora inválida {bruto:?}"))?;
    let m: i64 = m.parse().map_err(|_| format!("hora inválida {bruto:?}"))?;
    if !(0..24).contains(&h) || !(0..60).contains(&m) {
        return Err(format!("hora fora do dia {bruto:?}"));
    }
    Ok(h * 60 + m)
}

pub fn peso_prioridade(p: &str) -> i64 {
    match p {
        "alta" => 3,
        "media" => 2,
        _ => 1,
    }
}

pub fn parse_jsonl(texto: &str) -> Result<Familia, String> {
    let mut fam = Familia::default();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let mapa = json::parse_objeto(linha).map_err(|e| format!("linha {}: {e}", n + 1))?;
        let tipo = campo(&mapa, "tipo").to_lowercase();
        match tipo.as_str() {
            "membro" => {
                let nome = campo(&mapa, "nome");
                if nome.is_empty() {
                    return Err(format!("linha {}: membro sem nome", n + 1));
                }
                fam.membros.push(Membro {
                    nome: mascarar(&nome),
                    papel: mascarar(&campo(&mapa, "papel")),
                });
            }
            "rotina" => {
                let titulo = campo(&mapa, "titulo");
                let responsavel = campo(&mapa, "responsavel");
                let dia_bruto = campo(&mapa, "dia");
                let inicio = campo(&mapa, "inicio");
                let fim = campo(&mapa, "fim");
                if titulo.is_empty() || responsavel.is_empty() {
                    return Err(format!("linha {}: rotina pede titulo e responsavel", n + 1));
                }
                let dia_idx = normalizar_dia(&dia_bruto).ok_or_else(|| {
                    format!(
                        "linha {}: dia desconhecido {dia_bruto:?} (use {})",
                        n + 1,
                        DIAS.join(", ")
                    )
                })?;
                let inicio_min =
                    hora_para_minutos(&inicio).map_err(|e| format!("linha {}: {e}", n + 1))?;
                let fim_min =
                    hora_para_minutos(&fim).map_err(|e| format!("linha {}: {e}", n + 1))?;
                if fim_min <= inicio_min {
                    return Err(format!(
                        "linha {}: fim ({fim}) precisa ser depois do início ({inicio})",
                        n + 1
                    ));
                }
                fam.rotinas.push(Rotina {
                    titulo: mascarar(&titulo),
                    responsavel: mascarar(&responsavel),
                    dia: DIAS[dia_idx].to_string(),
                    inicio,
                    fim,
                    inicio_min,
                    fim_min,
                    categoria: mascarar(&campo(&mapa, "categoria")),
                });
            }
            "recado" => {
                let de = campo(&mapa, "de");
                let texto_recado = campo(&mapa, "texto");
                if de.is_empty() || texto_recado.is_empty() {
                    return Err(format!("linha {}: recado pede de e texto", n + 1));
                }
                let prioridade_bruta = campo(&mapa, "prioridade").to_lowercase();
                let prioridade = match prioridade_bruta.as_str() {
                    "" | "media" | "média" => "media",
                    "alta" => "alta",
                    "baixa" => "baixa",
                    outra => {
                        return Err(format!(
                            "linha {}: prioridade desconhecida {outra:?} (alta, media, baixa)",
                            n + 1
                        ))
                    }
                };
                let para = campo(&mapa, "para");
                fam.recados.push(Recado {
                    de: mascarar(&de),
                    para: if para.is_empty() {
                        "todos".to_string()
                    } else {
                        mascarar(&para)
                    },
                    texto: mascarar(&texto_recado),
                    prioridade: prioridade.to_string(),
                    lido: matches!(mapa.get("lido"), Some(Valor::Bool(true))),
                    quando: campo(&mapa, "quando"),
                });
            }
            "memoria" | "memória" => {
                let titulo = campo(&mapa, "titulo");
                let quando = campo(&mapa, "quando");
                if titulo.is_empty() || quando.is_empty() {
                    return Err(format!("linha {}: memória pede titulo e quando", n + 1));
                }
                fam.memorias.push(Memoria {
                    titulo: mascarar(&titulo),
                    texto: mascarar(&campo(&mapa, "texto")),
                    autor: mascarar(&campo(&mapa, "autor")),
                    quando,
                });
            }
            outro => {
                return Err(format!(
                    "linha {}: tipo desconhecido {outro:?} (membro, rotina, recado, memoria)",
                    n + 1
                ));
            }
        }
    }
    Ok(fam)
}

/// Carga semanal por responsável: (nome, nº de rotinas, minutos),
/// incluindo membros declarados sem nenhuma rotina (0 min).
/// Ordenada por minutos desc, nome asc.
pub fn carga_por_responsavel(fam: &Familia) -> Vec<(String, usize, i64)> {
    let mut mapa: BTreeMap<String, (usize, i64)> = BTreeMap::new();
    for m in &fam.membros {
        mapa.entry(m.nome.clone()).or_default();
    }
    for r in &fam.rotinas {
        let e = mapa.entry(r.responsavel.clone()).or_default();
        e.0 += 1;
        e.1 += r.duracao();
    }
    let mut lista: Vec<(String, usize, i64)> =
        mapa.into_iter().map(|(n, (q, min))| (n, q, min)).collect();
    lista.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    lista
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conflito {
    pub responsavel: String,
    pub dia: String,
    pub a: String,
    pub b: String,
    pub sobreposicao_min: i64,
}

/// Mesmo responsável, mesmo dia, intervalos que se sobrepõem.
pub fn conflitos(fam: &Familia) -> Vec<Conflito> {
    let mut rotinas: Vec<&Rotina> = fam.rotinas.iter().collect();
    rotinas.sort_by(|a, b| {
        a.responsavel
            .cmp(&b.responsavel)
            .then_with(|| a.dia.cmp(&b.dia))
            .then_with(|| a.inicio_min.cmp(&b.inicio_min))
            .then_with(|| a.titulo.cmp(&b.titulo))
    });
    let mut lista = Vec::new();
    for i in 0..rotinas.len() {
        for j in (i + 1)..rotinas.len() {
            let (a, b) = (rotinas[i], rotinas[j]);
            if a.responsavel != b.responsavel || a.dia != b.dia {
                continue;
            }
            let sobreposicao = a.fim_min.min(b.fim_min) - a.inicio_min.max(b.inicio_min);
            if sobreposicao > 0 {
                lista.push(Conflito {
                    responsavel: a.responsavel.clone(),
                    dia: a.dia.clone(),
                    a: a.titulo.clone(),
                    b: b.titulo.clone(),
                    sobreposicao_min: sobreposicao,
                });
            }
        }
    }
    lista
}

/// Recados não lidos: prioridade alta primeiro, depois mais recentes.
pub fn recados_nao_lidos(fam: &Familia) -> Vec<&Recado> {
    let mut lista: Vec<&Recado> = fam.recados.iter().filter(|r| !r.lido).collect();
    lista.sort_by(|a, b| {
        peso_prioridade(&b.prioridade)
            .cmp(&peso_prioridade(&a.prioridade))
            .then_with(|| b.quando.cmp(&a.quando))
            .then_with(|| a.de.cmp(&b.de))
    });
    lista
}

/// Memórias da mais recente para a mais antiga.
pub fn memorias_recentes(fam: &Familia) -> Vec<&Memoria> {
    let mut lista: Vec<&Memoria> = fam.memorias.iter().collect();
    lista.sort_by(|a, b| {
        b.quando
            .cmp(&a.quando)
            .then_with(|| a.titulo.cmp(&b.titulo))
    });
    lista
}

/// Sugestões determinísticas de equilíbrio e atenção.
pub fn sugestoes(fam: &Familia) -> Vec<String> {
    let mut lista = Vec::new();
    let carga = carga_por_responsavel(fam);
    let com_carga: Vec<&(String, usize, i64)> = carga.iter().filter(|c| c.2 > 0).collect();
    if com_carga.len() >= 2 {
        let maior = com_carga.first().unwrap();
        let menor = com_carga.last().unwrap();
        let diferenca = maior.2 - menor.2;
        if diferenca >= 90 {
            lista.push(format!(
                "Equilíbrio: {} concentra {} min/semana e {} fica com {} min — considere passar cerca de {} min de rotina de {} para {}.",
                maior.0,
                maior.2,
                menor.0,
                menor.2,
                (diferenca + 1) / 2,
                maior.0,
                menor.0
            ));
        } else {
            lista.push(format!(
                "Equilíbrio: a carga está bem distribuída (diferença de {diferenca} min entre {} e {}).",
                maior.0, menor.0
            ));
        }
    }
    for c in conflitos(fam) {
        lista.push(format!(
            "Conflito: {} tem \"{}\" e \"{}\" se sobrepondo {} min na {}.",
            c.responsavel,
            c.a,
            c.b,
            c.sobreposicao_min,
            DIAS_NOMES[normalizar_dia(&c.dia).unwrap_or(0)]
        ));
    }
    let urgentes = recados_nao_lidos(fam)
        .iter()
        .filter(|r| r.prioridade == "alta")
        .count();
    if urgentes > 0 {
        lista.push(format!(
            "Atenção: {urgentes} recado(s) de prioridade alta ainda não lido(s) no quadro."
        ));
    }
    let sem_rotina: Vec<&str> = carga
        .iter()
        .filter(|c| c.2 == 0)
        .map(|c| c.0.as_str())
        .collect();
    if !sem_rotina.is_empty() && !fam.rotinas.is_empty() {
        lista.push(format!(
            "Sem rotina na semana: {} — talvez uma tarefa leve caiba aí.",
            sem_rotina.join(", ")
        ));
    }
    if fam.memorias.is_empty() {
        lista.push("Nenhuma memória registrada ainda — guardem a primeira!".to_string());
    }
    lista
}

fn rotina_json(r: &Rotina) -> String {
    format!(
        "{{\"titulo\":{},\"responsavel\":{},\"dia\":{},\"inicio\":{},\"fim\":{},\"duracao_min\":{},\"categoria\":{}}}",
        json::texto(&r.titulo),
        json::texto(&r.responsavel),
        json::texto(&r.dia),
        json::texto(&r.inicio),
        json::texto(&r.fim),
        r.duracao(),
        json::texto(&r.categoria)
    )
}

pub fn analisar_com_referencia(texto_jsonl: &str, referencia: &str) -> Result<String, String> {
    let fam = parse_jsonl(texto_jsonl)?;
    let total_min: i64 = fam.rotinas.iter().map(|r| r.duracao()).sum();
    let carga = carga_por_responsavel(&fam);
    let carga_json: Vec<String> = carga
        .iter()
        .map(|(nome, qtd, min)| {
            let pct = if total_min > 0 {
                (*min as f64) * 1000.0 / (total_min as f64)
            } else {
                0.0
            };
            format!(
                "{{\"responsavel\":{},\"rotinas\":{},\"minutos\":{},\"percentual\":{:.1}}}",
                json::texto(nome),
                qtd,
                min,
                (pct.round()) / 10.0
            )
        })
        .collect();
    let por_dia_json: Vec<String> = DIAS
        .iter()
        .enumerate()
        .map(|(i, dia)| {
            let do_dia: Vec<&Rotina> = fam.rotinas.iter().filter(|r| r.dia == *dia).collect();
            let min: i64 = do_dia.iter().map(|r| r.duracao()).sum();
            format!(
                "{{\"dia\":{},\"nome\":{},\"rotinas\":{},\"minutos\":{}}}",
                json::texto(dia),
                json::texto(DIAS_NOMES[i]),
                do_dia.len(),
                min
            )
        })
        .collect();
    let semana_json: Vec<String> = DIAS
        .iter()
        .enumerate()
        .map(|(i, dia)| {
            let mut do_dia: Vec<&Rotina> = fam.rotinas.iter().filter(|r| r.dia == *dia).collect();
            do_dia.sort_by(|a, b| {
                a.inicio_min
                    .cmp(&b.inicio_min)
                    .then_with(|| a.titulo.cmp(&b.titulo))
            });
            let itens: Vec<String> = do_dia.iter().map(|r| rotina_json(r)).collect();
            format!(
                "{{\"dia\":{},\"nome\":{},\"rotinas\":[{}]}}",
                json::texto(dia),
                json::texto(DIAS_NOMES[i]),
                itens.join(",")
            )
        })
        .collect();
    let conflitos_lista = conflitos(&fam);
    let conflitos_json: Vec<String> = conflitos_lista
        .iter()
        .map(|c| {
            format!(
                "{{\"responsavel\":{},\"dia\":{},\"a\":{},\"b\":{},\"sobreposicao_min\":{}}}",
                json::texto(&c.responsavel),
                json::texto(&c.dia),
                json::texto(&c.a),
                json::texto(&c.b),
                c.sobreposicao_min
            )
        })
        .collect();
    let nao_lidos = recados_nao_lidos(&fam);
    let recados_json: Vec<String> = nao_lidos
        .iter()
        .map(|r| {
            format!(
                "{{\"de\":{},\"para\":{},\"texto\":{},\"prioridade\":{},\"quando\":{}}}",
                json::texto(&r.de),
                json::texto(&r.para),
                json::texto(&r.texto),
                json::texto(&r.prioridade),
                json::texto(&r.quando)
            )
        })
        .collect();
    let memorias_json: Vec<String> = memorias_recentes(&fam)
        .iter()
        .map(|m| {
            format!(
                "{{\"titulo\":{},\"texto\":{},\"autor\":{},\"quando\":{}}}",
                json::texto(&m.titulo),
                json::texto(&m.texto),
                json::texto(&m.autor),
                json::texto(&m.quando)
            )
        })
        .collect();
    let membros_json: Vec<String> = fam
        .membros
        .iter()
        .map(|m| {
            format!(
                "{{\"nome\":{},\"papel\":{}}}",
                json::texto(&m.nome),
                json::texto(&m.papel)
            )
        })
        .collect();
    let sugestoes_json: Vec<String> = sugestoes(&fam).iter().map(|s| json::texto(s)).collect();
    Ok(format!(
        "{{\"simulacao_local\":true,\"referencia\":{},\"membros\":[{}],\"total_membros\":{},\"total_rotinas\":{},\"minutos_semana\":{},\"horas_semana\":\"{}h{:02}\",\"total_recados\":{},\"recados_nao_lidos\":{},\"total_memorias\":{},\"total_conflitos\":{},\"carga_por_responsavel\":[{}],\"por_dia\":[{}],\"semana\":[{}],\"conflitos\":[{}],\"recados\":[{}],\"memorias\":[{}],\"sugestoes\":[{}]}}",
        json::texto(referencia),
        membros_json.join(","),
        fam.membros.len(),
        fam.rotinas.len(),
        total_min,
        total_min / 60,
        total_min % 60,
        fam.recados.len(),
        nao_lidos.len(),
        fam.memorias.len(),
        conflitos_lista.len(),
        carga_json.join(","),
        por_dia_json.join(","),
        semana_json.join(","),
        conflitos_json.join(","),
        recados_json.join(","),
        memorias_json.join(","),
        sugestoes_json.join(",")
    ))
}

pub fn analisar(texto_jsonl: &str) -> Result<String, String> {
    analisar_com_referencia(texto_jsonl, REFERENCIA_DEMO)
}

/// Família fictícia da demo (referência fixa: quarta, 2026-12-16).
pub const DEMO_JSONL: &str = r#"{"tipo":"membro","nome":"Ana","papel":"mãe"}
{"tipo":"membro","nome":"Bruno","papel":"pai"}
{"tipo":"membro","nome":"Clara","papel":"filha, 16"}
{"tipo":"membro","nome":"Léo","papel":"filho, 9"}
{"tipo":"rotina","titulo":"Levar Léo à escola","responsavel":"Ana","dia":"seg","inicio":"07:30","fim":"08:10","categoria":"escola"}
{"tipo":"rotina","titulo":"Buscar Léo na escola","responsavel":"Bruno","dia":"seg","inicio":"17:30","fim":"18:10","categoria":"escola"}
{"tipo":"rotina","titulo":"Arrumar a mochila do Léo","responsavel":"Clara","dia":"seg","inicio":"20:00","fim":"20:20","categoria":"casa"}
{"tipo":"rotina","titulo":"Treino de vôlei","responsavel":"Clara","dia":"ter","inicio":"18:00","fim":"19:30","categoria":"esporte"}
{"tipo":"rotina","titulo":"Preparar o jantar","responsavel":"Bruno","dia":"ter","inicio":"19:00","fim":"20:00","categoria":"cozinha"}
{"tipo":"rotina","titulo":"Levar Léo à natação","responsavel":"Ana","dia":"qua","inicio":"16:00","fim":"17:00","categoria":"esporte"}
{"tipo":"rotina","titulo":"Ligação com a escola","responsavel":"Ana","dia":"qua","inicio":"16:30","fim":"17:10","categoria":"escola"}
{"tipo":"rotina","titulo":"Buscar Léo na natação","responsavel":"Bruno","dia":"qua","inicio":"17:00","fim":"17:30","categoria":"esporte"}
{"tipo":"rotina","titulo":"Revisar mochila e lição","responsavel":"Bruno","dia":"qui","inicio":"19:00","fim":"19:40","categoria":"escola"}
{"tipo":"rotina","titulo":"Ajudar Léo na leitura","responsavel":"Clara","dia":"qui","inicio":"19:30","fim":"20:00","categoria":"leitura"}
{"tipo":"rotina","titulo":"Compras da semana","responsavel":"Ana","dia":"sex","inicio":"18:00","fim":"19:00","categoria":"mercado"}
{"tipo":"rotina","titulo":"Pizza em família","responsavel":"Bruno","dia":"sex","inicio":"19:00","fim":"20:00","categoria":"cozinha"}
{"tipo":"rotina","titulo":"Passear com o cachorro","responsavel":"Clara","dia":"sab","inicio":"09:00","fim":"09:40","categoria":"pet"}
{"tipo":"rotina","titulo":"Organizar a despensa","responsavel":"Ana","dia":"sab","inicio":"10:00","fim":"11:00","categoria":"casa"}
{"tipo":"rotina","titulo":"Preparar o almoço de domingo","responsavel":"Bruno","dia":"dom","inicio":"11:00","fim":"12:30","categoria":"cozinha"}
{"tipo":"rotina","titulo":"Montar o álbum de fotos","responsavel":"Clara","dia":"dom","inicio":"15:00","fim":"15:45","categoria":"memórias"}
{"tipo":"recado","de":"Bruno","para":"todos","texto":"Amanhã saio mais cedo: quem busca o Léo às 17h30?","prioridade":"alta","lido":false,"quando":"2026-12-15T19:20"}
{"tipo":"recado","de":"Ana","para":"Bruno","texto":"Deixei a lista do mercado na geladeira, senha do app senha=mercado123","prioridade":"media","lido":false,"quando":"2026-12-15T20:05"}
{"tipo":"recado","de":"Clara","para":"todos","texto":"Álbum novo na sala, vejam as fotos do parque!","prioridade":"baixa","lido":true,"quando":"2026-12-14T18:00"}
{"tipo":"recado","de":"Ana","para":"todos","texto":"Hoje tem ligação com a escola às 16h30, não marcar nada por cima","prioridade":"alta","lido":false,"quando":"2026-12-16T07:15"}
{"tipo":"recado","de":"Léo","para":"Clara","texto":"Você me ajuda na leitura na quinta?","prioridade":"media","lido":true,"quando":"2026-12-15T21:00"}
{"tipo":"memoria","titulo":"Gol no treino do Léo","texto":"Ele comemorou correndo para a arquibancada.","autor":"Léo","quando":"2026-12-15"}
{"tipo":"memoria","titulo":"Piquenique no parque","texto":"Clara levou a câmera e rendeu o álbum novo.","autor":"Clara","quando":"2026-12-13"}
{"tipo":"memoria","titulo":"Primeira pizza caseira","texto":"Massa torta, forno enfumaçado e todo mundo repetiu.","autor":"Bruno","quando":"2026-12-06"}
{"tipo":"memoria","titulo":"O primeiro dente do Léo","texto":"Guardado na caixinha azul da estante.","autor":"Ana","quando":"2026-11-29"}
"#;

pub fn demo() -> String {
    analisar(DEMO_JSONL).expect("demo embutida é válida")
}
