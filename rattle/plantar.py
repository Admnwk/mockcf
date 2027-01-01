# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Planta defeitos no codigo e confere que a prova recusa cada um: python plantar.py

Um contrato fraco demais tambem passa. Aqui, cada linha troca um trecho por outro errado, e a compilacao tem de falhar numa
meta daquela funcao. As de controle trocam por um trecho equivalente, e tem de passar."""
import pathlib
import subprocess
import sys

AQUI = pathlib.Path(__file__).parent

# crate, funcao, trecho, no lugar. Funcao vazia: controle.
DEFEITOS = [
    ("pagina", "", "if pedida < 1 {", "if pedida == 0 {"),
    ("pagina", "recortar", "    let paginas = if sobra != 0 {\n        inteiras + 1", "    let paginas = if sobra != 0 {\n        inteiras"),
    ("pagina", "recortar", "} else if inteiras == 0 {\n        1", "} else if inteiras == 0 {\n        0"),
    ("pagina", "recortar", "        paginas\n    } else {\n        pedida", "        pedida\n    } else {\n        pedida"),
    ("pagina", "recortar", "pular: (pagina - 1) * por_pagina", "pular: pagina * por_pagina"),
    # a conta mais comum estoura perto do limite do numero
    ("pagina", "recortar", "let inteiras = total / por_pagina;", "let inteiras = total / por_pagina;\n    let _soma = total + por_pagina - 1;"),
    ("pagina", "pegar", "if i < ids.len()", "if i <= ids.len()"),
    ("pagina", "achar", "let mut i = 0;", "let mut i = 1;"),
    ("pagina", "vizinhos", "pegar(ids, total - 1)", "pegar(ids, 0)"),
    ("pagina", "vizinhos", "let proximo = pegar(ids, i + 1);", "let proximo = pegar(ids, i);"),
    ("pagina", "vizinhos", "if i == 0 { None } else { pegar(ids, i - 1) }", "pegar(ids, i)"),
    ("pagina", "vizinhos", "posicao: Some(i as u64 + 1)", "posicao: Some(i as u64)"),
    ("texto", "", "if visiveis < 2 {", "if visiveis <= 1 {"),
    ("texto", "em", "c <= ate", "c < ate"),
    ("texto", "sem", "if !em(faixas, c) {", "if em(faixas, c) {"),
    ("texto", "arrumar", "&& (vazia || espaco)) {", "&& espaco) {"),
    ("texto", "arrumar", "if espaco && !vazia {", "if espaco {"),
    ("texto", "arrumar", "            vazia = false;\n            espaco = false;", "            vazia = false;"),
    ("texto", "limpar", "arrumar(&compostas)", "compostas"),
    ("texto", "busca_numerica", " else if !em(&PONTUACAO, c) {\n            return None;\n        }", ""),
    ("texto", "sem_pais", "digitos.len() == 12", "digitos.len() == 11 || digitos.len() == 12"),
    ("texto", "telefone", "sem_pais(&digitos)", "digitos"),
    ("texto", "telefone", " && d[0] != 48", ""),
    ("texto", "telefone", " && d[1] != 48", ""),
    ("texto", "telefone", "d.len() == 11", "d.len() == 12"),
    ("texto", "cep", "d.len() == 8", "d.len() >= 8"),
    ("texto", "maiuscula", "c <= 122", "c <= 121"),
    ("texto", "uf", "if limpo.len() != 2 {", "if limpo.len() < 2 {"),
    ("texto", "tamanho_do_nome", "limpo.len() > maximo", "limpo.len() >= maximo"),
]


def rodada(planta):
    """Um defeito de cada crate por vez: um nao depende do outro, e assim leva metade do tempo."""
    fontes = {}
    try:
        for crate, _, certo, errado in planta:
            arquivo = AQUI / crate / "src" / "lib.rt"
            fontes[arquivo] = arquivo.read_bytes()
            texto = fontes[arquivo].decode("utf-8")
            if texto.count(certo) != 1:
                raise SystemExit(f"{crate}: o trecho nao aparece uma vez so': {certo!r}")
            arquivo.write_bytes(texto.replace(certo, errado).encode("utf-8"))
        r = subprocess.run(["bazel", "build", *(f"//{crate}" for crate, *_ in planta)], cwd=AQUI, capture_output=True, text=True)
    finally:
        for arquivo, bytes_ in fontes.items():
            arquivo.write_bytes(bytes_)
    return r


def main():
    filas = [[d for d in DEFEITOS if d[0] == crate] for crate in ("pagina", "texto")]
    ruins = 0
    for i in range(max(map(len, filas))):
        planta = [fila[i] for fila in filas if i < len(fila)]
        r = rodada(planta)
        for crate, funcao, certo, errado in planta:
            falhou = f"//{crate}:{crate} failed" in r.stderr
            na_meta = f"error: `{funcao}` has goals" in r.stderr
            # o controle so' vale se a rodada inteira compilou: sem o `bazel`, nada "falhou"
            bom = (falhou and na_meta) if funcao else r.returncode == 0
            ruins += not bom
            veredito = ("recusado" if na_meta else "FALHOU POR OUTRO MOTIVO") if falhou else f"passou (bazel saiu com {r.returncode})"
            print(f"{'ok  ' if bom else 'RUIM'} {crate}.{funcao or 'controle'}: {veredito}: {errado.strip()!r}", flush=True)
            if not bom:
                print(r.stderr[-6000:])
    print(f"{len(DEFEITOS)} trocas, {ruins} com resultado errado")
    sys.exit(ruins != 0)


main()
