# mockcf

[English](README.md)

Um cadastro pequeno e completo, feito para servir de **referência**: o mesmo CRUD, com o mesmo contrato, reescrito em
cada tecnologia que se queira experimentar. A primeira implementação é em Rust, com a tela em Quasar; a segunda tela é uma
janela nativa em GPUI, sem servidor nem navegador; o servidor existe também em [Blood](blood/LEIAME.md), com a mesma tela; e
há um aplicativo para Android, em Flutter, com o núcleo em Rust dentro. As regras puras estão também em
[Rattle](rattle/LEIAME.md), com prova.

O que cada uma tem, quanto pesa e onde para: [docs/COMPARATIVO.md](docs/COMPARATIVO.md). Qual servidor responde mais rápido, Rust ou
Blood: [docs/BENCHMARK.pt-BR.md](docs/BENCHMARK.pt-BR.md).

A ideia não é o que o programa faz (contatos, categorias e parâmetros), e sim o que ele **não erra**: dois cliques que
criam um registro só, duas pessoas na mesma ficha sem uma apagar a outra, busca que acha com e sem acento, "Último" que
vai mesmo ao último, erro que aparece na tela em português e não vaza o banco.

![A lista de contatos](docs/fotos/lista.png)

![A ficha de um contato, no tema claro](docs/fotos/ficha.png)

> Todos os nomes, telefones e endereços de contato são inventados.

## Baixar pronto

