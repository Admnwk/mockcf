# Mudanças

## 0.5.0

A lista de contatos sai em PDF, e o programa chega ao Linux. Na tela web, acabam dois casos em que ela não aparecia direito.

**Ao atualizar:** troque os arquivos do programa e deixe a pasta `dados` onde está. O banco é o mesmo da 0.4.0, nos dois sentidos.

### Para quem usa

* A lista de contatos ganha o botão **Relatório**: um PDF com todos os contatos do filtro, agrupados por categoria.
* Há pacote para Linux de 64 bits, com os dois programas: o servidor com a tela web, que abre no Chrome, no Edge, no Brave ou no
  Chromium, e a janela nativa.
* Num computador em outro idioma, o navegador não cobre mais a tela web oferecendo tradução, que mandaria os dados da tela para fora.
* A tela web não fica mais em branco quando o navegador demora a abrir, como num computador de disco lento.
* Uma cópia velha do banco que não se deixa apagar não impede mais as outras de sair, e o registro diz qual foi.

### Para quem escreve uma implementação

**Quem passava no contrato da 0.4.0 precisa acrescentar duas coisas.**

* `GET /relatorios/contatos`, que devolve `application/pdf`. O que ele tem de trazer está em `contrato/LEIAME.md`, e o cenário 12 confere
  o texto do arquivo.
* `GET /dicionario`: todo cadastro traz `relatorio`, que diz se há esse endereço para ele.

### No código-fonte, fora do pacote

* O servidor em Blood confere o banco antes da cópia do dia. Se ele estiver estragado, avisa, não copia e deixa as cópias boas onde estão. Também avisa quando não sabe quantas guardar.
* No relatório do servidor em Blood, um contato não se parte mais entre duas páginas, e uma categoria de nome comprido não encolhe a folha inteira.
* O servidor em Blood lê as fontes do relatório na pasta `fontes`; em outro lugar, diga com `--fontes`.
* O README e o `docs/BENCHMARK.md` agora são em inglês, e a versão em português está em `README.pt-BR.md` e em
  `docs/BENCHMARK.pt-BR.md`.
* `docs/BENCHMARK.md`: qual servidor responde mais rápido, Rust ou Blood, com a metodologia e o dado bruto. As regras
  puras também foram medidas em WebAssembly, no navegador.

## 0.4.0

O contrato diz tudo o que uma implementação precisa saber: limites, opções e códigos de erro. Para quem só usa, muda pouco.

**Ao atualizar:** troque os arquivos do programa e deixe a pasta `dados` onde está. O banco é o mesmo da 0.3.0, nos dois sentidos.

### Para quem usa

* Na tela web, telefone e CEP colados com um caractere invisível no meio são aceitos, como já eram na janela e no celular.
* A tela web e a janela nativa saem com as bibliotecas de desenho em versões novas.

### Para quem escreve uma implementação

**Quem passava no contrato da 0.3.0 precisa acrescentar `opcoes` e `maximo`.**

* `GET /dicionario`: todo campo traz `opcoes`, os valores aceitos com o nome de cada um. Só a cor da etiqueta tem alguma.
* `GET /parametros`: todo parâmetro traz `maximo`, o tamanho do texto livre.
* O `openapi.json` diz os tamanhos, as páginas aceitas, as respostas 4XX e 5XX de toda rota e a lista dos códigos de erro. Código
  fora da lista reprova no executor.

### No código-fonte, fora do pacote

* No servidor em Blood, a falha no registro diz o método e a etapa, e o programa achado pelo `PATH` pede também `--tela`, em
  vez de procurar a tela na pasta atual.
* O CI usa as versões travadas em todo passo, prende cada action pelo commit, confere as dependências toda semana, e a versão só
  sai de um commit que os testes aprovaram.

## 0.3.0

O que a pessoa digita não some, o erro aparece onde ela está, e lista e ficha fazem o que foi pedido.

**Ao atualizar:** troque os arquivos do programa e deixe a pasta `dados` onde está. O banco é o mesmo da 0.2.0, nos dois sentidos.

### Para quem usa

* **O CEP não escreve mais por cima do endereço.** Ele preenche o campo vazio, ou o que o CEP anterior preencheu. O que a
  pessoa digitou fica, com o botão "Usar o endereço do CEP" para quem quiser trocar. Mexer só na pontuação do CEP não procura de
  novo. Vale na tela web, na janela nativa e no celular.
* **O erro aparece onde a pessoa está.** Com a tela rolada, a faixa do erro ficava fora da vista e o botão parecia não fazer
  nada. Agora a tela vai até ela, ou até o campo recusado.
* Na tela web, salvar logo depois de digitar o CEP espera o endereço chegar, como as outras já faziam.
* Na tela web, com o programa fechado ou trocado por outra versão, o clique no menu diz o que houve e oferece recarregar.
* Na tela web, se o programa não responde em 20 segundos, a tela para de esperar e diz o que fazer. Antes, a ficha ficava presa.
* Na tela web, Ctrl+S sem nada mudado não grava.
* **Ficha que outra pessoa excluiu.** O que está digitado não se perde: a tela oferece "Salvar como novo", e pergunta antes de sair.
  Vale nas três telas.
* **Colar um texto comprido** não corta mais o fim, nem recusa a colagem, calado: o texto fica e o campo diz qual é o limite e quantas
  letras há. O espaço em volta sai sozinho. Vale nas três telas.
