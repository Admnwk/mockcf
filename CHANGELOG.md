# Mudanças

## 0.2.0

* Janela nativa em GPUI (`gpui/`), para Windows: menu, lista e ficha sobre o mesmo núcleo e o mesmo banco, sem servidor.
* Aplicativo para Android (`app/`), em Flutter, com o núcleo em Rust dentro: todas as telas, sem servidor e sem rede.
* O servidor também em Blood (`blood/`), que cumpre os mesmos cenários e serve a mesma tela.
* Contrato mais apertado: toda resposta é conferida contra o `openapi.json` e traz os cabeçalhos de proteção, e há casos
  novos para quem chama, versão antiga de categoria, limites de tamanho e descrição dos cadastros.
* Repetir um pedido cuja resposta se perdeu dá certo: alterar de novo não acusa mais "Outra pessoa alterou", excluir de novo
  diz que já estava excluído, e a criação atrasada não traz de volta quem foi excluído. Salvar sem mudar nada não sobe a versão.
* Cópia diária do banco na pasta `copias`, com parâmetros para ligar e para quantas guardar, e uma cópia antes de cada mudança
  de estrutura. Se o banco some e há cópias, o programa diz, em vez de começar outro. O README ensina a voltar uma cópia.
* O erro do banco diz o que houve: ocupado, disco cheio, só para leitura, estragado, ou de uma versão mais nova do programa.
* Outro programa segurando o banco não para mais a leitura.
* Procurar só por número acha também no nome e na cidade ("Loja 24 Horas").
* Telefone colado do celular com `+55` é aceito, e DDD com zero é recusado.
* Registro do servidor em `dados/mockcf.log`, com a hora local.
* Pedido parado no meio é encerrado em 30 segundos.
* O banco ganha a estrutura 2. O de uma 0.1.0 se acerta sozinho ao abrir, com uma cópia antes; depois disso a 0.1.0 não o
  abre mais.
* O pacote para Windows leva também a janela em GPUI, o `mockcf-gpui.exe`.
* As regras puras em Rattle (`rattle/`), com prova, conferidas pelos mesmos casos de `contrato/regras.json`.

## 0.1.0

A primeira versão, com executável para Windows.

* Contrato: OpenAPI, casos em JSON e regras puras, com um programa que os roda contra qualquer implementação.
* Implementação em Rust (Axum e SQLite): contatos, categorias, CEP de exemplo e parâmetros.
* Tela em Quasar: lista, ficha, parâmetros e resumo, com teclado, tema claro e escuro, e uso no celular.
* Janela própria e, com `--https`, TLS 1.3 com troca de chaves pós-quântica.
* Porta 8641 ocupada não impede de abrir a janela, e o erro na abertura espera a pessoa ler.
