# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Os casos de `contrato/regras.json` contra o programa em Rattle: python conferir.py bazel-bin/casos/casos

Reprova tambem a regra que o programa nao conhece: caso novo no contrato nao passa calado."""
import json
import pathlib
import subprocess
import sys

CASOS = pathlib.Path(__file__).parent.parent / "contrato" / "regras.json"


def pergunta(regra, entrada):
    if isinstance(entrada, str):
        return [regra, *map(ord, entrada)]
    return [regra, entrada["total"], entrada["por_pagina"], entrada["pagina"]]


def resposta(linha):
    tipo, *resto = linha.split(" ")
    if tipo == "texto":
        return "".join(chr(int(n)) for n in resto)
    if tipo == "nada":
        return None
    if tipo == "erro":
        return {"erro": resto[0]}
    if tipo == "pagina":
        return dict(zip(["pagina", "paginas", "pular"], map(int, resto), strict=True))
    raise SystemExit(linha)


def main():
    programa = pathlib.Path(sys.argv[1]).resolve()
    arquivo = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else CASOS
    casos = [(regra, *caso) for regra, lista in json.loads(arquivo.read_text(encoding="utf-8")).items() for caso in lista]
    linhas = "".join(" ".join(map(str, pergunta(regra, entrada))) + "\n" for regra, entrada, _ in casos)
    saida = subprocess.run([programa], input=linhas, capture_output=True, text=True, check=True).stdout.splitlines()
    if not casos or len(saida) != len(casos):
        raise SystemExit(f"{len(casos)} casos e {len(saida)} respostas")
    erros = 0
    for (regra, entrada, esperado), linha in zip(casos, saida, strict=True):
        veio = resposta(linha)
        if veio != esperado:
            erros += 1
            print(f"{regra}({entrada!r}): esperado {esperado!r}, veio {veio!r}")
    print(f"{len(casos)} casos, {erros} errados")
    sys.exit(erros != 0)


main()