* O filtro da lista também oferece as categorias desativadas: os contatos delas continuam lá. Vale nas três telas.
* Na tela web e na janela: dois cliques rápidos em "Próxima página" andam duas; Enter logo depois de digitar a busca espera a lista
  nova, em vez de abrir uma linha da antiga; a exclusão que demora não se repete; e digitar o nome na lista aceita espaço.
* Na tela web, escrever o nome da categoria e sair do campo a escolhe. Outro texto volta ao que estava escolhido: o campo não
  mostra mais o que não vai ser gravado.
* Na tela web, os parâmetros mudados em outra aba aparecem ao trocar de tela, Esc volta para a lista também com o cursor na
  categoria ou na cor, e uma busca que falha não deixa na tela as linhas da anterior.
* Na tela web, no tablet, o primeiro toque num grupo do menu o abre. Na tela estreita, Esc fecha só o menu.
* **A janela nativa avisa antes de o Windows encerrar a sessão** com uma ficha por salvar ou uma exclusão em andamento, e espera
  a exclusão terminar para fechar. Clicar várias vezes no X faz uma pergunta só.
* Sair no meio de uma exclusão diz "Ainda excluindo", e não "Ainda salvando". Vale nas três telas.
* Fechar o programa enquanto a cópia do dia sai não deixa mais parte do banco no arquivo `-wal`, ao lado dele.
* Disco cheio ou queda ao trocar o tema não apagam a escolha de antes, na janela e no celular.
* O `janela.log` diz a versão e o lugar em que o programa parou, e o cheio fica guardado como `janela.1.log`.

### No código-fonte, fora do pacote

* **No aplicativo para Android, banco que não abre volta a uma cópia.** A tela diz de quando é a cópia mais nova e pergunta antes. O banco
  estragado fica guardado, a cópia que também estragou dá a vez à anterior, e uma queda no meio da troca não deixa sem banco. O
  estrago agora se procura ao abrir, no arquivo inteiro.
* No aplicativo, cancelar uma pergunta não rola mais a tela para longe do recado de erro.
* No aplicativo, na troca de aparelho o banco fica no antigo: antes, em alguns aparelhos, ele podia ir junto.
* Testes de tela com o Playwright, em `web/testes/telas`.

## 0.2.0

O que se digita fica mais protegido, o banco ganha cópia diária, e o pacote para Windows leva também a janela nativa.

**Ao atualizar:** troque os arquivos do programa e deixe a pasta `dados` onde está. O banco de uma 0.1.0 se acerta sozinho ao
abrir, com uma cópia antes, em `dados/copias`. Depois disso a 0.1.0 não abre mais esse banco.

### Para quem usa

* **Resposta perdida.** Salvar de novo não acusa mais "Outra pessoa alterou", excluir de novo diz que já estava excluído, e a
  criação atrasada não traz de volta quem foi excluído: a tela pergunta. Salvar sem mudar nada não sobe a versão do registro.
* **Cópia diária do banco** na pasta `copias`, com as 7 mais novas. Os parâmetros ligam, desligam e dizem quantas guardar, e o
  Resumo mostra o dia da última. Antes de mudar a estrutura do banco sai uma cópia à parte, que não se apaga sozinha. O README
  ensina a voltar uma cópia.
* **O erro do banco diz o que houve:** ocupado, disco cheio, só para leitura, estragado ou de uma versão mais nova do
  programa. Se o arquivo some e há cópias, o programa avisa, em vez de começar outro.
* Outro programa gravando no banco não para mais a leitura.
* Procurar só por número acha também no nome e na cidade ("Loja 24 Horas").
* Telefone colado do celular com `+55` é aceito, e DDD com zero é recusado ao salvar.
* Uma opção gravada por versão mais nova não para mais a lista: vale a de fábrica.
* "1 contato usa esta categoria", e não "1 contato(s) usam".

### Programa

* `mockcf-gpui.exe` no pacote para Windows: janela nativa em GPUI, com menu, lista e ficha sobre o mesmo núcleo e o mesmo
  banco, sem servidor e sem navegador. O fonte está em `gpui/`.
* Registro do servidor em `dados/mockcf.log`, com a hora local. É onde se acha o número que acompanha uma falha na tela.
* Pedido parado no meio é encerrado em 30 segundos (408), e o grande demais tem recado próprio (413).
* `--dados ""` é recusado, em vez de pôr o banco na pasta atual.

### No código-fonte, fora do pacote

* Aplicativo para Android (`app/`), em Flutter, com o núcleo em Rust dentro: todas as telas, sem servidor e sem rede.
* O servidor também em Blood (`blood/`), que cumpre os mesmos cenários e serve a mesma tela.
* As regras puras em Rattle (`rattle/`), com prova, conferidas pelos mesmos casos de `contrato/regras.json`.
* Contrato mais apertado: toda resposta é conferida contra o `openapi.json` e traz os cabeçalhos de proteção, com casos novos
  para quem chama, pedido repetido, versão antiga, limites de tamanho e descrição dos cadastros.

## 0.1.0

A primeira versão, com executável para Windows.

* Contrato: OpenAPI, casos em JSON e regras puras, com um programa que os roda contra qualquer implementação.
* Implementação em Rust (Axum e SQLite): contatos, categorias, CEP de exemplo e parâmetros.
* Tela em Quasar: lista, ficha, parâmetros e resumo, com teclado, tema claro e escuro, e uso no celular.
* Janela própria e, com `--https`, TLS 1.3 com troca de chaves pós-quântica.
* Porta 8641 ocupada não impede de abrir a janela, e o erro na abertura espera a pessoa ler.
