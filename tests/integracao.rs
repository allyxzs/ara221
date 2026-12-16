use ara221::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command};
use std::time::Duration;

#[test]
fn demo_valores_conferidos() {
    let d = nucleo::demo();
    assert!(d.contains("\"referencia\":\"2026-12-16\""), "{d}");
    assert!(d.contains("\"total_membros\":4"), "{d}");
    assert!(d.contains("\"total_rotinas\":16"), "{d}");
    assert!(d.contains("\"minutos_semana\":805"), "{d}");
    assert!(d.contains("\"horas_semana\":\"13h25\""), "{d}");
    assert!(d.contains("\"recados_nao_lidos\":3"), "{d}");
    assert!(d.contains("\"total_memorias\":4"), "{d}");
    assert!(d.contains("\"total_conflitos\":1"), "{d}");
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
    assert_eq!(d, nucleo::demo(), "demo precisa ser determinística");
}

#[test]
fn carga_por_responsavel_ordenada_com_percentual() {
    let fam = nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap();
    let carga = nucleo::carga_por_responsavel(&fam);
    assert_eq!(carga[0], ("Bruno".to_string(), 6, 320));
    assert_eq!(carga[1], ("Ana".to_string(), 5, 260));
    assert_eq!(carga[2], ("Clara".to_string(), 5, 225));
    assert_eq!(carga[3], ("Léo".to_string(), 0, 0)); // membro sem rotina entra com 0
    let d = nucleo::demo();
    assert!(
        d.contains("\"responsavel\":\"Bruno\",\"rotinas\":6,\"minutos\":320,\"percentual\":39.8"),
        "{d}"
    );
}

#[test]
fn semana_sete_dias_com_minutos() {
    let d = nucleo::demo();
    for trecho in [
        "\"dia\":\"seg\",\"nome\":\"segunda\",\"rotinas\":3,\"minutos\":100",
        "\"dia\":\"ter\",\"nome\":\"terça\",\"rotinas\":2,\"minutos\":150",
        "\"dia\":\"qua\",\"nome\":\"quarta\",\"rotinas\":3,\"minutos\":130",
        "\"dia\":\"dom\",\"nome\":\"domingo\",\"rotinas\":2,\"minutos\":135",
    ] {
        assert!(d.contains(trecho), "faltou {trecho} em {d}");
    }
}

#[test]
fn conflito_mesma_pessoa_mesmo_dia() {
    let fam = nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap();
    let conflitos = nucleo::conflitos(&fam);
    assert_eq!(conflitos.len(), 1);
    assert_eq!(conflitos[0].responsavel, "Ana");
    assert_eq!(conflitos[0].dia, "qua");
    assert_eq!(conflitos[0].sobreposicao_min, 30);
    // Pessoas diferentes no mesmo horário não conflitam; encostar também não.
    let outra = nucleo::parse_jsonl(
        "{\"tipo\":\"rotina\",\"titulo\":\"A\",\"responsavel\":\"Ana\",\"dia\":\"seg\",\"inicio\":\"08:00\",\"fim\":\"09:00\"}\n\
         {\"tipo\":\"rotina\",\"titulo\":\"B\",\"responsavel\":\"Bruno\",\"dia\":\"seg\",\"inicio\":\"08:30\",\"fim\":\"09:30\"}\n\
         {\"tipo\":\"rotina\",\"titulo\":\"C\",\"responsavel\":\"Ana\",\"dia\":\"seg\",\"inicio\":\"09:00\",\"fim\":\"10:00\"}",
    )
    .unwrap();
    assert!(nucleo::conflitos(&outra).is_empty());
}

#[test]
fn recados_nao_lidos_por_prioridade_e_recencia() {
    let fam = nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap();
    let nao_lidos = nucleo::recados_nao_lidos(&fam);
    assert_eq!(nao_lidos.len(), 3);
    assert_eq!(nao_lidos[0].de, "Ana"); // alta mais recente (2026-12-16)
    assert_eq!(nao_lidos[0].prioridade, "alta");
    assert_eq!(nao_lidos[1].de, "Bruno"); // alta anterior
    assert_eq!(nao_lidos[2].prioridade, "media");
    assert!(nao_lidos.iter().all(|r| !r.lido));
}

#[test]
fn memorias_recentes_primeiro() {
    let fam = nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap();
    let memorias = nucleo::memorias_recentes(&fam);
    assert_eq!(memorias.len(), 4);
    assert_eq!(memorias[0].titulo, "Gol no treino do Léo");
    assert_eq!(memorias[0].quando, "2026-12-15");
    assert_eq!(memorias[3].quando, "2026-11-29");
}

#[test]
fn sugestoes_de_equilibrio_e_atencao() {
    let fam = nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap();
    let sugestoes = nucleo::sugestoes(&fam).join("\n");
    assert!(
        sugestoes.contains("Bruno concentra 320 min/semana"),
        "{sugestoes}"
    );
    assert!(sugestoes.contains("passar cerca de 48 min"), "{sugestoes}");
    assert!(
        sugestoes.contains("se sobrepondo 30 min na quarta"),
        "{sugestoes}"
    );
    assert!(
        sugestoes.contains("2 recado(s) de prioridade alta"),
        "{sugestoes}"
    );
    assert!(
        sugestoes.contains("Sem rotina na semana: Léo"),
        "{sugestoes}"
    );
}

