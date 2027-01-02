# Como o benchmark é feito

Este documento foi escrito **antes da primeira medida**, e o histórico do repositório mostra isso. Regra que mudar depois fica
anotada no fim, com a data e o motivo.

## A pergunta

O mesmo cadastro existe em Rust e em Blood, com o mesmo contrato e a mesma tela. Para quem usa, qual responde mais rápido, qual
aguenta mais gente e qual gasta menos?

**O que o resultado não prova:** que uma linguagem é mais rápida que a outra em geral. Aqui se medem dois programas inteiros, com
as bibliotecas que cada um usa. Blood é pré-alfa e muda quase todo dia: o número vale para a versão escrita ao lado dele.

## Três camadas

| camada | o que mede | o que fica de fora |
|---|---|---|
| Regras puras | limpar texto, juntar acentos, validar telefone e CEP, contar páginas | rede e banco |
| HTTP sem banco | `/saude` e `/dicionario` | banco |
| Cadastro completo | listar, buscar, abrir, criar, alterar, resumo | nada |

A separação existe porque o banco não é o mesmo programa: o servidor em Rust usa o SQLite oficial, escrito em C, e o de Blood usa um
SQLite escrito em Blood. Uma diferença que só aparece na terceira camada é do banco ou do acesso a ele, não da linguagem.

## O que é igual

* **O trabalho:** as mesmas rotas, os mesmos pedidos, na mesma ordem. Os dois passam nos mesmos cenários do contrato antes de medir.
* **Os dados:** os mesmos contatos inventados, gerados com a mesma semente, nos dois bancos.
* **A garantia de gravação:** os dois esperam o disco confirmar cada gravação (`synchronous = FULL`, com WAL).
* **A otimização:** nível 3 e LTO "thin" nos dois. Conta de inteiro que estoura é erro nos dois, e não uma volta calada.
* **O processador-alvo:** `x86-64-v3` nos dois. É o padrão do Blood; o do Rust é mais conservador, e compará-los sem igualar daria
  vantagem ao Blood.
* **A máquina e a hora:** os dois rodam no mesmo computador, intercalados.

## O que não é igual, e para que lado pesa

* **Núcleos.** O servidor em Rust reparte os pedidos entre todos os núcleos; o de Blood atende num laço só, que é o padrão da
  biblioteca HTTP dele. Ela também sabe passar trabalho para outras linhas de execução, e o mockcf só usa isso no relatório em PDF.
  Por isso o teste com várias pessoas sai de dois jeitos: com a máquina inteira e com **um núcleo para cada servidor**. Sai também o tempo de
  processador por pedido, que não depende de quantos núcleos havia.
* **Conexões de leitura.** O Rust lê o banco com 4 conexões, e o Blood, com uma só. A biblioteca do Blood aceita várias no Linux, mas
  com um laço só elas não teriam quem as usasse ao mesmo tempo.
* **Funções.** O servidor em Rust guarda registro em arquivo, e o de Blood não. Os dois são medidos como vêm.

## O que se mede

As **regras puras** rodam em dois programas à parte, `medida/src/regras.rs` e `blood/medida/main.blood`, com os casos de
`contrato/regras.json`: 200 mil voltas por rodada. A soma do que cada regra devolveu tem de ser igual nos dois, senão ela sai como
"anulada". Cada programa roda também com um décimo das voltas: a regra cujo tempo não cresce com elas, ou que dá menos de 0,1 ns por
chamada, foi calculada uma vez só, e sai como "anulada". O **HTTP sem banco** é medido com uma pessoa e com 15 sem pausa. O **cadastro completo**:

1. **Leitura, uma pessoa**, com 1 mil e com 50 mil contatos no banco: primeira página, última página, busca por nome, por telefone e
   sem resultado, uma ficha, os vizinhos dela e o resumo.

O resto, só com 50 mil:

2. **Entrada:** criar um contato por vez, alterar um contato, e o tempo total para 8 pessoas juntas entrarem com 2 mil contatos pela API.
3. **Uso real:** 1, 5, 15 e 50 pessoas ao mesmo tempo, com 9 leituras para cada gravação e uma pausa de 200 ms entre um pedido e
   o seguinte de cada pessoa.
