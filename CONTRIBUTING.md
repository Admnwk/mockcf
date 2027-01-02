# Como contribuir

Issues and pull requests can be in English or Portuguese.

Issues e pull requests podem ser em português ou em inglês. O código, os comentários e os documentos são em português; só o README e o
`docs/BENCHMARK.md` têm as duas versões: mudou o arquivo `.pt-BR.md`, mude também o outro.

## O caminho

1. Faça uma cópia do repositório e um ramo para a mudança.
2. Rode os testes antes de mexer, para saber que o ponto de partida está verde.
3. Mudança de comportamento começa no contrato: escreva o caso em `contrato/casos/`, veja falhar, e só então implemente.
4. Mudança grande (cadastro novo, tecnologia nova): abra uma issue antes.

## Os testes

```
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cd web
pnpm conferir:api
pnpm test
pnpm build
pnpm test:telas
```

* Mudou a API? Atualize o arquivo com `ATUALIZAR_OPENAPI=1 cargo test -p mockcf --test contrato` e os tipos da tela com
  `pnpm gerar:api`. O CI reprova os dois se ficarem para trás.
* Os testes de tela (`web/testes/telas`) abrem o navegador contra o servidor de `target/debug`, cada um com um banco novo. Antes da
  primeira vez, `pnpm exec playwright install chromium`. Outro servidor: `MOCKCF_EXE=caminho`.
* A janela em GPUI é outro workspace, para Windows e Linux: dentro de `gpui/`, `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings` e `cargo test`.
* O aplicativo de celular: dentro de `app/ponte/`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` e `cargo build` (os testes de tela usam essa biblioteca); depois, dentro de `app/`, `flutter analyze` e
  `flutter test`. Mudou o `ponte/src/api.rs`? Gere de novo com `flutter_rust_bridge_codegen generate`; o CI confere.
* O servidor em Blood tem os testes dele: dentro de `blood/`, `blood test` e `blood lint`. Regra que muda no `crates/core`
  muda também lá, e a estrutura do banco é conferida por teste.
* As regras em Rattle só compilam no Linux; quem não tem um manda para um ramo, e o CI prova, roda os casos e planta os
  defeitos. Regra pura que muda no `crates/core` muda também em `rattle/`. Função nova entra com defeito plantado.
* Para mexer na tela com recarga automática: um terminal com `cargo run -p mockcf -- --sem-janela`, outro com
  `pnpm dev`, e abra <http://127.0.0.1:9641/app/>.

## O que uma mudança precisa respeitar

* **Nada falha calado.** Erro vira mensagem em português na tela e detalhe no registro do servidor, nunca o contrário.
* **Conferir e gravar na mesma transação.** Toda alteração leva `rev`; toda criação aceita `chave`.
* **Sem `unwrap`, `expect` nem `panic!`** fora de teste, e sem `unsafe`: o clippy reprova.
* **O `core` não conhece HTTP**, e um teste confere.
* **Cor só em `web/src/css/temas.css`** e, na janela, em `gpui/src/telas/tema.rs`, e no aplicativo, em `app/lib/tema.dart`, com os mesmos valores.
  Testes conferem.
* **Só dado inventado** em exemplo, teste, foto e relato. Nunca nome, telefone ou documento de alguém.

## Licença

Ao contribuir, você concorda em licenciar a contribuição sob a [MPL-2.0](LICENSE).
