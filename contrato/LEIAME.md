# O contrato

Tudo o que uma implementação precisa cumprir está nesta pasta. Ela pode ser escrita em qualquer linguagem.

| Arquivo | O que é |
|---|---|
| `openapi.json` | As rotas, os campos e as respostas. Gerado do servidor em Rust e conferido por teste |
| `casos/*.json` | Cenários por HTTP: o que se pede e o que tem de voltar |
| `regras.json` | Regras puras (limpar texto, validar telefone, contar páginas): entrada e saída, sem servidor nem banco |

## Conferir uma implementação

Suba o servidor com um banco novo (os dados de exemplo entram sozinhos) e rode:

```sh
cargo run -p mockcf-contrato -- http://127.0.0.1:8641
```

O executor fala HTTP simples, sem TLS, direto com o servidor: não usa proxy nem segue redirecionamento.

## O que vale para toda resposta

O executor confere em cada passo, sem o cenário pedir:

- O status e o corpo são os descritos no `openapi.json`: nenhum campo a mais, nenhum a menos. Campo que pode ser `null`
  também vem.
- Todo erro (4xx e 5xx) tem o corpo `Envelope`, até o de uma rota que não existe. O `id` do erro é o mesmo do cabeçalho
  `x-request-id`, e a `mensagem` é uma frase para a pessoa: começa com maiúscula ou número, termina com ponto e
  não traz as palavras mais comuns de erro de banco e de programa. Essa última conferência é parcial.
- O corpo vem como `application/json`, menos onde o `openapi.json` diz `application/pdf`. Erro é sempre JSON.
- Os cabeçalhos de proteção vêm sempre, no erro também: `content-security-policy` com `frame-ancestors 'none'`,
  `x-content-type-options`, `x-frame-options`, `referrer-policy`, `cross-origin-opener-policy`,
  `cross-origin-resource-policy`, `cache-control: no-store` e `x-request-id`, com um número diferente a cada pedido.

O `openapi.json` traz também o que o pedido pode ter (tamanhos, páginas, campos obrigatórios) e a lista dos códigos de
erro. O tamanho conta o texto já limpo: espaço nas pontas não entra. Código fora da lista reprova.

## Nomes que se parecem

| nome | onde | o que é |
|---|---|---|
| `chave` | criar contato ou categoria | o identificador sorteado do pedido, para repetir sem gravar duas vezes |
| `chave` | parâmetros | o nome do parâmetro, como `por_pagina` |
| `grupo` | dicionário | o bloco da ficha em que o campo aparece |
| `guia` | parâmetros | a aba em que o parâmetro aparece |
| `so_ativos` | as duas listas | só os ligados, mesmo onde o campo se chama `ativa` |

## Repetir um pedido

A resposta pode se perder no caminho, e quem pediu tenta de novo. Repetir não pode dar errado nem gravar duas vezes:

- **Criar** com a mesma `chave` e os mesmos dados devolve o registro, com 200. Com outros dados é `chave_usada`; se o registro
  já foi excluído, é `chave_excluida`, e ele não volta.
- **Alterar** com os dados que já estão gravados devolve o registro, com 200 e sem subir a `rev`, se a `rev` do pedido é a
  atual ou a anterior. Fora disso, `rev` diferente da atual é `rev_antiga`.
- **Excluir** de novo é `nao_encontrado`. A tela trata como excluído.

## Relatório em PDF

`GET /relatorios/contatos` aceita o filtro da lista e devolve um PDF com **todos** os contatos dele, sem limite de linhas:

- No alto: o título, o nome da empresa com a data e a hora, o filtro (quando há um) e o total.
- Um grupo por categoria, em ordem de nome, com a quantidade ao lado. Quem não tem categoria vem no fim, em "Sem categoria".
- As colunas Nome, Telefone, Cidade e UF se repetem em toda página, que termina com "Página 1 de 3". Texto comprido quebra a linha,
  e não é cortado.
- O telefone segue o parâmetro `mascara_telefone`, e o contato desativado diz "(desativado)".

O desenho é livre; o que o cenário confere é o texto.

## Falha do banco

Não há cenário para elas, porque dependem da máquina. O código diz o que a pessoa pode fazer:

| código | status | quando |
|---|---|---|
| `ocupado` | 503 | outra gravação segura o banco; passa sozinho |
| `disco_cheio` | 507 | nada foi gravado |
| `somente_leitura` | 500 | falta permissão no arquivo ou na pasta |
| `banco_estragado` | 500 | o arquivo não se lê mais |
| `banco_sumiu` | não abre | o arquivo não está lá, mas há cópias dele |
| `erro_interno` | 500 | o resto; o motivo está no registro, pelo número do pedido |

O pedido que não chega inteiro em 30 segundos é `pedido_demorado` (408), e o corpo acima de 64 KB, `pedido_grande` (413). Um
endereço enorme (perto de 64 KB no Rust) é recusado antes de chegar ao programa: 414, sem o corpo de erro.

## Face sem servidor

Uma tela que usa o núcleo direto não fala HTTP, e o executor não a alcança. Ela responde a cada cenário com um teste da
própria tela, que clica e confere o banco, ou com o motivo de ele não se aplicar. As tabelas `COBERTURA`, em
`gpui/src/telas/testes.rs`, e `cobertura`, em `app/test/jornadas.dart`, listam os cenários, e um teste reprova cenário novo
sem resposta.

## Formato de um cenário

```json
{
  "nome": "o que o cenario prova",
  "passos": [
    {
      "faz": "cria",
      "pede": "POST /categorias",
      "corpo": {"nome": "Vip", "cor": "marca", "ativa": true},
      "status": 201,
      "confere": {"/nome": "Vip", "/uso": 0},
      "guarda": {"id": "/id"}
    },
    {"faz": "abre de novo", "pede": "GET /categorias/{id}", "status": 200, "confere": {"/id": "$id"}}
  ]
}
```

- `pede`: método e caminho, sem o `/api/v1`. `{nome}` vira o valor guardado, aqui e em `cabecalhos`.
- `{base}` e `{porta}` já vêm guardados: o endereço do servidor e a porta dele.
- `corpo`: um texto em vez de um objeto vai como está, para mandar um JSON quebrado.
- `confere` e `guarda`: a chave ou o valor é um ponteiro JSON (RFC 6901).
- `"$nome"` num valor vira o valor guardado, com o tipo dele. Nome que nenhum passo guardou reprova o cenário.
- `{"$repete": ["a", 120]}` vira o texto repetido, para provar limite de tamanho.
- Regras no lugar do valor: `{"$contem": "texto"}`, `{"$em_ordem": ["um", "depois"]}`, `{"$nenhum": ["este", "nem este"]}`,
  `{"$tamanho": 3}`, `{"$minimo": 1}` e `{"$existe": false}`. Com mais de uma no mesmo valor, todas contam.
- De um PDF se confere `/paginas` (quantas), `/texto/0` (o texto de cada página) e `/tudo` (o texto inteiro, na ordem de leitura).
  Entre uma célula e outra pode não vir espaço: confira cada uma à parte, com `$em_ordem`.

Cada cenário funciona sozinho num banco novo e também depois dos outros: ele cria o que altera e só conta com os dados de
exemplo que nenhum outro muda.
