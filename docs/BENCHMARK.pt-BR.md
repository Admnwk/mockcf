# O Blood é mais rápido que o Rust?

[English](BENCHMARK.md)

**Aqui, depende do que se pede.** Com uma pessoa só, cada um ganha em alguns testes: no Linux, o Blood grava e faz PDF mais rápido; no
Windows, o PDF é do Rust, e gravar um contato dá empate. A lista o Rust abre muito mais rápido nos dois. Com 50 mil contatos e de 5 a 50
pessoas ao mesmo tempo, o servidor em Rust atende de 3,7 a 5,9 vezes mais pedidos. Dentro do navegador, as regras em Rust rodam de 3 a 4
vezes mais rápido, e as de Blood pesam menos da metade para baixar.

Medida de 1º de janeiro de 2027, com **Blood 0.0.30** e **Rust 1.101.0**. Blood é pré-alfa e muda quase todo dia: cada número vale
para essa versão. São dois programas inteiros, com as bibliotecas de cada um, e não duas linguagens em geral. As regras, escritas
antes da primeira medida, estão em [METODOLOGIA.md](METODOLOGIA.md).

## Com várias pessoas

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmark/2027-01-01-com-pdf/pessoas-escuro.svg">
  <img src="benchmark/2027-01-01-com-pdf/pessoas-claro.svg" alt="Pedidos por segundo em Rust e em Blood com 1, 5, 15 e 50 pessoas">
</picture>

O servidor em Rust reparte os pedidos entre os núcleos; o de Blood atende num laço só, e por isso fica no mesmo lugar com 1 ou com 50
pessoas. Isso é parte da diferença, e não toda: preso a **um núcleo**, o Rust ainda atende 128 pedidos por segundo contra 70 no Linux,
e 69 contra 38 no Windows.

No uso de verdade, com uma pausa entre um pedido e outro, o que se sente é a espera:

| 15 pessoas, 50 mil contatos | Rust | Blood |
|---|---:|---:|
| espera do meio (p50), Linux | **1,5 ms** | 44 ms |
| espera ruim (p95), Linux | **60 ms** | 115 ms |
| espera do meio (p50), Windows | **4,0 ms** | 183 ms |
| espera ruim (p95), Windows | **112 ms** | 314 ms |

Com 50 pessoas, a espera do meio no Blood chega a quase meio segundo no Linux e a 1,3 segundo no Windows. No Rust, fica em 2,5 e 78 ms.

## Lendo, uma pessoa

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmark/2027-01-01-com-pdf/leituras-escuro.svg">
  <img src="benchmark/2027-01-01-com-pdf/leituras-claro.svg" alt="Tempo de cada leitura em Rust e em Blood com 50 mil contatos">
</picture>

* **A primeira página é onde o Blood mais perde:** 23 vezes no Linux e 28 no Windows. No Linux, com mil contatos ela leva 0,75 ms; com
  50 mil, 26. No Rust, vai de 0,55 para 1,1.
* **O Blood ganha em busca que percorre tudo:** por telefone e sem resultado, de 1,4 a 2,6 vezes, e no resumo.
* **Uma ficha depende do sistema:** o Blood é 2,4 vezes mais rápido no Linux, e o Rust, 3,2 vezes no Windows.

## Gravando

| 50 mil contatos no banco | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| criar um contato (p50) | 0,45 ms | **0,32 ms** | 3,4 ms | 3,1 ms (empate) |
| alterar um contato (p50) | 0,34 ms | **0,25 ms** | 3,2 ms | 3,0 ms (empate) |
| entrar com 2 mil contatos, 8 pessoas | 0,73 s | **0,55 s** | 8,7 s | **7,4 s** |
| banco no disco, no fim | 14,3 MB | **11,0 MB** | 14,3 MB | **11,0 MB** |

No Linux, o Blood grava de 1,3 a 1,4 vez mais rápido. Os dois esperam o disco confirmar cada gravação.

## O relatório em PDF

