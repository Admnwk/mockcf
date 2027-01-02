# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Os graficos de docs/BENCHMARK.md e as tabelas completas, a partir do dado bruto. So' usa a biblioteca padrao.

    python docs/benchmark/graficos.py docs/benchmark/2027-01-01-com-pdf [mockcf-medida]

Cada grafico sai em portugues e em ingles (`.en.svg`). Com o medidor no segundo argumento, refaz tambem o TABELAS.md, que e' a saida de `mockcf-medida tabela`."""
import json
import math
import statistics
import subprocess
import sys
from pathlib import Path

PASTA = Path(sys.argv[1])
SISTEMAS = ["linux", "windows"]
GRUPOS = ["regras", "navegador", "http", "leitura", "entrada", "pessoas", "relatorio", "janelas", "grafico"]
TEMAS = {
    "claro": {"fundo": "#ffffff", "texto": "#191919", "fraco": "#666666", "grade": "#e6e6e6", "Rust": "#257de0", "Blood": "#f47230"},
    "escuro": {"fundo": "#191919", "texto": "#efefef", "fraco": "#9c9c9c", "grade": "#333333", "Rust": "#338ced", "Blood": "#e76624"},
}
LARGURA = 880
# o nome do teste, que e' a chave do dado bruto, segue em portugues: aqui so' muda o que se le
IDIOMAS = {
    "pt": {
        "sufixo": "",
        "pessoa": "pessoa",
        "pessoas": "pessoas",
        "leituras": ("Tempo de cada leitura, com 50 mil contatos",
                     "Uma pessoa. Tempo do meio (p50), em ms: à esquerda é mais rápido. Cada marca do eixo vale 10 vezes a anterior.",
                     "Tempo de cada leitura em Rust e em Blood, no Linux e no Windows; os números estão na tabela do texto"),
        "gente": ("Pedidos atendidos por segundo, com gente ao mesmo tempo",
                  "50 mil contatos, 9 leituras para cada gravação, sem pausa entre os pedidos. Mais alto é melhor.",
                  "Pedidos por segundo em Rust e em Blood com 1, 5, 15 e 50 pessoas, no Linux e no Windows; os números estão no texto"),
    },
    "en": {
        "sufixo": ".en",
        "pessoa": "person",
        "pessoas": "people",
        "uma ficha": "one contact",
        "resumo": "summary",
        "primeira página": "first page",
        "busca por nome": "search by name",
        "busca sem resultado": "search, no match",
        "busca por telefone": "search by phone",
        "vizinhos da ficha": "previous and next",
        "última página": "last page",
        "leituras": ("Time of each read, with 50,000 contacts",
                     "One person. Median time (p50), in ms: further left is faster. Each mark on the axis is 10 times the one before it.",
                     "Time of each read in Rust and in Blood, on Linux and on Windows; the numbers are in the full tables"),
        "gente": ("Requests served per second, with several people at once",
                  "50,000 contacts, 9 reads for each write, no pause between requests. Higher is better.",
                  "Requests per second in Rust and in Blood with 1, 5, 15 and 50 people, on Linux and on Windows; the numbers are in the text"),
    },
}


def mediana(sistema, grupo, teste, medida, programa):
    e = json.loads((PASTA / f"{sistema}-{grupo}.json").read_text(encoding="utf-8"))
    v = [l["valor"] for l in e["linhas"] if (l["teste"], l["medida"], l["programa"]) == (teste, medida, programa)]
    if len(v) != e["medidas"]["rodadas"]:
        raise SystemExit(f"{sistema} {teste} {medida} {programa}: {len(v)} rodadas")
    return statistics.median(v)


def numero(v, idioma):
    casas = 0 if v >= 100 else 1 if v >= 10 else 2
    return decimal(f"{v:.{casas}f}", idioma)


def decimal(s, idioma):
    return s.replace(".", ",") if idioma == "pt" else s


def texto(x, y, s, cor, tamanho=12, lado="start", peso=400):
    return f'<text x="{x:.1f}" y="{y:.1f}" font-size="{tamanho}" text-anchor="{lado}" font-weight="{peso}" fill="{cor}">{s}</text>'


def moldura(tema, altura, titulo, nota, corpo, descricao):
    t = TEMAS[tema]
    legenda = []
    for i, p in enumerate(("Rust", "Blood")):
        x = LARGURA - 150 + i * 70
        legenda += [f'<circle cx="{x}" cy="26" r="5" fill="{t[p]}"/>', texto(x + 11, 30, p, t["texto"], 13)]
    return "\n".join([
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {LARGURA} {altura}" role="img" aria-label="{descricao}" '
        'font-family="system-ui, -apple-system, Segoe UI, Roboto, sans-serif">',
        f'<rect width="{LARGURA}" height="{altura}" rx="8" fill="{t["fundo"]}"/>',
        texto(24, 31, titulo, t["texto"], 17, peso=600), texto(24, 52, nota, t["fraco"], 12.5), *legenda, *corpo, "</svg>", ""])


