//! Interface-objeto: quadro de recados da cozinha em dashboard escuro
//! premium — vinho/preto rosé, vidro fosco, neon rosé pontual, notas
//! fixadas com alfinete e a semana da família em grade de 7 dias.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 221 — Família Conectada</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Inter,system-ui,'Segoe UI',sans-serif;color:#f7e8ee;min-height:100vh;
background:radial-gradient(900px 480px at 12% -8%,#5c1230 0,transparent 60%),
radial-gradient(800px 520px at 105% 8%,#3d0a24 0,transparent 55%),
linear-gradient(160deg,#1a0812 0,#12060d 55%,#0d040a 100%)}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
.marca{display:flex;gap:14px;align-items:center}
.logo{width:54px;height:54px;border-radius:16px;display:grid;place-items:center;font-size:26px;
background:linear-gradient(145deg,#ff5c8a,#8e1e46);box-shadow:0 0 26px #ff5c8a66}
h1{margin:0;font-size:30px;letter-spacing:.3px}
h1 span{color:#ff8fab}
.sub{margin:2px 0 0;color:#cfa7b8;font-size:14px}
nav{display:flex;gap:8px;flex-wrap:wrap}
nav a{color:#ffd9e4;text-decoration:none;padding:8px 16px;border-radius:999px;font-size:14px;
background:rgba(255,182,193,.08);border:1px solid rgba(255,143,171,.35);backdrop-filter:blur(8px)}
nav a:hover,nav a.ativo{background:linear-gradient(90deg,#ff5c8a,#c22a5c);color:#fff;
box-shadow:0 0 18px #ff5c8a55}
.numeros{display:grid;grid-template-columns:repeat(4,1fr);gap:14px;margin:22px 0}
@media(max-width:820px){.numeros{grid-template-columns:repeat(2,1fr)}}
.cartao{background:rgba(255,214,224,.06);border:1px solid rgba(255,143,171,.22);
border-radius:20px;padding:18px;backdrop-filter:blur(10px);
box-shadow:inset 0 1px 0 rgba(255,255,255,.08),0 14px 30px rgba(0,0,0,.35)}
.cartao .rotulo{color:#cfa7b8;font-size:13px;text-transform:uppercase;letter-spacing:1.2px}
.cartao .valor{font-size:44px;font-weight:800;line-height:1.1;color:#fff}
.cartao .valor em{font-style:normal;color:#ff8fab}
.cartao .detalhe{color:#e5c3d1;font-size:13px}
h2{margin:26px 0 12px;font-size:20px}
h2 span{color:#ff8fab}
/* quadro de recados: notas fixadas */
.quadro{position:relative;border-radius:24px;padding:22px 18px 18px;
background:linear-gradient(150deg,rgba(94,18,48,.55),rgba(30,8,20,.65));
border:1px solid rgba(255,143,171,.30);backdrop-filter:blur(10px);
box-shadow:inset 0 1px 0 rgba(255,255,255,.07),0 18px 36px rgba(0,0,0,.4)}
.notas{display:grid;grid-template-columns:repeat(auto-fill,minmax(215px,1fr));gap:16px}
.nota{position:relative;border-radius:6px 6px 14px 14px;padding:20px 14px 14px;color:#3a1020;
background:linear-gradient(165deg,#ffe3ec,#ffc2d4);box-shadow:0 10px 18px rgba(0,0,0,.45);
transition:transform .18s}
.nota:nth-child(odd){transform:rotate(-1.6deg)}
.nota:nth-child(even){transform:rotate(1.4deg)}
.nota:hover{transform:rotate(0) translateY(-3px)}
.nota::before{content:"";position:absolute;top:7px;left:50%;transform:translateX(-50%);
width:14px;height:14px;border-radius:50%;
background:radial-gradient(circle at 35% 30%,#ffd9e4,#ff2e6e 65%,#8e1e46);
box-shadow:0 0 10px #ff5c8a99,0 2px 4px rgba(0,0,0,.5)}
.nota .de{font-weight:800;font-size:14px}
.nota .para{color:#7a3350;font-size:12px}
.nota p{margin:7px 0;font-size:14px;line-height:1.45}
.nota .meta{font-size:11px;color:#7a3350;display:flex;justify-content:space-between;gap:8px}
.prio{border-radius:999px;padding:1px 9px;font-weight:800;color:#fff;background:#c22a5c}
.prio.media{background:#a34a72}.prio.baixa{background:#7a5570}
/* semana da família: grade dos 7 dias */
.semana{display:grid;grid-template-columns:repeat(7,1fr);gap:10px}
@media(max-width:980px){.semana{grid-template-columns:repeat(4,1fr)}}
@media(max-width:620px){.semana{grid-template-columns:repeat(2,1fr)}}
.dia{background:rgba(255,214,224,.05);border:1px solid rgba(255,143,171,.18);
border-radius:18px;padding:12px;min-height:150px;backdrop-filter:blur(8px)}
.dia.hoje{border-color:#ff5c8a;box-shadow:0 0 20px #ff5c8a44}
.dia h3{margin:0 0 2px;font-size:14px;text-transform:capitalize}
.dia .min{color:#ff8fab;font-weight:800;font-size:13px;margin-bottom:8px}
.rotina{border-left:3px solid #ff5c8a;background:rgba(255,92,138,.10);
border-radius:8px;padding:6px 8px;margin-bottom:7px;font-size:12px;line-height:1.4}
.rotina b{display:block;font-size:12.5px}
.rotina .quem{color:#ffb3c6}
.colunas{display:grid;grid-template-columns:1fr 1fr;gap:14px}
@media(max-width:820px){.colunas{grid-template-columns:1fr}}
.barra-linha{display:grid;grid-template-columns:74px 1fr 86px;gap:10px;align-items:center;
margin:10px 0;font-size:14px}
.trilho{height:14px;border-radius:999px;background:rgba(255,214,224,.10);overflow:hidden}
.preenchimento{height:100%;border-radius:999px;
background:linear-gradient(90deg,#8e1e46,#ff5c8a,#ffb3c6);box-shadow:0 0 12px #ff5c8a77}
.memoria{display:flex;gap:12px;padding:10px 0;border-bottom:1px dashed rgba(255,143,171,.25)}
.memoria:last-child{border-bottom:0}
.memoria .data{color:#ff8fab;font-weight:800;font-size:13px;white-space:nowrap;padding-top:2px}
.memoria b{display:block}
.memoria span{color:#e5c3d1;font-size:13px}
.sugestao{background:rgba(255,92,138,.10);border:1px solid rgba(255,143,171,.30);
border-radius:14px;padding:11px 14px;margin:9px 0;font-size:14px;line-height:1.5}
textarea{width:100%;min-height:130px;border-radius:14px;padding:12px;font:inherit;font-size:12.5px;
color:#ffe9f0;background:rgba(10,3,8,.55);border:1px solid rgba(255,143,171,.35)}
button{border:0;cursor:pointer;font:inherit;font-weight:800;color:#fff;border-radius:999px;
padding:11px 22px;background:linear-gradient(90deg,#ff5c8a,#c22a5c);box-shadow:0 0 18px #ff5c8a55}
button:hover{filter:brightness(1.12)}
.nota-rodape{color:#cfa7b8;font-size:13px;line-height:1.55}
</style></head><body>
<div class="wrap">
<header>
  <div class="marca"><div class="logo">♥</div>
    <div><h1>Família <span>Conectada</span></h1>
    <p class="sub">ARA 221 · rotinas, recados e memórias — 127.0.0.1:2210, nada sai de casa</p></div>
  </div>
  <nav>
    <a href="#recados" class="ativo">Recados</a><a href="#semana">Semana</a>
    <a href="#equilibrio">Equilíbrio</a><a href="#memorias">Memórias</a>
  </nav>
</header>

<section class="numeros" aria-label="Resumo da semana">
  <div class="cartao"><div class="rotulo">Rotinas na semana</div>
    <div class="valor" id="n-rotinas">–</div><div class="detalhe" id="d-horas">…</div></div>
  <div class="cartao"><div class="rotulo">Recados não lidos</div>
    <div class="valor"><em id="n-recados">–</em></div><div class="detalhe">fixados no quadro abaixo</div></div>
  <div class="cartao"><div class="rotulo">Conflitos de horário</div>
    <div class="valor" id="n-conflitos">–</div><div class="detalhe">mesma pessoa, mesmo dia</div></div>
  <div class="cartao"><div class="rotulo">Memórias guardadas</div>
    <div class="valor" id="n-memorias">–</div><div class="detalhe" id="d-membros">…</div></div>
</section>

<h2 id="recados">Quadro de <span>recados</span></h2>
<section class="quadro"><div class="notas" id="notas"></div></section>

<h2 id="semana">Semana da <span>família</span></h2>
<section class="semana" id="grade-semana"></section>

<div class="colunas">
  <section>
    <h2 id="equilibrio">Carga &amp; <span>equilíbrio</span></h2>
    <div class="cartao" id="carga"></div>
    <div id="sugestoes"></div>
  </section>
  <section>
    <h2 id="memorias">Memórias <span>recentes</span></h2>
    <div class="cartao" id="lista-memorias"></div>
  </section>
</div>

<h2>Analisar a <span>sua família</span></h2>
<section class="cartao">
  <p class="nota-rodape">Cole um JSONL (uma linha por item: <code>membro</code>, <code>rotina</code>
  com dia/inicio/fim/responsavel, <code>recado</code>, <code>memoria</code>). Análise 100% local;
  segredos são mascarados (••••) antes de aparecer.</p>
  <textarea id="jsonl" aria-label="Família em JSONL"
    placeholder='{"tipo":"rotina","titulo":"Buscar na escola","responsavel":"Ana","dia":"seg","inicio":"17:30","fim":"18:10"}'></textarea>
  <p><button id="analisar">Fixar no quadro</button> <span id="resultado" class="nota-rodape"></span></p>
</section>
<p class="nota-rodape" id="rodape"></p>
</div>
<script>
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function mostrar(d){
  document.getElementById('n-rotinas').textContent=d.total_rotinas;
  document.getElementById('d-horas').textContent=d.horas_semana+' de rotinas ('+d.minutos_semana+' min)';
  document.getElementById('n-recados').textContent=d.recados_nao_lidos;
  document.getElementById('n-conflitos').textContent=d.total_conflitos;
  document.getElementById('n-memorias').textContent=d.total_memorias;
  document.getElementById('d-membros').textContent=d.membros.map(m=>m.nome).join(' · ');
  document.getElementById('notas').innerHTML=d.recados.map(r=>
    '<article class="nota"><div class="de">'+esc(r.de)+'</div>'+
    '<div class="para">para '+esc(r.para)+'</div><p>'+esc(r.texto)+'</p>'+
    '<div class="meta"><span>'+esc(r.quando)+'</span>'+
    '<span class="prio '+esc(r.prioridade)+'">'+esc(r.prioridade)+'</span></div></article>'
  ).join('')||'<p>Nenhum recado esperando. Quadro limpo!</p>';
  const hoje='qua'; // referência fixa da demo: quarta, 2026-12-16
  document.getElementById('grade-semana').innerHTML=d.semana.map((dia,i)=>
    '<div class="dia'+(dia.dia===hoje?' hoje':'')+'"><h3>'+esc(dia.nome)+'</h3>'+
    '<div class="min">'+d.por_dia[i].minutos+' min</div>'+
    dia.rotinas.map(r=>'<div class="rotina"><b>'+esc(r.titulo)+'</b>'+
      esc(r.inicio)+'–'+esc(r.fim)+' · <span class="quem">'+esc(r.responsavel)+'</span></div>').join('')+
    '</div>').join('');
  const maior=Math.max(1,...d.carga_por_responsavel.map(c=>c.minutos));
  document.getElementById('carga').innerHTML=d.carga_por_responsavel.map(c=>
    '<div class="barra-linha"><span>'+esc(c.responsavel)+'</span>'+
    '<div class="trilho"><div class="preenchimento" style="width:'+
    Math.round(c.minutos*100/maior)+'%"></div></div>'+
    '<span>'+c.minutos+' min · '+c.percentual+'%</span></div>').join('');
  document.getElementById('sugestoes').innerHTML=d.sugestoes.map(s=>
    '<div class="sugestao">'+esc(s)+'</div>').join('');
  document.getElementById('lista-memorias').innerHTML=d.memorias.map(m=>
    '<div class="memoria"><div class="data">'+esc(m.quando)+'</div><div><b>'+esc(m.titulo)+
    '</b><span>'+esc(m.texto)+(m.autor?' — '+esc(m.autor):'')+'</span></div></div>').join('')
    ||'<p>Nenhuma memória ainda.</p>';
  document.getElementById('rodape').textContent=
    'Referência: '+d.referencia+' · simulação local, dados fictícios na demo · segredos mascarados (••••)';
}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('analisar').onclick=async()=>{
  const r=await fetch('/api/analisar',{method:'POST',
    body:document.getElementById('jsonl').value});
  const d=await r.json();
  document.getElementById('resultado').textContent=d.erro?
    '⚠️ '+d.erro:'✅ '+d.total_rotinas+' rotina(s), '+d.recados_nao_lidos+
    ' recado(s) não lido(s), '+d.total_conflitos+' conflito(s).';
  if(!d.erro) mostrar(d);
};
</script></body></html>
"##;