| cadastro inteiro | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| mil contatos, 22 páginas (p50) | 20 ms | **7,5 ms** | **23 ms** | 60 ms |
| 50 mil contatos, 1.043 páginas (p50) | 0,85 s | **0,40 s** | **1,2 s** | 3,0 s |
| memória no pico, 50 mil | **68 MB** | 334 MB | **37 MB** | 187 MB |
| tamanho do arquivo, 50 mil | 3,7 MB | **3,2 MB** | 3,7 MB | **3,2 MB** |

* **O Blood faz mais, e no Linux ainda chega antes.** Ele lê HTML e CSS e monta a página, em 2,1 vezes menos tempo que o Rust, que só
  desenha. No Windows é o contrário: o Rust termina 2,5 vezes antes. Nos dois sistemas o Blood pede 5 vezes mais memória.
* **Quem usa o cadastro enquanto o relatório sai, com 50 mil contatos:** metade das fichas abre em cerca de 1 ms ou menos, nos dois
  servidores e nos dois sistemas. No Rust, a espera ruim (p95) também fica abaixo de 1 ms. No Blood, ela vai a 95 ms no Linux e a perto de 2,4 s no Windows: a
  leitura dos 50 mil contatos ocupa a única conexão dele com o banco. No Windows esse número só existe em 9 das 10 rodadas, e por isso sai
  sem veredito na tabela completa.

## Memória e abertura

| | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| parado, com mil contatos | 13,6 MB | **10,5 MB** | 10,3 MB | 10,4 MB (empate) |
| pico de uma pessoa lendo 50 mil | **30 MB** | 67 MB | **22 MB** | 112 MB |
| pico com até 50 pessoas | **49 MB** | 57 MB | 47 MB | 49 MB (empate) |
| abrir até a 1ª resposta, com mil | 42 ms | **4 ms** | 53 ms | **18 ms** |
| abrir até a 1ª resposta, com 50 mil | 42 ms | **22 ms** | **53 ms** | 137 ms |

A abertura do Blood cresce com o banco, e a do Rust, não.

A memória aqui é toda a que o processo ocupa. A do [comparativo](COMPARATIVO.md) é só a privada, num banco de 45 contatos, e por isso é
menor.

## Sem o banco

O banco não é o mesmo programa: o Rust usa o SQLite oficial, escrito em C, e o Blood, um SQLite escrito em Blood. Para ver o resto:

* **Só as regras** (limpar texto, tirar acento, validar telefone e CEP, contar páginas): no Linux, o Rust ganha 5 das 6, de 1,4 a 2,1
  vezes, e o Blood, a conta das páginas, por 1,2. No Windows, o Rust ganha 2, o Blood, 1, e 3 dão empate.
* **HTTP sem banco, uma pessoa:** o Blood ganha no Linux, de 1,2 a 1,3 vez. No Windows, empate.
* **HTTP sem banco, 15 pessoas sem pausa:** o Rust atende de 1,5 a 1,6 vez mais no Linux, e no Windows dá empate. Em todos os casos o Blood
  gasta de 1,8 a 2,7 vezes menos processador por pedido.

Ou seja: a parte do Blood que atende a rede é boa. O que o segura aqui aparece quando entram o banco grande e várias pessoas.

## No navegador

As mesmas regras, compiladas para WebAssembly e rodando no Chrome 159: é o que uma tela usaria para conferir o que se digita com o código do
servidor, sem perguntar a ele.

| | Rust | Blood |
|---|---:|---:|
| tamanho do módulo | 194 KB | **104 KB** |
| tamanho com gzip, que é o que se baixa | 90 KB | **39 KB** |
| limpar um texto, Linux | **194 ns** | 766 ns |
| preparar o texto da busca, Linux | **454 ns** | 1.719 ns |
| validar um nome, Linux | **127 ns** | 402 ns |
| validar um telefone, Linux | **733 ns** | 2.585 ns |
| validar um CEP, Linux | **478 ns** | 1.630 ns |
| contar as páginas, Linux | 1,5 ns | 1,6 ns (empate) |

No Windows os vencedores são os mesmos, com quase os mesmos números.

