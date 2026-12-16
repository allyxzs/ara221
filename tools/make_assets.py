#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (960x540) com PIL.

Cena: o dashboard escuro real do ARA 221 — vinho/preto rosé, vidro
fosco, pílulas de navegação, números grandes, quadro de recados com
notas fixadas e a grade dos 7 dias da semana. Dados reais da demo
(16 rotinas, 805 min, 3 recados não lidos, 1 conflito, 4 memórias).
Na animação as notas são fixadas uma a uma e um ponto neon rosé
percorre os dias da semana.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 960, 540

FUNDO_TOPO = (42, 10, 26)
FUNDO_BASE = (13, 4, 10)
VIDRO = (52, 20, 38)
BORDA = (150, 70, 102)
ROSE = (255, 92, 138)
ROSE_CLARO = (255, 179, 198)
TEXTO = (247, 232, 238)
MUDO = (207, 167, 184)
NOTA_TOPO = (255, 227, 236)
NOTA_BASE = (255, 194, 212)
NOTA_TEXTO = (58, 16, 32)

NUMEROS = [("ROTINAS NA SEMANA", "16", "13h25 · 805 min"),
           ("RECADOS NÃO LIDOS", "3", "fixados no quadro"),
           ("CONFLITOS", "1", "Ana · quarta, 30 min"),
           ("MEMÓRIAS", "4", "Ana · Bruno · Clara · Léo")]

NOTAS = [("Ana", "alta", "Ligação c/ a escola\nàs 16h30 hoje!"),
         ("Bruno", "alta", "Quem busca o Léo\nàs 17h30 amanhã?"),
         ("Ana", "media", "Lista do mercado\nna geladeira")]

DIAS = [("seg", 100), ("ter", 150), ("qua", 130), ("qui", 70),
        ("sex", 120), ("sab", 100), ("dom", 135)]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = "/usr/share/fonts/truetype/dejavu/" + nome
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def gradiente_vertical(img, topo, base):
    dr = ImageDraw.Draw(img)
    for y in range(A):
        t = y / A
        cor = tuple(int(topo[i] + (base[i] - topo[i]) * t) for i in range(3))
        dr.line([(0, y), (L, y)], fill=cor)


def cartao(dr, caixa, raio=18):
    dr.rounded_rectangle(caixa, raio, fill=VIDRO, outline=BORDA, width=1)
    x0, y0, x1, _ = caixa
    dr.line([(x0 + raio, y0 + 1), (x1 - raio, y0 + 1)], fill=(120, 70, 95), width=1)


