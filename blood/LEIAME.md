# mockcf em Blood

O mesmo CRUD, com o mesmo contrato e a mesma tela, na linguagem [Blood](https://github.com/anomalyco/blood). É um
servidor só: não abre janela nem fala HTTPS.

> [!WARNING]
> Blood é pré-alfa e muda sem compatibilidade. Serve para experimentar, não para usar com dado de verdade.

## Rodar

Precisa do Blood 0.0.26 e do que ele pede (Clang 16 ou mais novo; no Windows, também o Visual Studio C++). Para ter a
tela, monte antes a pasta `web` como no README da raiz.

```
cd blood
blood test
blood build mockcf.main -o mockcf-blood.exe
./mockcf-blood.exe
```

Abra <http://127.0.0.1:8641/app/>. Opções: `--porta`, `--dados PASTA` (o padrão é `dados`, ao lado do programa) e
`--tela PASTA` (o padrão é `../web/dist`, a partir do programa). O build completo leva alguns minutos; com `--dev`, menos de um.

Para conferir contra o contrato, com o servidor no ar e um banco novo, na raiz do repositório:

```
cargo run -p mockcf-contrato -- http://127.0.0.1:8641
```

## Como está dividido

| arquivo | o que tem |
|---|---|
| `contato`, `categoria`, `parametro`, `banco` | as regras e o SQL |
| `texto`, `pagina`, `erro`, `dicionario`, `semente` | as regras puras, a descrição dos campos e os dados de exemplo |
| `unicode`, `unicode_tabelas` | NFC e NFD, que a biblioteca padrão não tem; as tabelas saem de `contrato/gerar_unicode.py` |
| `borda`, `api`, `tela`, `main` | o HTTP, as rotas, os arquivos da tela e o programa |

## O que é diferente da implementação em Rust

* **O banco é outro arquivo**, `mockcf-blood.db`: cada programa anota do seu jeito as mudanças de estrutura já feitas.
* **Um programa por vez no banco.** No Windows, o SQLite escrito em Blood segura o arquivo até fechar; nem um leitor entra.
* **`%` malfeito é sempre 400**, no caminho ou na busca (`?q=100%`); o Rust aceita alguns. Quase sempre quem recusa é a
  biblioteca HTTP, com texto simples, antes de chegar no corpo de erro do contrato. O mesmo vale para corpo acima de 1 MB (413).
* **Chamado só pelo nome e achado no `PATH`**, o programa não sabe em que pasta está e pede `--dados`.
* **Um defeito em tempo de execução encerra o servidor.** Índice fora da faixa ou conta estourada não vira erro 500, como
  no Rust: o programa sai. O que já foi confirmado está gravado.
