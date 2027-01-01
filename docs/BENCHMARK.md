# O Blood é mais rápido que o Rust?

**Aqui, depende do que se pede.** Com uma pessoa só, cada um ganha em alguns testes: o Blood grava um pouco mais rápido, e o Rust abre a
lista muito mais rápido. Com 50 mil contatos e de 5 a 50 pessoas ao mesmo tempo, o servidor em Rust atende de 3,7 a 5 vezes mais
pedidos.

Medida de 1º de janeiro de 2027, com **Blood 0.0.30** e **Rust 1.101.0**. Blood é pré-alfa e muda quase todo dia: cada número vale
para essa versão. São dois programas inteiros, com as bibliotecas de cada um, e não duas linguagens em geral. As regras, escritas
antes da primeira medida, estão em [METODOLOGIA.md](METODOLOGIA.md).

## Com várias pessoas

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmark/2027-01-01/pessoas-escuro.svg">
  <img src="benchmark/2027-01-01/pessoas-claro.svg" alt="Pedidos por segundo em Rust e em Blood com 1, 5, 15 e 50 pessoas">
</picture>

O servidor em Rust reparte os pedidos entre os núcleos; o de Blood atende num laço só, e por isso fica no mesmo lugar com 1 ou com 50
pessoas. Isso é parte da diferença, e não toda: preso a **um núcleo**, o Rust ainda atende 110 pedidos por segundo contra 62 no Linux,
e 68 contra 43 no Windows.

No uso de verdade, com uma pausa entre um pedido e outro, o que se sente é a espera:

| 15 pessoas, 50 mil contatos | Rust | Blood |
|---|---:|---:|
| espera do meio (p50), Linux | **1,7 ms** | 60 ms |
| espera ruim (p95), Linux | **71 ms** | 151 ms |
| espera do meio (p50), Windows | **4,2 ms** | 141 ms |
| espera ruim (p95), Windows | **104 ms** | 294 ms |

Com 50 pessoas, a espera do meio no Blood passa de meio segundo no Linux e de um segundo no Windows. No Rust, fica em 8 e 43 ms.

## Lendo, uma pessoa

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmark/2027-01-01/leituras-escuro.svg">
  <img src="benchmark/2027-01-01/leituras-claro.svg" alt="Tempo de cada leitura em Rust e em Blood com 50 mil contatos">
</picture>

* **A primeira página é onde o Blood mais perde:** 23 vezes, nos dois sistemas. No Linux, com mil contatos ela leva 0,35 ms; com 50 mil,
  12,5. No Rust, vai de 0,28 para 0,54.
* **O Blood ganha em busca que percorre tudo:** por telefone e sem resultado, de 1,5 a 2,9 vezes, e no resumo.
* **Uma ficha depende do sistema:** o Blood é 2,7 vezes mais rápido no Linux, e o Rust, 2,3 vezes no Windows.

## Gravando

| 50 mil contatos no banco | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| criar um contato (p50) | 0,59 ms | **0,44 ms** | 3,7 ms | **3,2 ms** |
| alterar um contato (p50) | 0,46 ms | **0,39 ms** | 3,6 ms | **3,2 ms** |
| entrar com 2 mil contatos, 8 pessoas | 1,3 s | 1,1 s (empate) | 8,3 s | **7,3 s** |
| banco no disco, no fim | 14,3 MB | **11,0 MB** | 14,3 MB | **11,0 MB** |

O Blood grava um pouco mais rápido nos dois sistemas. Os dois esperam o disco confirmar cada gravação.

## Memória e abertura

| | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| parado, com mil contatos | 12,7 MB | **9,2 MB** | 10,2 MB | **9,3 MB** |
| pico de uma pessoa lendo 50 mil | **29 MB** | 66 MB | **22 MB** | 109 MB |
| pico com até 50 pessoas | **49 MB** | 55 MB | 47 MB | 49 MB (empate) |
| abrir até a 1ª resposta, com mil | 27 ms | **3 ms** | 51 ms | **21 ms** |
| abrir até a 1ª resposta, com 50 mil | 27 ms | **13 ms** | **48 ms** | 117 ms |

A abertura do Blood cresce com o banco, e a do Rust, não.

A memória aqui é toda a que o processo ocupa. A do [comparativo](COMPARATIVO.md) é só a privada, num banco de 45 contatos, e por isso é
menor.

## Sem o banco

O banco não é o mesmo programa: o Rust usa o SQLite oficial, escrito em C, e o Blood, um SQLite escrito em Blood. Para ver o resto:

* **Só as regras** (limpar texto, tirar acento, validar telefone e CEP, contar páginas): o Rust ganha 5 das 6 no Linux, de 1,5 a 2 vezes,
  e 4 das 6 no Windows, de 1,1 a 1,6.
* **HTTP sem banco, uma pessoa:** o Blood ganha, de 1,2 a 1,4 vez.
* **HTTP sem banco, 15 pessoas sem pausa:** o Rust atende 1,4 vez mais no Linux. No Windows, o Blood atende 1,15 vez mais em `/saude`, e
  `/dicionario` dá empate. Em todos os casos o Blood gasta de 1,6 a 3,3 vezes menos processador por pedido.

Ou seja: a parte do Blood que atende a rede é boa. O que o segura aqui aparece quando entram o banco grande e várias pessoas.

## O que isto não prova

* **Que uma linguagem é mais rápida que a outra.** O servidor em Blood é nosso, e dá para melhorar: a biblioteca HTTP dele sabe passar
  trabalho para outras linhas de execução, e a primeira página não deveria ficar mais lenta quando o banco cresce. Nada foi ajustado depois de ver os números.
* **Os tempos da sua máquina.** São máquinas virtuais do GitHub, com 4 núcleos e 16 GB, e cada grupo de testes rodou numa. Compare os dois
  lados de uma linha, e não linhas de grupos diferentes.
* **Nada sobre a janela em GPUI, o celular ou a geração de PDF.** Ainda não foram medidos.

## Os números todos

São 258 linhas: o Rust ganha 144, o Blood, 80, e 27 são empate. Outras 5 ficaram sem veredito, por faltar pedido em alguma rodada, e 2 não
valem, porque o Rust contra ele mesmo já deu diferença. Nenhum teste foi anulado por resposta errada. O placar não é nota: há muito mais
linhas com várias pessoas do que de gravação.

* [Todas as tabelas](benchmark/2027-01-01/TABELAS.md), com a menor e a maior rodada de cada número e o processador de cada máquina.
* [O dado bruto](benchmark/2027-01-01), uma linha por rodada, com o SHA-256 dos executáveis.
* [A execução no GitHub](https://github.com/Admnwk/mockcf/actions/runs/53105890715), no commit `187161b`.

Para repetir: `gh workflow run medida.yml -f rodadas=10` numa cópia do repositório, ou `mockcf-medida medir --help` na sua máquina.

**Versões que esperaram os 3 dias** da defesa contra pacote sequestrado: no servidor em Rust, `bitflags`, `hyper-util`, `ryu`, `serde_json`,
`smallvec`, `syn`, `thiserror` e a família `wasm-bindgen`, todas de uma a três correções atrás da última. `matchit` é presa pelo `axum`.
