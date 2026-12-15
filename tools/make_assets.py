#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (900x560) do ARA 667.

Cena: termômetro gigante de feira em placa de madeira — tubo de
vidro, líquido vermelho, bulbo com a leitura, escala com carinhas de
detrator a promotor e prancheta com o placar (NPS 40 · CSAT 60%).
No GIF, o líquido sobe de 0 até a temperatura da demo (65/100).
Só PIL + fontes DejaVu do sistema; determinístico.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
W, H = 900, 560

SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF_R = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
MONO_B = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def carinha(d, cx, cy, raio, cor, humor):
    d.ellipse([cx - raio, cy - raio, cx + raio, cy + raio],
              fill=(251, 244, 226), outline=cor, width=4)
    for dx in (-raio // 3, raio // 3):
        d.ellipse([cx + dx - 3, cy - raio // 3 - 3,
                   cx + dx + 3, cy - raio // 3 + 3], fill=(61, 44, 23))
    if humor > 0:
        d.arc([cx - raio // 2, cy - raio // 4, cx + raio // 2, cy + raio * 3 // 4],
              start=15, end=165, fill=(61, 44, 23), width=4)
    elif humor < 0:
        d.arc([cx - raio // 2, cy + raio // 8, cx + raio // 2, cy + raio],
              start=195, end=345, fill=(61, 44, 23), width=4)
    else:
        d.line([cx - raio // 2, cy + raio // 3, cx + raio // 2, cy + raio // 3],
               fill=(61, 44, 23), width=4)


def cena(temperatura):
    img = Image.new("RGB", (W, H), (74, 59, 42))
    d = ImageDraw.Draw(img)
    for y in range(0, H, 52):
        d.line([0, y, W, y], fill=(68, 54, 37), width=2)
    d.text((W // 2, 32), "ARA 667 · Pesquisa de Satisfação Automática",
           font=fonte(SERIF, 25), fill=(240, 226, 196), anchor="mm")
    # placa de madeira do termômetro
    d.rounded_rectangle([120, 64, 420, 516], radius=130, fill=(138, 90, 51),
                        outline=(74, 45, 21), width=5)
    d.text((270, 96), "SATISFAÇÃO", font=fonte(MONO_B, 16),
           fill=(240, 226, 196), anchor="mm")
    # tubo de vidro + líquido
    topo, fundo = 124, 404
    d.rounded_rectangle([242, topo, 298, fundo], radius=28,
                        fill=(251, 247, 234), outline=(216, 196, 154), width=4)
    altura = int((fundo - topo - 12) * temperatura / 100)
    if altura > 4:
        d.rounded_rectangle([250, fundo - 6 - altura, 290, fundo - 4],
                            radius=16, fill=(181, 83, 60))
        d.rectangle([258, fundo - 6 - altura + 8, 266, fundo - 12],
                    fill=(232, 160, 140))
    # escala
    for valor in (100, 75, 50, 25, 0):
        y = fundo - 6 - int((fundo - topo - 12) * valor / 100)
        d.line([306, y, 322, y], fill=(230, 211, 168), width=3)
        d.text((328, y), str(valor), font=fonte(MONO, 13),
               fill=(230, 211, 168), anchor="lm")
        d.text((234, y), str(valor), font=fonte(MONO, 13),
               fill=(230, 211, 168), anchor="rm")
    # bulbo com leitura
    d.ellipse([216, 392, 324, 500], fill=(181, 83, 60),
              outline=(216, 196, 154), width=5)
    d.ellipse([238, 410, 272, 438], fill=(224, 138, 60))
    d.text((270, 452), f"{temperatura}°", font=fonte(MONO_B, 30),
           fill=(255, 248, 230), anchor="mm")
    # carinhas na placa
    carinha(d, 168, 150, 24, (46, 125, 107), 1)
    carinha(d, 372, 150, 24, (201, 147, 43), 0)
    carinha(d, 168, 330, 24, (181, 83, 60), -1)
    carinha(d, 372, 330, 24, (125, 155, 74), 1)
    d.text((168, 184), "promotor", font=fonte(MONO, 10),
           fill=(230, 211, 168), anchor="mm")
    d.text((168, 364), "detrator", font=fonte(MONO, 10),
           fill=(230, 211, 168), anchor="mm")
    # prancheta
    d.rounded_rectangle([466, 84, 852, 500], radius=6, fill=(251, 244, 226),
                        outline=(216, 196, 154), width=2)
    d.rectangle([466, 84, 852, 112], fill=(138, 90, 51))
    d.rounded_rectangle([624, 72, 694, 100], radius=8, fill=(120, 124, 130),
                        outline=(80, 84, 90), width=3)
    for y in range(140, 496, 27):
        d.line([478, y, 840, y], fill=(243, 234, 210), width=2)
    linhas = [
        ("Placar da demo (fictícia)", SERIF, 19, (61, 44, 23)),
        ("", SERIF_R, 14, (61, 44, 23)),
        ("NPS 40 — 3 promotores · 1 neutro ·", SERIF_R, 17, (61, 44, 23)),
        ("1 detrator (5 respostas)", SERIF_R, 17, (61, 44, 23)),
        ("CSAT 60% — média 3,80 (5 respostas)", SERIF_R, 17, (61, 44, 23)),
        ("Temperatura: 65/100", SERIF_R, 17, (181, 83, 60)),
        ("", SERIF_R, 14, (61, 44, 23)),
        ("Plano de disparo (simulação):", SERIF, 17, (61, 44, 23)),
        ("9 eventos da jornada", SERIF_R, 16, (90, 70, 50)),
        ("4 pesquisas no momento certo", SERIF_R, 16, (46, 125, 107)),
        ("5 suprimidas pelo anti-cansaço", SERIF_R, 16, (181, 83, 60)),
        ("(cooldown de 30 dias)", SERIF_R, 14, (122, 100, 64)),
        ("", SERIF_R, 14, (61, 44, 23)),
        ("Nada foi enviado de verdade.", SERIF_R, 15, (61, 44, 23)),
    ]
    y = 128
    for texto, fonte_arq, tamanho, cor in linhas:
        if texto:
            d.text((492, y), texto, font=fonte(fonte_arq, tamanho), fill=cor)
        y += 27
    d.text((W // 2, H - 20),
           "127.0.0.1:6670 · gatilhos e cálculo locais · nenhuma pesquisa "
           "enviada de verdade",
           font=fonte(SERIF_R, 13), fill=(201, 177, 138), anchor="mm")
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena(65).save(os.path.join(ASSETS, "print.png"))
    quadros = [cena(t) for t in (0, 18, 36, 52, 65, 65)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=1000, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
