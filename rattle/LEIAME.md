# As regras do mockcf em Rattle

As regras puras do cadastro (a conta das páginas, o vizinho de um registro, a limpeza de um texto, telefone, CEP, UF e
nome) em [Rattle](https://github.com/Admnwk/rattle), uma linguagem parecida com Rust em que cada função diz o que garante e
a compilação só passa se a prova fechar. Não há servidor, banco nem tela.

> [!WARNING]
> Rattle é uma prévia de pesquisa, sem manutenção e com falhas conhecidas no verificador. Serve para experimentar.

Um contrato, em `pagina/src/lib.rt`:

```
pub fn recortar(total: u64, por_pagina: u64, pedida: u64) -> Recorte
    requires { 0 < por_pagina }
    ensures cabem_todos { total ≤ result.paginas * por_pagina }
    ensures nenhuma_vazia { 1 < result.paginas → (result.paginas - 1) * por_pagina < total }
```

Um teste confere alguns totais. Aqui vale para todos, e a conta também não estoura perto do limite do número.

## O que está provado

| pasta | o que se garante, para qualquer entrada |
|---|---|
| `pagina` | todo registro cabe em alguma página e nenhuma sobra vazia; "Último" é o último; anterior e próximo são os do lado |
| `texto` | cada regra devolve o que `specs/` descreve; o texto limpo não tem espaço sobrando nem junção (o que cola um emoji no outro) sem letra antes, e arrumar um texto já limpo não muda nada; telefone aceito é vazio ou tem 10 ou 11 dígitos, sem 0 em nenhum dos dois do DDD; CEP aceito é vazio ou tem 8 |

`pagina` e `texto` também não param com erro e sempre terminam, menos `limpar`, que depende de `unicode`.

## O que não está

* **`unicode`** (juntar e separar acentos) e o programa **`casos`** são provados só quanto à memória: nada lê nem grava fora do
  lugar. Se a resposta é a certa, quem diz são os casos do contrato.
* **As tabelas** (quais caracteres são invisíveis, quais são as siglas) entram no contrato como estão. Um número errado
  nelas passa na prova. As dos acentos são do Unicode 15, e as do Rust, do 18: letra de escrita acrescentada depois de 2022
  fica como foi digitada.
* **O verificador.** A prova vale o que valem a linguagem e o compilador, que aqui vem montado por terceiros.

## Rodar

Só no Linux de 64 bits, num processador com AVX2 e com 16 GB de memória (o CI soma 12 GB de troca). Precisa do [Bazelisk](https://bazel.build/install/bazelisk)
e dos fontes do Rattle com o compilador em `rattle/build/rattle`: montar leva horas, e [o CI](../.github/workflows/rattle.yml)
mostra de onde baixar um pronto e por qual SHA-256 conferir. Diga onde ele está e compile:

```
cd rattle
echo "common --override_module=rattle=/caminho/dos/fontes/rattle" > rattle.bazelrc
bazel build //...
bazel test //...
python3 conferir.py bazel-bin/casos/casos
python3 plantar.py
```

A primeira vez prova também a biblioteca da linguagem, uns 10 minutos. `conferir.py` roda os casos de
[`contrato/regras.json`](../contrato/regras.json), os mesmos das outras implementações. `plantar.py` troca trechos do código por
outros errados e confere que a prova recusa cada um.
