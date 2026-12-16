//! Gráfico SVG determinístico gerado pelo próprio agente (demo):
//! carga de rotinas por responsável, em vinho/rosé sobre preto rosé.

use crate::nucleo;

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let fam = nucleo::parse_jsonl(nucleo::DEMO_JSONL).expect("demo válida");
    let carga = nucleo::carga_por_responsavel(&fam);
    let total_min: i64 = fam.rotinas.iter().map(|r| r.duracao()).sum();
    let nao_lidos = nucleo::recados_nao_lidos(&fam).len();
    let conflitos = nucleo::conflitos(&fam).len();
    let maior = carga.iter().map(|c| c.2).max().unwrap_or(1).max(1);
    let cores = [
        "#ff5c8a", "#ff8fab", "#ffb3c6", "#c22a5c", "#a34a72", "#7a3350",
    ];
    let mut barras = String::new();
    let mut y = 118;
    for (i, (nome, qtd, min)) in carga.iter().enumerate() {
        let largura = 400 * (*min as usize) / (maior as usize);
        barras.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#f7e8ee\">{}</text>\
             <rect x=\"130\" y=\"{y}\" width=\"400\" height=\"24\" rx=\"12\" fill=\"#ffffff14\"/>\
             <rect x=\"130\" y=\"{y}\" width=\"{largura}\" height=\"24\" rx=\"12\" fill=\"{}\"/>\
             <text x=\"545\" y=\"{}\" font-size=\"15\" fill=\"#ffb3c6\">{min} min · {qtd} rotinas</text>\n",
            y + 17,
            escapar(nome),
            cores[i % cores.len()],
            y + 17
        ));
        y += 42;
    }
    // Mini-grade da semana: 7 colunas com minutos por dia.
    let mut dias = String::new();
    let max_dia = nucleo::DIAS
        .iter()
        .map(|dia| {
            fam.rotinas
                .iter()
                .filter(|r| r.dia == *dia)
                .map(|r| r.duracao())
                .sum::<i64>()
        })
        .max()
        .unwrap_or(1)
        .max(1);
    for (i, dia) in nucleo::DIAS.iter().enumerate() {
        let min: i64 = fam
            .rotinas
            .iter()
            .filter(|r| r.dia == *dia)
            .map(|r| r.duracao())
            .sum();
        let altura = (56 * min / max_dia) as usize;
        let x = 40 + i * 92;
        let destaque = if *dia == "qua" { "#ff5c8a" } else { "#8e1e46" };
        dias.push_str(&format!(
            "<rect x=\"{x}\" y=\"{}\" width=\"64\" height=\"{altura}\" rx=\"10\" fill=\"{destaque}\"/>\
             <text x=\"{}\" y=\"392\" font-size=\"13\" fill=\"#cfa7b8\" text-anchor=\"middle\">{dia}</text>\
             <text x=\"{}\" y=\"{}\" font-size=\"13\" fill=\"#ffb3c6\" text-anchor=\"middle\">{min}</text>\n",
            372 - altura,
            x + 32,
            x + 32,
            364 - altura
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"420\" \
         viewBox=\"0 0 720 420\" font-family=\"Inter, system-ui, sans-serif\">\n\
         <defs><linearGradient id=\"fundo\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"#2a0a1a\"/><stop offset=\"1\" stop-color=\"#12060d\"/>\
         </linearGradient></defs>\n\
         <rect width=\"720\" height=\"420\" fill=\"url(#fundo)\"/>\n\
         <text x=\"40\" y=\"46\" font-size=\"25\" font-weight=\"700\" fill=\"#f7e8ee\">ARA 221 — Família Conectada</text>\n\
         <text x=\"40\" y=\"74\" font-size=\"15\" fill=\"#cfa7b8\">demo local (2026-12-16): {} rotinas · \
         {total_min} min/semana · {nao_lidos} recados não lidos · {conflitos} conflito</text>\n\
         <text x=\"40\" y=\"102\" font-size=\"14\" fill=\"#ff8fab\">carga por responsável</text>\n\
         {barras}\
         <text x=\"40\" y=\"306\" font-size=\"14\" fill=\"#ff8fab\">minutos por dia da semana</text>\n\
         {dias}</svg>\n",
        fam.rotinas.len()
    )
}
