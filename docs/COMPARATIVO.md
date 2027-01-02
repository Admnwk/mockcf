# O mesmo cadastro em cada tecnologia

O que cada implementação do mockcf entrega, quanto pesa e onde para. Números da versão 0.5.0, de 2 de janeiro de 2027, menos os
que trazem outra versão; como cada um foi medido está no fim. A velocidade dos dois servidores, Rust e Blood, está em
[BENCHMARK.pt-BR.md](BENCHMARK.pt-BR.md).

## O que cada uma tem

| | Rust com tela web | Janela em GPUI | Blood | Celular em Flutter | Rattle |
|---|---|---|---|---|---|
| O que é | servidor, com a tela dentro | programa com janela nativa | servidor, com a tela numa pasta ao lado | aplicativo | só as regras puras, com prova |
| Onde roda | Windows e Linux | Windows e Linux | Windows e Linux | Android 7 ou mais novo, 64 bits | Linux de 64 bits |
| Contatos e categorias | sim | sim | sim | sim | não |
| Parâmetros e resumo | sim | não | sim | sim | não |
| Relatório em PDF | sim | não | sim | não | não |
| Abre janela própria | sim, pelo navegador instalado | sim | não | sim | não |
| HTTPS | sim, opcional | não usa rede | não | não usa rede | não usa rede |
| De quem são as regras | `crates/core` | `crates/core` | escritas de novo | `crates/core` | escritas de novo |
| Como se confere | 12 cenários por HTTP | testes que clicam na janela | os mesmos 12 cenários | testes que tocam a tela | prova, mais os casos das regras puras |
| Estado da tecnologia | estável | nova, muda com frequência | pré-alfa | estável | prévia de pesquisa, sem manutenção |

## Quanto pesa

| | Rust com tela web | Janela em GPUI | Blood | Celular em Flutter |
|---|---|---|---|---|
| Tamanho | 15,8 MB, tela incluída | 32,6 MB | 9,6 MB, mais 0,9 MB da tela e da fonte do PDF | APK de 22,4 MB |
| Memória, recém-aberto | 2 MB | 22 MB (**) | 3 MB | não medida |
| Memória, depois dos 12 cenários | 4 MB | não se aplica | 5,6 MB | não medida |
| Memória reservada, recém-aberto | 5 MB | 111 MB (**) | 16 MB | não medida |
| Compilar a versão final | 5 min 28 s | 8 min 59 s | 1 min 4 s (*) | 4 min 56 s |
| Pacotes na trava de versões | 338 | 887 | 9, todos da própria linguagem | 199 na parte em Rust |
| Linhas próprias | 5.370, mais 3.010 da tela | 4.940 | 2.120 | 3.360 em Dart e 615 na ponte |

(*) Logo depois dos testes, que já tinham compilado uma parte. Testes, lint e compilação juntos levaram 2 min 24 s.

(**) Medida na 0.4.0, e não repetida: de lá para cá, a janela quase não mudou no Windows.

No Rattle, o que custa é a prova: 25 s para as regras daqui, depois de mais de 9 minutos provando a biblioteca da linguagem, o
que só se repete quando ela muda. Conferir que a prova recusa os defeitos plantados leva mais 2 minutos.

## O que os números dizem

* **A tela web pede pouco do programa e muito do navegador.** O servidor fica em 2 a 4 MB, mas a janela que ele abre é um Edge
  inteiro: perto de 210 MB, em 16 a 18 processos, medidos na 0.4.0. A janela em GPUI mostra a lista com 22 MB, num processo só.
* **Na memória, Rust e Blood já não empatam.** O Blood abre com 1 MB a mais e, depois dos cenários, fica com 5,6 MB contra 4. Na 0.4.0
  eram iguais; de lá para cá entrou o relatório em PDF, e o Blood passou da 0.0.26 para a 0.0.30. Não medimos quanto é de cada um.
* **O Blood tem menos código, mas também faz menos.** Não abre janela, não fala HTTPS e não guarda registro em arquivo. As 2.120
  linhas não contam os testes nem as tabelas de acentos; as do Rust contam os testes que ficam dentro dos próprios arquivos.
* **O GPUI cobra na compilação:** 2,6 vezes os pacotes do servidor e 1,6 vez o tempo.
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

* **Tamanho:** os executáveis do pacote do Windows; os do Linux têm 16,0 MB e, a janela, 46,3. O do Blood foi compilado à
  parte, com o build completo, e a tela é a mesma que vai dentro do programa em Rust. MB aqui é 1.048.576 bytes, menos o do APK, que é o que o Flutter escreve.
* **Memória:** Windows 11, 32 GB, três voltas com banco novo de 45 contatos, 10 segundos depois de abrir. É a memória privada em uso,
  a que o Gerenciador de Tarefas mostra, só do programa; a reservada inclui o console. As voltas diferiram em menos de 10% e, na
  janela do Edge, que soma todos os processos, foi de 207 a 215 MB. A memória da placa de vídeo não entra, e a GPUI e o
  navegador usam.
* **Tempo de compilar:** as máquinas gratuitas do GitHub Actions, uma vez cada. Windows, menos o APK e o Rattle, que são Linux. O
  de Rust e o de GPUI são do zero, e o de Rust inclui o programa que confere o contrato; o do APK teve cache de uma parte, mas sem
  cache deu quase o mesmo. Serve para ter ideia do tamanho, não
  para comparar segundos: no mesmo dia, a mesma compilação do servidor levou 3 min 36 s noutra máquina.
* **Linhas:** com comentários e linhas em branco, sem código gerado. A 0.4.0 saiu aqui com 3.980 linhas de tela, mas 1.210 delas eram
  geradas a partir do contrato: com a conta certa, eram 2.960, e agora são 3.010. **Pacotes:** os do `Cargo.lock`, ou do
  `package.lock` no Blood, sem os da tela web.
* **O celular** não foi medido num aparelho.
