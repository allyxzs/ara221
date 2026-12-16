//! ARA 221 — Família Conectada (CLI + servidor local 127.0.0.1:2210).

use ara221::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 221 Família Conectada — rotinas, recados e memórias compartilhadas.

Uso: ara221 <comando> [opções]

Comandos:
  demo                            demonstração offline (família fictícia,
                                  referência fixa 2026-12-16)
  semana ARQUIVO.jsonl [--referencia AAAA-MM-DD]
                                  análise completa da semana em JSON: carga
                                  por responsável, grade dos 7 dias, conflitos,
                                  recados não lidos, memórias e sugestões
  recados ARQUIVO.jsonl           recados não lidos, prioridade alta primeiro
  memorias ARQUIVO.jsonl          memórias da mais recente para a mais antiga
  grafico [ARQUIVO]               gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]               interface web em 127.0.0.1:2210
  --version / --help

Entrada JSONL, uma linha por item:
  {\"tipo\":\"membro\",\"nome\":\"Ana\",\"papel\":\"mãe\"}
  {\"tipo\":\"rotina\",\"titulo\":\"Buscar na escola\",\"responsavel\":\"Ana\",
   \"dia\":\"seg\",\"inicio\":\"17:30\",\"fim\":\"18:10\",\"categoria\":\"escola\"}
  {\"tipo\":\"recado\",\"de\":\"Bruno\",\"para\":\"todos\",\"texto\":\"...\",
   \"prioridade\":\"alta\",\"lido\":false,\"quando\":\"2026-12-15T19:20\"}
  {\"tipo\":\"memoria\",\"titulo\":\"Piquenique\",\"texto\":\"...\",
   \"autor\":\"Clara\",\"quando\":\"2026-12-13\"}

Tudo local e privado: sem rede externa, sem telemetria.
Segredos na entrada são mascarados na saída (••••).
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|j| j[0] == nome).map(|j| j[1].clone())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(
            &mut fluxo,
            "200 OK",
            "text/html; charset=utf-8",
            web::PAGINA,
        ),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara221\",\"porta\":2210}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/analisar") | ("POST", "/api/semana") => match nucleo::analisar(&corpo) {
            Ok(json) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &json,
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 221 Família Conectada em http://127.0.0.1:{porta} (Ctrl+C para parar)");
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
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara221 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "semana" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            let referencia =
                opcao(resto, "--referencia").unwrap_or_else(|| nucleo::REFERENCIA_DEMO.to_string());
            println!(
                "{}",
                nucleo::analisar_com_referencia(&ler_arquivo(caminho)?, &referencia)?
            );
            Ok(())
        }
        "recados" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            let fam = nucleo::parse_jsonl(&ler_arquivo(caminho)?)?;
            let nao_lidos = nucleo::recados_nao_lidos(&fam);
            for r in &nao_lidos {
                println!(
                    "[{}] {} → {} ({}): {}",
                    r.prioridade, r.de, r.para, r.quando, r.texto
                );
            }
            println!("{} recado(s) não lido(s) no quadro", nao_lidos.len());
            Ok(())
        }
        "memorias" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            let fam = nucleo::parse_jsonl(&ler_arquivo(caminho)?)?;
            let memorias = nucleo::memorias_recentes(&fam);
            for m in &memorias {
                println!("{} · {} — {} ({})", m.quando, m.titulo, m.texto, m.autor);
            }
            println!("{} memória(s) guardada(s)", memorias.len());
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
                .unwrap_or(2210);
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
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
