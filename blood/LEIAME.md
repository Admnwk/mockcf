# mockcf em Blood

O mesmo CRUD, com o mesmo contrato e a mesma tela, na linguagem [Blood](https://github.com/anomalyco/blood). É um
servidor só: não abre janela nem fala HTTPS.

> [!WARNING]
> Blood é pré-alfa e muda sem compatibilidade. Serve para experimentar, não para usar com dado de verdade.

## Rodar

Precisa do Blood 0.0.30 e do que ele pede (Clang 16 ou mais novo; no Windows, também o Visual Studio C++). Para ter a
tela, monte antes a pasta `web` como no README da raiz.

```
cd blood
blood test
blood build mockcf.main -o mockcf-blood.exe
./mockcf-blood.exe
```

Abra <http://127.0.0.1:8641/app/>. Opções: `--porta`, `--dados PASTA` (o padrão é `dados`, ao lado do programa),
`--tela PASTA` (o padrão é `../web/dist`, a partir do programa) e `--fontes PASTA`, as do relatório em PDF (o padrão é `../fontes`). O build completo leva alguns minutos; com `--dev`, menos de um.

Para conferir contra o contrato, com o servidor no ar e um banco novo, na raiz do repositório:

```
cargo run -p mockcf-contrato -- http://127.0.0.1:8641
```

## Como está dividido

| arquivo | o que tem |
|---|---|
| `contato`, `categoria`, `parametro`, `banco`, `copia` | as regras, o SQL e as cópias do banco |
| `texto`, `pagina`, `erro`, `dicionario`, `semente` | as regras puras, a descrição dos campos e os dados de exemplo |
| `unicode`, `unicode_tabelas` | NFC e NFD, que a biblioteca padrão não tem; as tabelas saem de `contrato/gerar_unicode.py` |
| `relatorio` | o relatório em PDF: monta a página em HTML, e o pacote [bloodpdf](https://github.com/ilyasakin/bloodpdf) faz o arquivo |
| `borda`, `api`, `tela`, `main` | o HTTP, as rotas, os arquivos da tela e o programa |

## O que é diferente da implementação em Rust

* **O banco é outro arquivo**, `mockcf-blood.db`: cada programa anota do seu jeito as mudanças de estrutura já feitas.
* **Um programa por vez no banco.** No Windows, o SQLite escrito em Blood segura o arquivo até fechar; nem um leitor entra.
* **`%` malfeito é sempre 400**, no caminho ou na busca (`?q=100%`); o Rust aceita alguns. Quase sempre quem recusa é a
  biblioteca HTTP, com texto simples, antes de chegar no corpo de erro do contrato. O mesmo vale para corpo acima de 1 MB (413).
* **Endereço enorme** (por volta de 9 mil caracteres) a biblioteca HTTP recusa com 414, sem o corpo de erro.
* **O que a biblioteca HTTP recusa sozinha** sai também sem os cabeçalhos de proteção e sem `x-request-id`, e não vai para o registro.
* **Pedido que para no meio** recebe 408 em 60 segundos, e não em 30, sem o corpo de erro. A biblioteca HTTP não deixa mudar o prazo.
  Os outros pedidos seguem atendidos enquanto isso.
* **Pedido com o endereço completo na primeira linha** (`GET http://127.0.0.1:8641/...`) é sempre recusado com 403. O Rust
  aceita, se o endereço for o dele. Nenhum navegador pede assim a um servidor.
* **Erro do banco.** Só o banco ocupado tem recado próprio (503). Disco cheio, banco só para leitura e arquivo estragado
  não chegam separados da biblioteca de SQL: saem como erro interno.
* **A cópia do banco sai só ao abrir**, não quando o dia vira com o programa aberto, e o banco que acabou de nascer ganha a
  primeira na abertura seguinte. O SQLite daqui não tem `VACUUM INTO`: o programa junta o `-wal` ao banco e copia o
  arquivo. A data no nome é a local (a de Greenwich, se o sistema não disser o fuso). Para voltar uma cópia, feche o
  programa, tire o `mockcf-blood.db` e os arquivos `-wal` e `-shm` dele, e ponha a cópia no lugar. Sem o banco e com cópia
  dele na pasta, o programa não abre.
* **Chamado só pelo nome e achado no `PATH`**, o programa não sabe em que pasta está e pede `--dados`, `--tela` e `--fontes`.
* **O começo do relatório segura os outros pedidos.** O desenho do PDF sai da linha de execução que atende, mas a leitura dos contatos usa a
  mesma conexão do resto: no Windows a biblioteca de SQL não deixa abrir outra no mesmo arquivo.
* **Duas cópias abrindo juntas um banco novo**, no Linux: uma pode sair dizendo que o banco está ocupado. Abra de novo. O
  Rust faz a segunda esperar.
* **Acentos do Unicode 15.** As tabelas saem do Python que as gerou; o Rust usa as do Unicode 18. A diferença são letras de
  escritas acrescentadas depois de 2022, que aqui ficam como foram digitadas.
* **Banco estragado.** A biblioteca de SQL recusa abrir quase todo arquivo com estrago. O que ela deixa passar, a conferência de antes da
  cópia do dia procura: o programa avisa, não copia e deixa as cópias de antes onde estão.
* **Queda de energia.** O programa pede ao banco para confirmar cada gravação no disco. Depois de uma falha de escrita, a
  biblioteca de SQL abre outra conexão e volta ao padrão dela, que pode perder as últimas gravações se faltar energia. Para
  voltar ao normal, reabra o programa.
* **Um defeito em tempo de execução encerra o servidor.** Índice fora da faixa ou conta estourada não vira erro 500, como
  no Rust: o programa sai. O que já foi confirmado está gravado.