4. **No limite:** as mesmas pessoas sem pausa, para achar quantos pedidos por segundo cada servidor entrega.
5. **Consumo:** memória parado, no pico e 10 segundos depois da carga; tempo de processador; tamanho do banco; tempo entre abrir o
   programa e a primeira resposta, com folga de 5 ms.

Com um núcleo só se medem 15 pessoas, com e sem pausa. Memória é a que o processo ocupa de fato, olhada de 50 em 50 ms.

Cada leitura é pedida 300 vezes por rodada, ou durante 5 segundos, o que vier primeiro, depois de um aquecimento de 30 pedidos que
não conta. Cada teste com várias pessoas dura 5 segundos, depois de 1 de aquecimento. Cada rodada abre o servidor de novo, sobre uma
cópia do mesmo banco, que o medidor acabou de gravar: os dois leem um arquivo que já está na memória do sistema.

A cópia diária do banco, que é um parâmetro do programa, fica desligada nos dois: ela gravaria no meio da medida.

Cada pessoa só pede de novo depois de receber a resposta, como numa tela. Este método não mostra o que aconteceria se os pedidos
chegassem num ritmo fixo, sem esperar o servidor.

## As regras no navegador

As mesmas regras puras, compiladas para WebAssembly, rodam dentro do Chrome. É o que faria uma tela que conferisse o que se digita com o
código do servidor, sem perguntar a ele. Mede-se:

1. **O tamanho do módulo**, inteiro e comprimido com gzip, que é como um site o manda.
2. **O tempo de cada regra**, com os mesmos casos e as mesmas 200 mil voltas.

Cada lado sai em duas compilações: a comum, com nível 3, e uma "menor", que troca velocidade por tamanho (`z`). LTO "thin", conta que
estoura é erro e instruções de 128 bits, nos dois. Nenhum passa por um otimizador a mais depois de compilado.

* **O código** é o do cadastro. Em Rust, o módulo usa os próprios arquivos do núcleo, `texto.rs` e `recorte.rs`, sem o banco. Em Blood,
  as funções são chamadas direto.
* **As funções de fora:** nenhuma, nos dois; o módulo que pedir alguma, ou que trouxer o nome das funções, é recusado.
* **O relógio** é o do navegador, e fica fora do módulo: ele marca antes e depois de uma chamada só, que faz todas as voltas.
* **Aquecimento:** um segundo por regra. O navegador começa com uma versão rápida de montar e troca pela boa enquanto o código roda.
* **Cada rodada abre um navegador novo**, sem nada guardado do anterior, intercalado como nos outros testes.
* **A soma** do que cada regra devolveu tem de ser a do programa em Rust fora do navegador, e o tempo tem de crescer com as voltas. Se
  não, a regra sai como "anulada".

**O que não é igual:** a tabela de acentos, que no Rust vem de uma biblioteca, com formas do Unicode que o cadastro não usa, e no Blood é
nossa, só com as que usa; e quem reparte a memória, que é o de cada linguagem. As duas coisas pesam no tamanho.

**O que fica de fora:** o tempo de baixar e abrir o módulo, e o de passar o texto do JavaScript para ele.

## O relatório em PDF

O botão Relatório da lista gera um PDF com todos os contatos do filtro. Mede-se o cadastro inteiro, com 1 mil e com 50 mil contatos:

1. **Um relatório atrás do outro, uma pessoa:** tempo até o último byte do arquivo, processador por relatório, memória no pico e
   tamanho do arquivo. Por rodada, um de aquecimento e depois 5 segundos, com pelo menos 3 relatórios.
2. **Uma ficha, com um relatório saindo:** enquanto uma pessoa pede relatórios sem parar, outra abre a mesma ficha, com 50 ms entre uma e
   outra, também por 5 segundos e pelo menos 3 vezes.