#[test]
fn segredos_mascarados_na_saida() {
    let d = nucleo::demo();
    assert!(!d.contains("mercado123"), "senha vazou: {d}");
    assert!(d.contains("senha=••••"), "{d}");
    assert_eq!(
        nucleo::mascarar("Authorization Bearer abc123 token=xyz"),
        "Authorization Bearer •••• token=••••"
    );
    assert_eq!(nucleo::mascarar("liga 1198765-4321"), "liga ••••4321");
    assert_eq!(nucleo::mascarar("ana@exemplo.com"), "a•••@exemplo.com");
}

#[test]
fn dias_e_horas_normalizados_e_validados() {
    assert_eq!(nucleo::normalizar_dia("segunda-feira"), Some(0));
    assert_eq!(nucleo::normalizar_dia("Sábado"), Some(5));
    assert_eq!(nucleo::normalizar_dia("dom"), Some(6));
    assert_eq!(nucleo::normalizar_dia("feriado"), None);
    assert_eq!(nucleo::hora_para_minutos("07:30").unwrap(), 450);
    assert!(nucleo::hora_para_minutos("24:00").is_err());
    assert!(nucleo::hora_para_minutos("7h30").is_err());
}

#[test]
fn entradas_invalidas_geram_erro_descritivo() {
    let casos = [
        ("{\"tipo\":\"festa\"}", "tipo desconhecido"),
        (
            "{\"tipo\":\"rotina\",\"titulo\":\"X\",\"responsavel\":\"Ana\",\"dia\":\"feriado\",\"inicio\":\"08:00\",\"fim\":\"09:00\"}",
            "dia desconhecido",
        ),
        (
            "{\"tipo\":\"rotina\",\"titulo\":\"X\",\"responsavel\":\"Ana\",\"dia\":\"seg\",\"inicio\":\"09:00\",\"fim\":\"08:00\"}",
            "precisa ser depois",
        ),
        (
            "{\"tipo\":\"recado\",\"de\":\"Ana\",\"texto\":\"oi\",\"prioridade\":\"urgentissima\"}",
            "prioridade desconhecida",
        ),
        ("{\"tipo\":\"memoria\",\"titulo\":\"Sem data\"}", "titulo e quando"),
        ("não é json", "linha 1"),
    ];
    for (entrada, trecho) in casos {
        let erro = nucleo::parse_jsonl(entrada).unwrap_err();
        assert!(erro.contains(trecho), "{entrada} → {erro}");
    }
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("16 rotinas"), "{g}");
    assert!(g.contains("805 min/semana"), "{g}");
    assert!(g.contains("320 min · 6 rotinas"), "{g}");
    assert!(g.contains("3 recados não lidos · 1 conflito"), "{g}");
}

#[test]
fn json_objeto_plano_e_escapes() {
    let m = json::parse_objeto("{\"a\":\"oi \\\"família\\\"\",\"n\":42,\"b\":true}").unwrap();
    assert_eq!(m["a"], json::Valor::Texto("oi \"família\"".to_string()));
    assert_eq!(m["n"], json::Valor::Numero(42.0));
    assert_eq!(m["b"], json::Valor::Bool(true));
}

#[test]
fn pagina_tem_quadro_semana_e_paleta_rose() {
    for trecho in [
        "Família",
        "Quadro de",
        "Semana da",
        "127.0.0.1:2210",
        "#ff5c8a",
        "nota",
        "/api/demo",
        "/api/analisar",
    ] {
        assert!(web::PAGINA.contains(trecho), "página sem {trecho}");
    }
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisitar(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).expect("conectar no servidor");
    fluxo
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 12210u16;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara221"))
        .args(["serve", "--porta", &porta.to_string()])
        .spawn()
        .expect("subir servidor");
    let _servidor = Servidor(filho);
    // Espera o servidor aceitar conexões (sem dormir fixo longo).
    let mut no_ar = false;
    for _ in 0..100 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            no_ar = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(no_ar, "servidor não subiu na porta {porta}");

    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(
        health.contains("{\"ok\":true,\"agente\":\"ara221\",\"porta\":2210}"),
        "{health}"
    );

    let demo = requisitar(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"total_rotinas\":16"), "{demo}");

    let corpo = "{\"tipo\":\"rotina\",\"titulo\":\"Buscar na escola\",\"responsavel\":\"Ana\",\"dia\":\"seg\",\"inicio\":\"17:30\",\"fim\":\"18:10\"}\n\
                 {\"tipo\":\"recado\",\"de\":\"Ana\",\"texto\":\"senha=abc123 no quadro\",\"prioridade\":\"alta\"}";
    let post = requisitar(
        porta,
        &format!(
            "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("\"total_rotinas\":1"), "{post}");
    assert!(post.contains("\"minutos_semana\":40"), "{post}");
    assert!(!post.contains("abc123"), "segredo vazou no POST: {post}");
    assert!(post.contains("senha=••••"), "{post}");

    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("text/html"), "{pagina}");
    assert!(pagina.contains("Família"), "{pagina}");

    let erro = requisitar(
        porta,
        "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: 4\r\n\r\nlixo",
    );
    assert!(erro.contains("400 Bad Request"), "{erro}");
}
