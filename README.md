# mockcf

[Português](README.pt-BR.md)

A small but complete contact manager, built as a **reference**: the same CRUD, under the same contract, rewritten in each
technology worth trying. The first implementation is in Rust, with a Quasar web interface. The second interface is a native window
in GPUI, with no server and no browser. The server also exists in [Blood](blood/LEIAME.md), serving the same web interface, and there
is an Android app in Flutter with the Rust core inside. The pure rules are also written in [Rattle](rattle/LEIAME.md), with proofs.

What each one has, how much it weighs and where it stops: [docs/COMPARATIVO.md](docs/COMPARATIVO.md). Which server answers
faster, Rust or Blood: [docs/BENCHMARK.md](docs/BENCHMARK.md).

> The programs, the code comments and every document except this page and the benchmark are in Portuguese.

The point is not what the program does (contacts, categories and settings), but what it **does not get wrong**: two clicks that
create a single record, two people on the same form without one erasing the other, a search that finds names with or without
accents, a "Last" button that really goes to the last record, and errors that show up on screen in plain words without leaking the
database.

![The contact list](docs/fotos/lista.png)

![A contact form, in the light theme](docs/fotos/ficha.png)

> All names, phone numbers and contact addresses are made up.

## Download

For 64-bit Windows 10 or 11, on the [releases](https://github.com/Admnwk/mockcf/releases) page: unzip the file into a folder of
yours and open `mockcf.exe`. Nothing is installed, and the database stays in the `dados` folder next to it. `mockcf-gpui.exe`, in the
same package, is the native window: it uses the same database, with no server and no browser.

The executables are not signed, so Windows may say it does not recognize the app: choose "More info" and then "Run anyway". `mockcf.exe`
also opens a console, which closes together with the window.

For 64-bit Linux there is a package from version 0.5.0 on, with the same two programs. It runs on Ubuntu 22.04, Debian 12 and newer
(glibc 2.35 or newer); the native window needs a graphics card with a Vulkan or OpenGL driver:

```
tar -xzf mockcf-v0.5.0-linux-x64.tar.gz
./mockcf-v0.5.0-linux-x64/mockcf
```

## Build

You need Rust 1.94 or newer, Node 22.12 or newer, and pnpm.

```
cd web
pnpm install
pnpm build
cd ..
cargo run --release -p mockcf
```

It opens a window of its own, without tabs or address bar, using the installed Edge, Chrome or Brave; on Linux, Chromium too. Closing
the window ends the program. If none of them is installed (Firefox cannot open this way), the program shows the address to open in the
browser. The database (SQLite) is created in the `dados` folder, with 45 sample contacts.

| option | what it does |
|---|---|
| `--sem-janela` | server only; open <http://127.0.0.1:8641/app/> in the browser |
| `--porta 9000` | another port; without it the port is 8641 and, if that is taken, the window uses the next one |
| `--dados FOLDER` | another folder for the database, the backups and the log |
| `--https` | TLS 1.3 with post-quantum hybrid key exchange (X25519MLKEM768) and its own certificate |

### Database backups and log

Once per day of use, the program saves a copy of the database in the `copias` folder, next to it, and keeps the 7 newest. Turning
this on or off and how many to keep are under Parâmetros (settings), "Cópia do banco"; the Resumo (summary) page shows the date of the
last one. Before changing the structure of the database, a new version also saves `mockcf-antes-da-versao-N.db`, which is never deleted
automatically.

If `mockcf.db` disappears and there are backups, the program does not start with a new database: it says the file is gone. To start
from scratch, move the `copias` folder away too.

A backup protects against a damaged file or a mistake, not against a lost disk: for that, keep a copy of the `dados` folder somewhere
else.

To restore a backup:

1. Close the program, and the GPUI window too if it uses the same folder.
2. Move `mockcf.db`, `mockcf.db-wal` and `mockcf.db-shm` out of the `dados` folder (the last two may not exist). Do not delete them
   before checking the backup.
3. Copy the chosen file from `copias` to `dados`, name it `mockcf.db`, and open the program.

On a phone nobody can reach that folder: when the database does not open, the app itself offers to go back to the newest backup,
showing its date, and keeps the damaged database next to the backups.

The log is in `dados/mockcf.log`. That is where to look up the number shown with a failure on screen ("nº ..."). It does not store any
contact data. The log of the GPUI window is `dados/janela.log`; when full, it is kept as `janela.1.log`.

### The GPUI window

For Windows and Linux. It is a separate program that uses the same rules without going through HTTP:

```
cd gpui
cargo run --release
```

The database is in the `dados` folder, next to the executable. In the ready-made package both programs are in the same folder and use the
same database. When you build them, each one is in its own folder: to share the database, pass the folder to both with `--dados`. For
example, inside `gpui`: `cargo run --release -- --dados ../target/release/dados`.

It has the menu, the list and the form; settings and summary are, for now, only in the web interface and the phone app. It can stay open
together with the server on the same folder: whoever saves over an older version is warned, in both interfaces. The first build takes
a while, because GPUI brings in hundreds of libraries. On Linux it needs `libxkbcommon-x11-dev`, `libfontconfig-dev` and `libxcb1-dev`
(the names on Ubuntu).

On Linux, logging out or shutting down does not wait: anything in the form that was not saved is lost. On Windows, the window holds it and
warns you.

![The list in the GPUI window](docs/fotos/gpui.png)

### The phone app

For 64-bit Android 7 or newer. The same core goes inside the app, with the database in the app's own folder: there is no server,
and it asks for no permission, not even internet access. It has every screen, with the menu in a drawer. You need Flutter 3.50, the
Android SDK, the `aarch64-linux-android` Rust target and `cargo-ndk`:

```
rustup target add aarch64-linux-android
cargo install cargo-ndk
cd app
flutter build apk --release --target-platform android-arm64
```

The core is built along with it. The package is signed with the debug key of the computer that built it: good for trying out, not for
publishing. Android only updates an app with another one signed by the same key; if it was built on another computer, Android asks you to
uninstall it first, and uninstalling deletes the database. To build on both, copy the `debug.keystore` file from one to the other.
Anything typed in a form and not saved is lost if Android closes the app in the background.

The journeys in `app/test` drive the screens with the real core, on the computer (`flutter test`) and on a device connected by cable
(`flutter test integration_test`).

![The list, the menu and the form on a phone](docs/fotos/celular.png)

The server only answers the computer it runs on (`127.0.0.1`) and **has no login**: it is a test bench, not a system to put on a
network. See [SECURITY.md](SECURITY.md).

## How it is organized

| folder | what it has |
|---|---|
| `contrato/` | what every implementation must meet: the OpenAPI file, the cases in JSON and the pure rules |
| `crates/core` | the rules and the database, with no HTTP |
| `crates/server` | the API at `/api/v1`, the web interface embedded at `/app`, and the window |
| `crates/contrato` | the program that runs the cases against any implementation |
| `web/` | the web interface, in Vue and Quasar |
| `fontes/` | the font of the PDF report, the same one in both servers |
| `gpui/` | the native window, in GPUI, in a separate workspace |
| `app/` | the phone app, in Flutter; `app/ponte` connects it to `crates/core` |
| `blood/` | the server in Blood, a pre-alpha language |
| `rattle/` | the pure rules in Rattle, with proofs; Linux only |

None of the interfaces knows the record types: they all build the list and the form from the dictionary (on the web,
`GET /api/v1/dicionario`). A new field in the dictionary shows up without writing any screen code.

## Write your own implementation

Write a server, in any language, that answers `/api/v1` as described in [contrato/LEIAME.md](contrato/LEIAME.md). Then, with a new
database:

```
cargo run -p mockcf-contrato -- http://127.0.0.1:PORT
```

If everything passes, the web interface works with it.

## License

[MPL-2.0](LICENSE). Third-party notices are in [NOTICE](NOTICE); the packages have the license of each library in
`TERCEIROS.txt`.