* **Nas regras de texto, o Rust é de 3,2 a 4 vezes mais rápido.** Fora do navegador a diferença era de 1,4 a 2,1 no Linux: é o Blood que perde
  mais ao entrar nele. Não investigamos por quê.
* **O módulo do Blood é 2,3 vezes menor para baixar.** Parte disso é a tabela de acentos: a do Rust vem de uma biblioteca, com mais
  do que o cadastro usa.
* **Compilar para ocupar menos quase não ajuda:** o módulo encolhe 2% no Rust e 6% no Blood, já com gzip. Em troca, as regras de texto em
  Rust levam o dobro do tempo, e a conta das páginas, 5,5 vezes mais.
* **Para uma tela, a velocidade aqui não decide:** a regra mais lenta leva menos de 3 milésimos de milissegundo, e ninguém
  percebe. Quem se sente é o tamanho, numa rede lenta.

## O que isto não prova

* **Que uma linguagem é mais rápida que a outra.** Os dois servidores são nossos, e dá para melhorar: a primeira página do Blood não deveria
  ficar mais lenta quando o banco cresce, e o PDF do Rust não foi afinado.
* **Que ninguém mexeu depois de ver números.** Um ensaio mostrou que o servidor em Blood parava de atender enquanto fazia um relatório. Era
  defeito nosso; foi corrigido, e tudo se mediu de novo. Fora isso, nada foi ajustado. Está anotado no fim da
  [metodologia](METODOLOGIA.md#mudanças-nesta-página).
* **Os tempos da sua máquina.** São máquinas virtuais do GitHub, com 4 núcleos e 16 GB, e cada grupo de testes rodou numa. Compare os dois
  lados de uma linha, e não linhas de grupos diferentes.
* **Nada sobre a janela em GPUI ou o celular.** Ainda não foram medidos.
* **Quanto o módulo demora para abrir no navegador**, nem quanto custa passar o texto do JavaScript para ele. Também não foram medidos.

## Os números todos

São 320 linhas: o Rust ganha 187, o Blood, 85, e 37 são empate. Outras 11 ficaram sem veredito, por faltar pedido em alguma rodada.
Nenhum teste foi anulado por resposta errada. O placar não é nota: há muito mais linhas com várias pessoas do que de gravação.

Elas vêm de duas execuções do mesmo dia:

| | os servidores | as regras, dentro e fora do navegador |
|---|---|---|
| tabelas, com a menor e a maior rodada e o processador | [TABELAS.md](benchmark/2027-01-01-com-pdf/TABELAS.md) | [TABELAS.md](benchmark/2027-01-01-navegador/TABELAS.md) |
| dado bruto, uma linha por rodada | [pasta](benchmark/2027-01-01-com-pdf) | [pasta](benchmark/2027-01-01-navegador) |
| execução no GitHub | [53141867742](https://github.com/Admnwk/mockcf/actions/runs/53141867742) | [53151784418](https://github.com/Admnwk/mockcf/actions/runs/53151784418) |
| commit | `5ed5f37` | `94050dc` |

* **As regras da primeira execução não valem mais.** O medidor atrapalhava só o lado em Rust na conta das páginas, e dava ao Blood uma
  vantagem de 1,7 no Linux que era, na verdade, de 1,2. Está anotado na [metodologia](METODOLOGIA.md#mudanças-nesta-página).
* [A medida anterior](benchmark/2027-01-01), do mesmo dia, antes do PDF e da correção no Blood. As máquinas do GitHub mudam de uma vez para
  a outra: compare os dois lados de uma medida, e não uma medida com a outra.

Para repetir: `gh workflow run medida.yml -f rodadas=10` numa cópia do repositório (e `-f grupos='["navegador"]'` para só uma parte), ou `mockcf-medida medir --help` na sua máquina.

**Versões que esperaram os 3 dias** da defesa contra pacote sequestrado: no servidor em Rust, `bitflags`, `hyper-util`, `ryu`, `serde_json`,
`smallvec`, `syn`, `thiserror` e a família `wasm-bindgen`, todas de uma a três correções atrás da última. `matchit` é presa pelo `axum`.
