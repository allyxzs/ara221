<p align="center"><img src="assets/demo.gif" alt="ARA 221 Família Conectada em ação: notas sendo fixadas no quadro de recados e o ponto neon percorrendo a semana" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 221: nota fixada com coração sob o telhado de casa" width="96"></p>

<h1 align="center">ARA 221 — Família Conectada</h1>

<p align="center"><b>Rotinas, recados e memórias da família num quadro só — dentro de casa, sem sair da máquina.</b></p>

<p align="center">Rust · só biblioteca padrão · 127.0.0.1:2210 · local e privado</p>

## O que faz

O **Família Conectada** é o quadro da cozinha em versão digital e honesta:
você descreve a família num arquivo JSONL local (membros, rotinas por dia da
semana, recados e memórias) e ele responde, sem nuvem e sem conta:

- **Carga por responsável** — minutos e percentual da semana de cada pessoa
  (quem está carregando a casa nas costas aparece na hora);
- **Semana da família** — grade dos 7 dias com as rotinas em ordem de horário;
- **Conflitos de horário** — mesma pessoa, mesmo dia, intervalos sobrepostos,
  com a sobreposição em minutos;
- **Quadro de recados** — não lidos primeiro por prioridade (alta → baixa) e
  depois por recência, como notas fixadas com alfinete;
- **Memórias recentes** — da mais nova para a mais antiga;
- **Sugestões de equilíbrio** — redistribuição quando a diferença de carga
  passa de 90 min/semana, alertas de conflito e de recado urgente esperando.

Segredos que aparecerem na entrada (`senha=…`, `token=…`, `Bearer …`,
e-mails, telefones longos) são **mascarados (••••)** antes de qualquer saída.

## Exemplo conferido (demo)

A demo usa uma família fictícia (Ana, Bruno, Clara e Léo) com referência fixa
em **2026-12-16** — saída determinística, 100% offline:

```console
$ ./bin/ara221 demo
{"simulacao_local":true,"referencia":"2026-12-16",...,"total_rotinas":16,
 "minutos_semana":805,"horas_semana":"13h25",...,"recados_nao_lidos":3,
 "total_memorias":4,"total_conflitos":1,
 "carga_por_responsavel":[{"responsavel":"Bruno","rotinas":6,"minutos":320,"percentual":39.8},
 {"responsavel":"Ana","rotinas":5,"minutos":260,"percentual":32.3},
 {"responsavel":"Clara","rotinas":5,"minutos":225,"percentual":28.0},
 {"responsavel":"Léo","rotinas":0,"minutos":0,"percentual":0.0}], ...}
```

Ou seja: 16 rotinas somando **805 min (13h25)** na semana, Bruno com a maior
carga (320 min, 39,8%), **1 conflito** (Ana, quarta: "Levar Léo à natação" ×
"Ligação com a escola", 30 min de sobreposição) e **3 recados não lidos** —
a sugestão de equilíbrio pede para passar cerca de 48 min de rotina do Bruno
para a Clara.

```console
$ ./bin/ara221 recados exemplo/familia.jsonl
[alta] Ana → todos (2026-12-16T07:15): Hoje tem ligação com a escola às 16h30, não marcar nada por cima
[alta] Bruno → todos (2026-12-15T19:20): Amanhã saio mais cedo: quem busca o Léo às 17h30?
[media] Ana → Bruno (2026-12-15T20:05): Deixei a lista do mercado na geladeira, senha do app senha=••••
3 recado(s) não lido(s) no quadro
```

## A interface

Dashboard escuro premium em **vinho/preto rosé**, vidro fosco, neon rosé
pontual, cartões arredondados, pílulas de navegação e números grandes. O
componente-herói é o **quadro de recados** com notas fixadas (alfinete neon,
leve rotação, endireita no hover), ao lado da **grade dos 7 dias** da semana
com a quarta-feira em destaque.

<p align="center"><img src="assets/print.png" alt="Print da interface: números grandes, quadro de recados com notas fixadas e grade da semana em vinho/rosé" width="820"></p>

<p align="center"><img src="assets/grafico.svg" alt="Gráfico gerado pelo próprio agente: carga por responsável e minutos por dia da semana" width="720"></p>

## Como rodar

Pré-requisito: Rust/cargo no `PATH` (nenhuma crate externa é baixada).

```console
$ make demo        # demonstração offline (família fictícia)
$ make serve       # interface web em http://127.0.0.1:2210
$ ./bin/ara221 semana exemplo/familia.jsonl
$ ./bin/ara221 recados exemplo/familia.jsonl
$ ./bin/ara221 memorias exemplo/familia.jsonl
$ ./bin/ara221 grafico assets/grafico.svg
$ ./bin/ara221 --version
```

### Formato da entrada (JSONL)

Uma linha por item, arquivo seu, na sua máquina:

```jsonl
{"tipo":"membro","nome":"Ana","papel":"mãe"}
{"tipo":"rotina","titulo":"Buscar na escola","responsavel":"Ana","dia":"seg","inicio":"17:30","fim":"18:10","categoria":"escola"}
{"tipo":"recado","de":"Bruno","para":"todos","texto":"Quem busca o Léo amanhã?","prioridade":"alta","lido":false,"quando":"2026-12-15T19:20"}
{"tipo":"memoria","titulo":"Piquenique no parque","texto":"Rendeu o álbum novo.","autor":"Clara","quando":"2026-12-13"}
```

- `dia`: `seg ter qua qui sex sab dom` (aceita também `segunda-feira`,
  `sábado`, …);
- `inicio`/`fim`: `HH:MM`, com fim depois do início;
- `prioridade` do recado: `alta`, `media` (padrão) ou `baixa`;
- o comando `semana` aceita `--referencia AAAA-MM-DD` (padrão: a referência
  fixa da demo, 2026-12-16).

## API JSON (local)

| Rota | O que devolve |
|---|---|
| `GET /` | a página do quadro (HTML único, sem CDN) |
| `GET /api/health` | `{"ok":true,"agente":"ara221","porta":2210}` |
| `GET /api/demo` | análise da família fictícia da demo |
| `POST /api/analisar` | análise do JSONL enviado no corpo (alias: `POST /api/semana`) |

Erro de entrada devolve `400` com `{"erro":"linha N: …"}` descritivo.

## Testes

```console
$ make check   # cargo test + gráfico byte a byte + comando principal no exemplo
```

14 testes de integração cobrem: valores conferidos da demo, carga e
percentuais, grade dos 7 dias, conflito (e o que **não** é conflito),
ordenação de recados e memórias, sugestões, mascaramento de segredos,
validação de dias/horas/entradas, gráfico determinístico e o servidor de
verdade (health, demo, POST com segredo mascarado, página e erro 400).

## Privacidade

- Servidor só em `127.0.0.1:2210`; nenhuma rede externa, CDN ou telemetria.
- Zero dependências: só a biblioteca padrão do Rust.
- Os dados são os do arquivo que você indicar; nada é enviado para lugar
  nenhum e segredos são mascarados em toda saída (CLI, API e página).
- A demo e o exemplo usam nomes e situações **fictícios**.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
