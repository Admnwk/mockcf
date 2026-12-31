# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Gera `unicode_tabelas.blood` a partir do `unicodedata` do Python: python gerar_unicode.py

A biblioteca padrao do Blood 0.0.26 nao tem as formas compostas do Unicode (NFC e NFD), e sem elas `é` digitado de dois
jeitos vira dois nomes."""
import pathlib
import sys
import unicodedata as u

TODOS = [c for c in range(sys.maxunicode + 1) if not 0xD800 <= c <= 0xDFFF and not 0xAC00 <= c <= 0xD7A3]


def faixas(valor):
    """[inicio, fim, valor] dos vizinhos com o mesmo valor, sem os de valor 0."""
    saida = []
    for c in TODOS:
        v = valor(c)
        if v and saida and saida[-1][1] == c - 1 and saida[-1][2] == v:
            saida[-1][1] = c
        elif v:
            saida.append([c, c, v])
    return saida


def tabela(nome, doc, colunas, linhas):
    numeros = [n for linha in linhas for n in linha]
    corpo = ""
    for i in range(0, len(numeros), 12):
        corpo += "    " + ", ".join(map(str, numeros[i:i + 12])) + ",\n"
    return f"/// {doc} {colunas} numeros por linha, em ordem.\npriv const {nome}: [u32; {len(numeros)}] = [\n{corpo}]\n"


separa, junta = [], []
for c in TODOS:
    d = u.decomposition(chr(c))
    if not d or d.startswith("<"):
        continue
    partes = [int(x, 16) for x in d.split()]
    separa.append([c, partes[0], partes[1] if len(partes) == 2 else 0])
    # as excecoes da composicao nao voltam a ser um caractere so'
    if len(partes) == 2 and u.normalize("NFC", chr(c)) == chr(c):
        junta.append([partes[0], partes[1], c])

texto = f"""// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Tabelas do Unicode {u.unidata_version}. Arquivo gerado por `gerar_unicode.py`: nao edite.
namespace mockcf

"""
texto += "\n".join([
    tabela("SEPARA", "Caractere, primeira parte e segunda parte (0 quando nao ha').", 3, separa),
    tabela("JUNTA", "Primeira parte, segunda parte e o caractere composto.", 3, sorted(junta)),
    tabela("CLASSE", "Inicio, fim e a classe que ordena os acentos.", 3, faixas(lambda c: u.combining(chr(c)))),
    tabela("MARCA", "Inicio, fim e 1: o que so' existe colado a uma letra.", 3,
           faixas(lambda c: int(u.category(chr(c))[0] == "M"))),
])
destino = pathlib.Path(__file__).with_name("unicode_tabelas.blood")
destino.write_text(texto, encoding="utf-8", newline="\n")
print(u.unidata_version, len(separa), len(junta), destino.stat().st_size)