Para Windows 10 ou 11 de 64 bits, na página de [versões](https://github.com/Admnwk/mockcf/releases): descompacte o
arquivo numa pasta sua e abra o `mockcf.exe`. Não instala nada, e o banco fica na pasta `dados`, ao lado dele. O
`mockcf-gpui.exe`, no mesmo pacote, é a janela nativa: usa o mesmo banco, sem servidor e sem navegador.

Os executáveis não são assinados, e o Windows pode avisar que não conhece o programa: "Mais informações" e "Executar assim
mesmo". Junto com a tela do `mockcf.exe` abre um console, que se fecha com ela.

Para Linux de 64 bits há pacote a partir da versão 0.5.0, com os mesmos dois programas. Serve do Ubuntu 22.04 e do Debian 12 em diante
(glibc 2.35 ou mais nova); a janela nativa precisa de uma placa de vídeo com driver Vulkan ou OpenGL:

```
tar -xzf mockcf-v0.5.0-linux-x64.tar.gz
./mockcf-v0.5.0-linux-x64/mockcf
```

## Compilar

Precisa do Rust 1.94 ou mais novo, do Node 22.12 ou mais novo e do pnpm.

```
cd web
pnpm install
pnpm build
cd ..
cargo run --release -p mockcf
```

Abre uma janela própria, sem abas nem barra de endereço, usando o Edge, o Chrome ou o Brave instalado; no Linux, também o Chromium. Fechar a
janela encerra o programa. Sem nenhum deles (o Firefox não abre assim), o programa mostra o endereço para abrir no navegador. O banco
(SQLite) nasce na pasta `dados`, com 45 contatos de exemplo.

| opção | para quê |
|---|---|
| `--sem-janela` | só o servidor; abra <http://127.0.0.1:8641/app/> no navegador |
| `--porta 9000` | outra porta; sem a opção é a 8641 e, se estiver ocupada, a janela usa a seguinte |
| `--dados PASTA` | outra pasta para o banco, as cópias e o registro |
| `--https` | TLS 1.3 com troca de chaves híbrida pós-quântica (X25519MLKEM768) e certificado próprio |

### Cópias do banco e registro

Uma vez por dia de uso, o programa guarda uma cópia do banco na pasta `copias`, ao lado dele, e fica com as 7 mais novas.
Ligar, desligar e quantas guardar estão em Parâmetros, "Cópia do banco"; o Resumo mostra o dia da última. Antes de mudar a
estrutura do banco, uma versão nova guarda também `mockcf-antes-da-versao-N.db`, que não se apaga sozinha.

Se o `mockcf.db` sumir e houver cópias, o programa não abre com um banco novo: diz que o arquivo sumiu. Para começar do
zero, tire também a pasta `copias`.

A cópia protege de arquivo estragado e de engano, não de disco perdido: para isso, leve a pasta `dados` para outro lugar.

Para voltar uma cópia:

1. Feche o programa, e também a janela em GPUI, se ela usa a mesma pasta.
2. Na pasta `dados`, tire de lá o `mockcf.db`, o `mockcf.db-wal` e o `mockcf.db-shm` (os dois últimos podem não existir). Não
   os apague antes de conferir a cópia.
3. Copie o arquivo escolhido de `copias` para `dados`, com o nome `mockcf.db`, e abra o programa.

No celular ninguém alcança essa pasta: quando o banco não abre, o próprio aplicativo oferece "Voltar à cópia mais nova", com a
data dela, e guarda o banco estragado junto das cópias.

O registro fica em `dados/mockcf.log`. É lá que se acha o número que acompanha uma falha na tela ("nº ..."). Ele não guarda
nenhum dado do cadastro. O da janela em GPUI é o `dados/janela.log`; o cheio fica guardado como `janela.1.log`.

### A janela em GPUI

Para Windows e Linux. É um programa à parte, que usa as mesmas regras sem passar por HTTP:

```
cd gpui
cargo run --release
```

O banco fica na pasta `dados`, ao lado do executável. No pacote pronto, os dois programas estão na mesma pasta e usam o mesmo
banco. Compilados, cada um fica na sua: para usarem o mesmo, diga a pasta aos dois, com `--dados`. Por exemplo, dentro de
`gpui`: `cargo run --release -- --dados ../target/release/dados`.

Tem o menu, a lista e a ficha; parâmetros e resumo, por enquanto, só na tela web e no celular. Pode ficar aberta
junto com o servidor na mesma pasta: quem salva por cima de uma versão antiga é avisado, nas duas telas. A primeira
compilação demora, porque o GPUI traz centenas de bibliotecas. No Linux, ela pede `libxkbcommon-x11-dev`, `libfontconfig-dev` e
`libxcb1-dev` (os nomes no Ubuntu).

No Linux, sair da sessão ou desligar não espera: o que estiver na ficha sem salvar se perde. No Windows, a janela segura e avisa.

![A lista na janela em GPUI](docs/fotos/gpui.png)

### O aplicativo de celular

Para Android 7 ou mais novo, de 64 bits. O mesmo núcleo vai dentro do aplicativo, com o banco na pasta dele: não há servidor,
e ele não pede nenhuma permissão, nem a de internet. Tem todas as telas, com o menu numa gaveta. Precisa do Flutter 3.50, do
SDK do Android, do alvo `aarch64-linux-android` do Rust e do `cargo-ndk`:

```
rustup target add aarch64-linux-android
cargo install cargo-ndk
cd app
flutter build apk --release --target-platform android-arm64
```

O núcleo compila junto. O pacote sai com a chave de depuração do computador que o montou: serve para experimentar, não para
publicar. O Android só atualiza um aplicativo com outro da mesma chave; montado em outro computador, ele pede para desinstalar
antes, e desinstalar apaga o banco. Para montar nos dois, leve o arquivo `debug.keystore` de um para o outro. O que se digita
numa ficha e não se salva se perde se o Android encerrar o aplicativo em segundo plano.

As jornadas de `app/test` tocam a tela com o núcleo de verdade, no computador (`flutter test`) e no aparelho ligado no cabo
(`flutter test integration_test`).

![A lista, o menu e a ficha no celular](docs/fotos/celular.png)

O servidor só atende o próprio computador (`127.0.0.1`) e **não tem login**: é uma bancada, não um sistema para pôr na
rede. Veja [SECURITY.md](SECURITY.md).

## Como está dividido

| pasta | o que tem |
|---|---|
| `contrato/` | o que toda implementação cumpre: o OpenAPI, os casos em JSON e as regras puras |
| `crates/core` | as regras e o banco, sem nada de HTTP |
| `crates/server` | a API em `/api/v1`, a tela embutida em `/app` e a janela |
| `crates/contrato` | o programa que roda os casos contra qualquer implementação |
| `web/` | a tela, em Vue e Quasar |
| `fontes/` | a fonte do relatório em PDF, a mesma nos dois servidores |
| `gpui/` | a janela nativa, em GPUI, num workspace separado |
| `app/` | o aplicativo de celular, em Flutter; `app/ponte` o liga ao `crates/core` |
| `blood/` | o servidor em Blood, uma linguagem pré-alfa |
| `rattle/` | as regras puras em Rattle, com prova; só no Linux |

Nenhuma das telas conhece os cadastros: todas montam a lista e a ficha a partir do dicionário (na web, `GET /api/v1/dicionario`). Campo novo no dicionário
aparece sem escrever tela.

## Escrever a sua implementação

Faça um servidor, em qualquer linguagem, que atenda `/api/v1` como descrito em
[contrato/LEIAME.md](contrato/LEIAME.md). Depois, com um banco novo:

```
cargo run -p mockcf-contrato -- http://127.0.0.1:PORTA
```

Passou em tudo, a tela funciona com ela.

## Licença

[MPL-2.0](LICENSE). Avisos de terceiros em [NOTICE](NOTICE); os pacotes levam em `TERCEIROS.txt` a licença de cada biblioteca.
