# O mesmo cadastro em cada tecnologia

O que cada implementação do mockcf entrega, quanto pesa e onde para. Números da versão 0.4.0, de 1º de janeiro de 2027; como
cada um foi medido está no fim. A velocidade dos dois servidores, Rust e Blood, está em [BENCHMARK.md](BENCHMARK.md).

## O que cada uma tem

| | Rust com tela web | Janela em GPUI | Blood | Celular em Flutter | Rattle |
|---|---|---|---|---|---|
| O que é | servidor, com a tela dentro | programa com janela nativa | servidor, com a tela numa pasta ao lado | aplicativo | só as regras puras, com prova |
| Onde roda | Windows; o CI também testa no Linux | Windows | Windows e Linux | Android 7 ou mais novo, 64 bits | Linux de 64 bits |
| Contatos e categorias | sim | sim | sim | sim | não |
| Parâmetros e resumo | sim | não | sim | sim | não |
| Relatório em PDF (**) | sim | não | sim | não | não |
| Abre janela própria | sim, pelo navegador instalado | sim | não | sim | não |
| HTTPS | sim, opcional | não usa rede | não | não usa rede | não usa rede |
| De quem são as regras | `crates/core` | `crates/core` | escritas de novo | `crates/core` | escritas de novo |
| Como se confere | 11 cenários por HTTP | testes que clicam na janela | os mesmos 11 cenários | testes que tocam a tela | prova, mais os casos das regras puras |
| Estado da tecnologia | estável | nova, muda com frequência | pré-alfa | estável | prévia de pesquisa, sem manutenção |

(**) Já no código, ainda fora da versão publicada. Com ele o contrato passa a ter 12 cenários. Os tamanhos e a memória abaixo são da
0.4.0, sem o relatório.

## Quanto pesa

| | Rust com tela web | Janela em GPUI | Blood | Celular em Flutter |
|---|---|---|---|---|
| Tamanho | 12,8 MB, tela incluída | 32,6 MB | 6,7 MB, mais 0,6 MB da tela | APK de 22,4 MB |
| Memória, recém-aberto | 2 MB | 22 MB | 2 MB | não medida |
| Memória, depois dos 11 cenários | 3,5 MB | não se aplica | 3,5 MB | não medida |
| Memória reservada, recém-aberto | 5 MB | 111 MB | 11 MB | não medida |
| Compilar a versão final | 3 min 17 s | 6 min 54 s | 1 min 13 s (*) | 3 min 29 s |
| Pacotes na trava de versões | 292 | 875 | 8, todos da própria linguagem | 199 na parte em Rust |
| Linhas próprias | 4.450, mais 3.980 da tela | 4.900 | 1.860 | 3.360 em Dart e 615 na ponte |

(*) Logo depois dos testes, que já tinham compilado uma parte. Testes, lint e compilação juntos levaram 2 min 50 s.

No Rattle, o que custa é a prova: 24 s para as regras daqui, depois de quase 9 minutos provando a biblioteca da linguagem, o
que só se repete quando ela muda. Conferir que a prova recusa os defeitos plantados leva mais 2 minutos.

## O que os números dizem

* **A tela web pede pouco do programa e muito do navegador.** O servidor fica em 2 a 3 MB, mas a janela que ele abre é um Edge
  inteiro: perto de 210 MB, em 16 a 18 processos. A janela em GPUI mostra a lista com 22 MB, num processo só.
* **Na memória, Rust e Blood empatam.** O que o Blood reserva a mais não estava em uso.
* **O Blood tem menos código, mas também faz menos.** Não abre janela, não fala HTTPS e não guarda registro em arquivo. As 1.860
  linhas não contam os testes nem as tabelas de acentos; as do Rust contam os testes que ficam dentro dos próprios arquivos.
* **O GPUI cobra na compilação:** três vezes os pacotes do servidor e o dobro do tempo.
* **No celular, o núcleo em Rust é a parte menor:** 4,6 MB dentro do pacote. O resto é, quase todo, o Flutter.

## Onde cada uma para

* **Rust com tela web:** precisa do Edge, do Chrome ou do Brave para ter janela; sem nenhum deles, usa-se pelo endereço, em outro
  navegador.
* **GPUI:** faltam parâmetros, resumo e relatório.
* **Blood:** um programa por vez no banco, no Windows, e um defeito em tempo de execução encerra o servidor. A lista completa
  está em [blood/LEIAME.md](../blood/LEIAME.md).
* **Flutter:** falta o relatório, e o pacote sai com chave de depuração, que não serve para publicar. O que não foi salvo se perde se o Android
  encerrar o aplicativo.
* **Rattle:** não há servidor, banco nem tela, e a prova vale o que vale o verificador. O que fica de fora está em
  [rattle/LEIAME.md](../rattle/LEIAME.md).

## Como foi medido

* **Tamanho:** os executáveis do pacote publicado. O do Blood foi compilado à parte, com o build completo, e a tela é a mesma que
  vai dentro do programa em Rust. MB aqui é 1.048.576 bytes, menos o do APK, que é o que o Flutter escreve.
* **Memória:** Windows 11, 32 GB, três voltas com banco novo de 45 contatos, 10 segundos depois de abrir. É a memória privada em uso,
  a que o Gerenciador de Tarefas mostra, só do programa; a reservada inclui o console. As voltas diferiram em menos de 5% e, na
  janela do Edge, que soma todos os processos, foi de 207 a 215 MB. A memória da placa de vídeo não entra, e a GPUI e o
  navegador usam.
* **Tempo de compilar:** as máquinas gratuitas do GitHub Actions, uma vez cada. Windows, menos o APK e o Rattle, que são Linux. O
  de Rust e o de GPUI são do zero, e o de Rust inclui o programa que confere o contrato; o do APK teve cache de uma parte, mas sem
  cache deu quase o mesmo. Serve para ter ideia do tamanho, não
  para comparar segundos.
* **Linhas:** com comentários e linhas em branco, sem código gerado. **Pacotes:** os do `Cargo.lock`, ou do `package.lock` no Blood,
  sem os da tela web.
* **O celular** não foi medido num aparelho.