**O que não é igual aqui:** a biblioteca. O servidor em Rust desenha a página direto com o [krilla](https://github.com/LaurenzV/krilla); o
de Blood monta HTML, e o [bloodpdf](https://github.com/ilyasakin/bloodpdf) lê o HTML e o CSS e faz a página. É menos trabalho no Rust para
a máquina e mais para quem escreve. Cada servidor usa o que lhe é natural, e o resultado compara os dois caminhos, não as linguagens.

Os dois desenham fora da linha de execução que atende os outros, mas quem abre a ficha ainda pode esperar o Blood ler os contatos do
relatório: ele tem uma conexão só com o banco.

**O que tem de ser igual:** a fonte, as medidas da folha e das colunas, e o texto. Antes de cronometrar, o medidor lê os dois arquivos, sem
contar a hora, o título das colunas e o número da página: as letras têm de ser as mesmas, e o número de cada nome e cada telefone têm de
vir na mesma ordem, o que põe cada nome na mesma linha e com o mesmo telefone. A ordem do texto dentro do arquivo pode mudar: tabela
comprida o bloodpdf grava por coluna, e a folha sai igual. A quantidade de páginas pode diferir em até 3%.
Durante a medida confere que cada arquivo veio inteiro, e no fim da rodada lê o último de novo.

## A abertura da janela

O cadastro abre de dois jeitos no Windows: a **janela nativa**, `mockcf-gpui.exe`, que desenha com o GPUI e lê o banco direto; e a **janela
web**, `mockcf.exe`, que sobe o servidor e abre a tela no Edge, sem abas nem barra de endereço. As duas são em Rust, com o mesmo núcleo e o
mesmo banco. Aqui não se compara Rust com Blood, e sim uma janela com a outra.

Com 1 mil e com 50 mil contatos no banco, mede-se:

1. **Janela na tela:** do pedido para abrir o programa até existir uma janela visível dele.
2. **Lista na tela:** do mesmo pedido até a janela mostrar o que vai continuar mostrando. O medidor fotografa a janela sem parar, até ela passar
   3 segundos sem mudar. Vale o instante da primeira foto igual à última, com folga de 0,5% dos pontos, desde que nenhuma depois dela
   seja diferente. A animação com que o Windows abre qualquer janela entra nos dois tempos.
3. **Processador:** tudo o que o programa gastou até 5 segundos depois de a lista aparecer, com os processos do navegador junto.
4. **Memória:** a privada em uso, no mesmo instante, também somando o navegador.

Cada programa abre uma vez antes, sem contar: a primeira abertura cria o perfil do navegador, e a pessoa só passa por ela uma vez. Essa
abertura também dá a foto de referência, depois de 6 segundos sem mudar, e alguém a olha antes de publicar. A rodada cuja última foto não
for igual a ela sai como "anulada".

**O que não é igual:** o tamanho da janela, que é o de cada uma, e o navegador, que é o do computador e vai anotado.

## A mesma lista, no GPUI e no Blood

A janela do cadastro em Blood não existe. Para comparar o desenho, há dois programas pequenos, só para isto: um em GPUI, `gpui/src/bin/lista.rs`,
e um no `ui` do Blood, `blood/lista`. Cada um abre uma janela de 1180 x 780 com os mesmos 50 mil contatos, lidos do mesmo arquivo de texto, nas cinco
colunas do cadastro, com as mesmas medidas, cores e letra. Não há banco nem rede. Os dois usam a lista virtual da sua biblioteca, que só monta as
linhas à vista.

1. **Abrir:** as mesmas quatro medidas da seção anterior.
2. **Parada:** processador e memória durante 5 segundos, com a lista aberta e ninguém mexendo.
3. **Rolando:** a lista desce 3.000 pontos por segundo, umas 70 linhas. A posição sai do relógio, e não da conta de quadros: quem atrasa
   dá um salto maior, e não anda menos. Depois de 1 segundo de aquecimento, 7 segundos de quadros: quantos por segundo, o tempo entre um e outro
   (p50, p95 e p99) e quantos em cada cem vieram no ritmo da tela, isto é, em até uma vez e meia o intervalo dela. Processador e memória,
   em 5 desses segundos.

Os quadros são contados por dentro, cada programa pelo seu relógio, e por isso há três provas, mais uma da placa de vídeo:

* com um atraso plantado de 50 ms em cada quadro, os dois têm de dizer pelo menos 50 ms entre um quadro e outro;
* no fim, cada um diz quanto desceu, e a conta tem de bater com o relógio, com folga de 2%;
* o medidor fotografa a janela enquanto ela rola, numa execução à parte, e as fotos têm de mudar;
* na mesma execução, ele pergunta ao Windows em que placa cada programa desenha. Num notebook com duas, o GPUI usa a da tela, e o Blood, a que
  gasta menos: se não for a mesma, a medida não começa, porque compararia placas. Quem quiser medir assim mesmo pede, e o resultado sai à
  parte, com isso escrito.

**O que não é igual:** o GPUI desenha com Direct3D 11, e o Blood, com Direct3D 12. O `ui` do Blood para Windows é experimental, segundo os
próprios autores. A memória da placa de vídeo não é medida.

Nenhum dos dois passa do ritmo da tela, porque esperam por ela: se ambos a acompanham, o empate em quadros por segundo diz só isso, e o que separa
um do outro é o processador.

## O computador das janelas

As máquinas do GitHub não têm placa de vídeo. Estes dois grupos são medidos num computador de verdade, com os outros programas fechados e
ninguém mexendo. Vão no relatório o modelo do processador, o da placa de vídeo, a tela e quantas vezes por segundo ela se renova. Os
programas saem do GitHub, do commit publicado, com o SHA-256 de cada um.

A janela precisa ficar na frente, porque o GPUI desenha menos quando não está. A rodada em que outra janela passar à frente por mais de 0,3 segundo não
vale, e se repete; quantas vezes isso aconteceu vai no dado bruto. É a única rodada que se repete: lenta não é motivo.

O resto é como nos outros testes: 10 rodadas de cada, intercaladas, e o GPUI contra uma cópia dele mesmo como prova de ruído.

## As janelas no Linux

Os dois grupos de janela se medem também no Linux, com as mesmas regras e as mesmas provas, e saem em tabela própria. O computador é outro,
e por isso **o número de um sistema não se compara com o do outro**: o que se compara é quem ganha em cada um, e por quanto.

O que muda:

* **A sessão é X11.** No Wayland, um programa não fotografa a janela do outro, e o GPUI desenha sem esperar pela tela. No X11, os dois esperam.
  Numa sessão Wayland, o medidor não começa.
* **Os dois desenham com Vulkan.** A diferença de Direct3D 11 contra 12, que existe no Windows, aqui não há.
* **A letra** é a DejaVu Sans nos dois. Sem ela, o programa em Blood não abre, e a medida para.
* **A placa de vídeo** sai do que o sistema conta de cada programa aberto. Se ninguém usou placa nenhuma, quem desenhou foi o processador, e a
  medida não vale. Nem toda placa conta quanto trabalha: se ficar dúvida sobre qual foi, o medidor para em vez de dizer um nome.
* **Processador:** o do programa e o de tudo o que ele abriu, contado de 10 em 10 milissegundos por processo.
* **Memória:** a anônima em uso (`RssAnon`), que é a mais próxima da privada do Windows: fica de fora o que é cópia de arquivo.
* **A foto** é a da janela sem a moldura, que no Linux é do sistema.
* **O navegador** da janela web é o primeiro que o mockcf achar, e vai anotado.

## Como se conta

* **p50, p95 e p99:** o tempo que metade, 95% e 99% dos pedidos não passou. O valor é o do pedido nessa posição, sem média entre dois.
  Rodada com menos de 20 pedidos não tem p95, e com menos de 100 não tem p99. Faltou numa rodada, o teste sai sem vencedor.
* **Rodadas:** 10 de cada, intercaladas: Rust, Blood e a cópia do Rust; na rodada seguinte, a ordem inversa. O número publicado é a
  mediana das 10, com a menor e a maior ao lado.
* **Todas as rodadas contam.** Nenhuma se descarta por ser lenta.
* **Resposta errada anula.** Antes de cronometrar, o medidor pede cada leitura aos dois servidores e compara as respostas campo a campo.
  Durante a medida, cada resposta tem de ser igual, byte a byte, à primeira do mesmo servidor; no uso
  misturado, em que outros gravam ao mesmo tempo, confere o que não muda: a página cheia, a ficha pedida, a posição na lista. No fim,
  relê do servidor o que ele disse que gravou. O que não bate sai como "anulado", com o motivo, e não como tempo, e leva junto a
  memória medida naquela carga.

## Quando há vencedor

As duas condições juntas:

1. a diferença entre as medianas passa de **10%**;
2. a metade central das rodadas de um (do 25º ao 75º percentil) não encosta na do outro.

Fora disso é **empate**, mesmo que um número seja menor.
Quando um dos dois deu zero, não existe "tantas vezes": a tabela diz "zero contra algum".

**Prova de ruído:** em cada execução, o servidor em Rust também é medido contra uma cópia dele mesmo. Se dali sair um vencedor, a
máquina estava instável, e nenhum resultado daquele teste vale.

## Onde

O número oficial sai do GitHub Actions, em Windows e em Linux, por um fluxo disparado à mão. Só as
[janelas](#o-computador-das-janelas) são medidas fora dele. São máquinas virtuais compartilhadas, e o
medidor roda na mesma máquina que o servidor: os tempos absolutos seriam melhores num computador dedicado. A comparação continua
válida porque os dois sofrem o mesmo, intercalados, e porque a prova de ruído barra a execução ruim.

Cada execução guarda:

* processador, memória, disco, sistema e número de núcleos;
* versão dos compiladores, commit e SHA-256 dos dois servidores e do medidor;
* o dado bruto de todas as rodadas, em JSON.

O relatório traz o link da execução e os arquivos brutos ficam no repositório.

## Quem confere o medidor

O medidor é nosso, e por isso passa por duas provas antes de valer:

* um servidor de mentira que demora 20 ms em cada resposta: o medidor tem de dizer 20 ms;
* um pedido curto e um comprido também são medidos com o [oha](https://github.com/hatoo/oha), ferramenta conhecida e de outra
  autoria. Se os dois diferirem em mais de 10%, e em mais de um décimo de milissegundo, o erro é do medidor até que se prove o
  contrário.

## Versões

Tudo na última versão publicada no dia do corte, que vai no relatório. O que não pôde subir, e por quê:

| o que | fica em | por quê |
|---|---|---|
| TypeScript | 5.9 | o gerador de tipos da API só aceita a linha 5 |
| sass-embedded | 1 | o Vite 8 só aceita a linha 1 |
| openapi-typescript | 7.13 | é a última; foi encerrado pelos autores |
| @types/node | 24 | acompanha o Node 24, que é o do CI |

Nenhum deles entra nos servidores: servem para montar a tela, que é a mesma nos dois.

Biblioteca do Rust ou da tela publicada há menos de 3 dias também espera: é a defesa contra pacote sequestrado, que costuma ser
retirado em horas. O relatório diz quais esperaram.

## Não concorda?

Abra uma issue com a sua execução ou com a mudança que você faria. Ajuste que melhore qualquer um dos lados, sem mudar o contrato, é
aceito e medido de novo.

## Mudanças nesta página

* **1º de janeiro de 2027, antes de medir o relatório em PDF:** entrou a seção dele. Os outros testes não mudaram.
* **1º de janeiro de 2027, ainda antes da medida oficial do PDF:** um ensaio mostrou que, no Blood, ninguém mais era atendido enquanto um
  relatório saía. Era defeito do nosso servidor, que não usava o que a biblioteca oferece, e foi corrigido. Como a mudança é na base do
  servidor, **todos os testes são medidos de novo**, e não só o do PDF.
* **1º de janeiro de 2027, antes de medir as regras no navegador:** entrou a seção delas.
* **1º de janeiro de 2027, defeito do medidor:** na conta de páginas das regras puras, o programa em Rust escondia do compilador o número
  que entrava, para a conta não ser pulada, e o de Blood, não. Isso custava de 20% a 30% só ao Rust. Nenhum dos dois esconde mais nada, e
  o grupo das regras puras é medido de novo. Os outros grupos não passam por ali.
* **1º de janeiro de 2027, antes de medir as janelas:** entraram as seções da abertura, da lista no GPUI e no Blood, e do computador em que
  elas são medidas.
* **1º de janeiro de 2027, antes de medir as janelas no Linux:** entrou a seção delas. As regras do Windows não mudaram.