def leituras(tema, idioma):
    t, diz = TEMAS[tema], IDIOMAS[idioma]
    testes = ["uma ficha", "resumo", "primeira página", "busca por nome", "busca sem resultado", "busca por telefone", "vizinhos da ficha", "última página"]
    topo, passo, nome_ate, largo = 104, 36, 158, 310
    menor, maior = math.log10(0.02), math.log10(300)
    altura, corpo = topo + passo * len(testes) + 20, []
    for c, sistema in enumerate(SISTEMAS):
        x0 = nome_ate + 20 + c * (largo + 36)
        onde = lambda v: x0 + (math.log10(v) - menor) / (maior - menor) * largo
        fim = topo + passo * len(testes) - 14
        corpo.append(texto(x0, 80, sistema.capitalize(), t["texto"], 14, peso=600))
        for marca in (0.1, 1, 10, 100):
            x = onde(marca)
            corpo += [f'<line x1="{x:.1f}" x2="{x:.1f}" y1="{topo - 14}" y2="{fim}" stroke="{t["grade"]}"/>',
                      texto(x, fim + 18, decimal(f"{marca:g} ms", idioma), t["fraco"], 11, "middle")]
        for i, teste in enumerate(testes):
            y = topo + i * passo
            if c == 0:
                nome = diz.get(teste, teste)
                corpo.append(texto(nome_ate, y + 4, nome[0].upper() + nome[1:], t["texto"], 13, "end"))
            v = {p: mediana(sistema, "leitura", f"{teste} [50000]", "p50 (ms)", p) for p in ("Rust", "Blood")}
            perto, longe = sorted(v, key=v.get)
            corpo.append(f'<line x1="{onde(v[perto]):.1f}" x2="{onde(v[longe]):.1f}" y1="{y}" y2="{y}" stroke="{t["fraco"]}" stroke-width="2"/>')
            # os que se encostam saem um pouco acima e um pouco abaixo da linha: um em cima do outro parecia um so'
            desvio = 4 if onde(v[longe]) - onde(v[perto]) < 10 else 0
            for p, dy in ((longe, desvio), (perto, -desvio)):
                corpo.append(f'<circle cx="{onde(v[p]):.1f}" cy="{y + dy}" r="6" fill="{t[p]}" stroke="{t["fundo"]}" stroke-width="2"/>')
            corpo += [texto(onde(v[perto]) - 11, y + 4, numero(v[perto], idioma), t["texto"], 11.5, "end"), texto(onde(v[longe]) + 11, y + 4, numero(v[longe], idioma), t["texto"], 11.5)]
    titulo, nota, descricao = diz["leituras"]
    return moldura(tema, altura, titulo, nota, corpo, descricao)


def pessoas(tema, idioma):
    t, diz = TEMAS[tema], IDIOMAS[idioma]
    quantas = [1, 5, 15, 50]
    base, alto, largo = 320, 200, 380
    teto, corpo = 400, []
    for c, sistema in enumerate(SISTEMAS):
        x0 = 62 + c * (largo + 40)
        corpo.append(texto(x0, 84, sistema.capitalize(), t["texto"], 14, peso=600))
        for marca in (0, 100, 200, 300, 400):
            y = base - marca / teto * alto
            corpo.append(f'<line x1="{x0}" x2="{x0 + largo - 20}" y1="{y:.1f}" y2="{y:.1f}" stroke="{t["grade"]}"/>')
            if c == 0:
                corpo.append(texto(x0 - 10, y + 4, str(marca), t["fraco"], 11, "end"))
        for i, n in enumerate(quantas):
            meio = x0 + 45 + i * 90
            gente = "pessoa" if n == 1 else "pessoas"
            corpo.append(texto(meio, base + 20, f"{n} {diz[gente]}", t["fraco"], 12, "middle"))
            for k, p in enumerate(("Rust", "Blood")):
                v = mediana(sistema, "pessoas", f"no limite, {n} {gente} [50000]", "pedidos por segundo", p)
                h, x = v / teto * alto, meio - 25 + k * 26
                corpo.append(f'<path d="M{x} {base}V{base - h + 4:.1f}q0 -4 4 -4h16q4 0 4 4V{base}z" fill="{t[p]}"/>')
                corpo.append(texto(x + 12, base - h - 6, f"{v:.0f}", t["texto"], 11.5, "middle"))
    titulo, nota, descricao = diz["gente"]
    return moldura(tema, base + 40, titulo, nota, corpo, descricao)


for tema in TEMAS:
    for nome, grupo, desenho in (("leituras", "leitura", leituras), ("pessoas", "pessoas", pessoas)):
        # medida so' de alguns grupos nao tem todos os graficos
        if not all((PASTA / f"{s}-{grupo}.json").exists() for s in SISTEMAS):
            continue
        for idioma, diz in IDIOMAS.items():
            (PASTA / f"{nome}-{tema}{diz['sufixo']}.svg").write_text(desenho(tema, idioma), encoding="utf-8", newline="\n")
if len(sys.argv) > 2:
    partes = ["# Todas as tabelas\n\nSaída de `mockcf-medida tabela`, um grupo de testes por vez. O texto está em [BENCHMARK.pt-BR.md](../../BENCHMARK.pt-BR.md)."]
    for sistema in SISTEMAS:
        for grupo in (g for g in GRUPOS if (PASTA / f"{sistema}-{g}.json").exists()):
            saida = subprocess.run([str(Path(sys.argv[2]).resolve()), "tabela", str(PASTA / f"{sistema}-{grupo}.json")], capture_output=True, text=True, encoding="utf-8", check=True)
            bruto = json.loads((PASTA / f"{sistema}-{grupo}.json").read_text(encoding="utf-8"))
            maquina, tela = bruto["ambiente"], bruto.get("tela")
            onde = f"{maquina['sistema']}, {maquina['processador']}, {maquina['nucleos']} núcleos, {maquina['memoria_gb']} GB."
            if tela:
                onde += (f" Tela de {tela['largura']} x {tela['altura']} a {tela['por_segundo']} Hz, escala de {tela['escala']}%, na placa {tela['placa']}."
                         f" Uma foto a cada {tela['entre_fotos']} ms; {tela['repetidas']} rodadas repetidas por outra janela ter passado à frente.")
            partes.append(f"## {sistema.capitalize()}, {grupo}\n\n{onde}\n\n{saida.stdout.strip()}")
    (PASTA / "TABELAS.md").write_text("\n\n".join(partes) + "\n", encoding="utf-8", newline="\n")