def nota_fixada(img, x, y, largura, altura, de, prioridade, texto, progresso):
    """Nota rosé com alfinete; progresso 0..1 faz a nota descer e firmar."""
    if progresso <= 0:
        return
    desloc = int((1 - progresso) * -26)
    nota = Image.new("RGBA", (largura, altura), (0, 0, 0, 0))
    dr = ImageDraw.Draw(nota)
    for yy in range(altura):
        t = yy / altura
        cor = tuple(int(NOTA_TOPO[i] + (NOTA_BASE[i] - NOTA_TOPO[i]) * t)
                    for i in range(3))
        dr.line([(2, yy), (largura - 3, yy)], fill=cor + (255,))
    dr.rounded_rectangle([1, 1, largura - 2, altura - 2], 8,
                         outline=(194, 42, 92, 255), width=2)
    # alfinete neon
    cx = largura // 2
    dr.ellipse([cx - 12, 2, cx + 12, 26], fill=(255, 92, 138, 90))
    dr.ellipse([cx - 7, 6, cx + 7, 20], fill=(255, 46, 110, 255),
               outline=(142, 30, 70, 255), width=2)
    dr.ellipse([cx - 3, 8, cx + 1, 12], fill=(255, 217, 228, 255))
    dr.text((12, 28), de, font=fonte(15, True), fill=NOTA_TEXTO)
    # pílula de prioridade
    cor_prio = (194, 42, 92) if prioridade == "alta" else (163, 74, 114)
    largura_prio = 52 if prioridade == "alta" else 62
    dr.rounded_rectangle([largura - largura_prio - 10, 26,
                          largura - 10, 48], 11, fill=cor_prio)
    dr.text((largura - largura_prio // 2 - 10, 30), prioridade,
            font=fonte(12, True), fill=(255, 255, 255), anchor="ma")
    dr.multiline_text((12, 56), texto, font=fonte(14), fill=NOTA_TEXTO,
                      spacing=4)
    angulo = -2.0 if de == "Ana" else 2.0
    nota = nota.rotate(angulo, expand=True, resample=Image.BICUBIC)
    img.paste(nota, (x, y + desloc), nota)


def cena(t):
    """t em 0..1: notas sendo fixadas + ponto neon na semana."""
    img = Image.new("RGB", (L, A), FUNDO_BASE)
    gradiente_vertical(img, FUNDO_TOPO, FUNDO_BASE)
    dr = ImageDraw.Draw(img, "RGBA")
    # brilhos vinho nos cantos
    dr.ellipse([-220, -260, 380, 220], fill=(92, 18, 48, 120))
    dr.ellipse([700, -200, 1180, 200], fill=(61, 10, 36, 110))

    # cabeçalho: logo, título e pílulas de navegação
    dr.rounded_rectangle([28, 24, 82, 78], 16, fill=(194, 42, 92))
    dr.rounded_rectangle([28, 24, 82, 52], 16, fill=(255, 92, 138))
    dr.text((55, 34), "♥", font=fonte(30, True), fill=(255, 255, 255),
            anchor="ma")
    dr.text((96, 24), "Família ", font=fonte(30, True), fill=TEXTO)
    largura_familia = dr.textlength("Família ", font=fonte(30, True))
    dr.text((96 + largura_familia, 24), "Conectada", font=fonte(30, True),
            fill=(255, 143, 171))
    dr.text((97, 60), "ARA 221 · rotinas, recados e memórias · 127.0.0.1:2210",
            font=fonte(14), fill=MUDO)
    pilulas = ["Recados", "Semana", "Equilíbrio", "Memórias"]
    x = L - 28
    for nome in reversed(pilulas):
        largura = int(dr.textlength(nome, font=fonte(14, True))) + 30
        x -= largura
        ativa = nome == "Recados"
        dr.rounded_rectangle([x, 30, x + largura, 64], 17,
                             fill=(255, 92, 138) if ativa else VIDRO,
                             outline=BORDA, width=1)
        dr.text((x + largura // 2, 38), nome, font=fonte(14, True),
                fill=(255, 255, 255) if ativa else (255, 217, 228),
                anchor="ma")
        x -= 10

    # números grandes
    largura_cartao = (L - 56 - 3 * 14) // 4
    for i, (rotulo, valor, detalhe) in enumerate(NUMEROS):
        x0 = 28 + i * (largura_cartao + 14)
        cartao(dr, [x0, 96, x0 + largura_cartao, 196])
        dr.text((x0 + 16, 110), rotulo, font=fonte(12, True), fill=MUDO)
        cor_valor = ROSE if i == 1 else TEXTO
        dr.text((x0 + 16, 128), valor, font=fonte(44, True), fill=cor_valor)
        dr.text((x0 + 16, 176), detalhe, font=fonte(12), fill=(229, 195, 209))

    # quadro de recados (esquerda)
    dr.text((28, 214), "Quadro de recados", font=fonte(19, True), fill=TEXTO)
    cartao(dr, [28, 246, 566, 492], raio=22)
    for i, (de, prioridade, texto) in enumerate(NOTAS):
        progresso = min(1.0, max(0.0, (t - i * 0.22) / 0.3))
        nota_fixada(img, 48 + i * 172, 292, 158, 150, de, prioridade,
                    texto, progresso)
    dr = ImageDraw.Draw(img, "RGBA")
    dr.text((48, 460), "segredos mascarados (••••) · nada sai de casa",
            font=fonte(13), fill=MUDO)

    # semana da família (direita): grade dos 7 dias
    dr.text((590, 214), "Semana da família", font=fonte(19, True), fill=TEXTO)
    cartao(dr, [590, 246, 932, 492], raio=22)
    base = 440
    for i, (dia, minutos) in enumerate(DIAS):
        x0 = 610 + i * 45
        altura = int(minutos * 0.92)
        hoje = dia == "qua"
        dr.rounded_rectangle([x0, base - altura, x0 + 34, base], 9,
                             fill=ROSE if hoje else (142, 30, 70))
        dr.text((x0 + 17, base - altura - 22), str(minutos),
                font=fonte(12, True), fill=ROSE_CLARO, anchor="ma")
        dr.text((x0 + 17, base + 8), dia, font=fonte(13, True),
                fill=TEXTO if hoje else MUDO, anchor="ma")
    dr.text((610, 262), "minutos por dia · quarta em destaque",
            font=fonte(13), fill=MUDO)
    # ponto neon percorrendo os dias
    pos = t * 6
    indice = int(pos)
    fracao = pos - indice
    x_ponto = 627 + (indice + fracao) * 45
    dr.ellipse([x_ponto - 13, base + 25, x_ponto + 13, base + 51],
               fill=(255, 92, 138, 70))
    dr.ellipse([x_ponto - 6, base + 32, x_ponto + 6, base + 44],
               fill=ROSE, outline=(255, 217, 228), width=2)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("print.png e demo.gif gerados (960x540, 12 quadros)")


if __name__ == "__main__":
    main()
