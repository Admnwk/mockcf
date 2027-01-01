// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(any(windows, target_os = "linux"))]
fn main() -> ExitCode {
    if programa::rodar() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() -> ExitCode {
    eprintln!("mockcf-gpui: esta janela so' existe para Windows e Linux.");
    ExitCode::FAILURE
}

#[cfg(any(windows, target_os = "linux"))]
mod programa {
    use std::ffi::OsString;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::panic::PanicHookInfo;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, OnceLock};

    use mockcf_gpui::servicos::{Falha, Servicos};
    use mockcf_gpui::telas;
    use tracing_subscriber::Layer as _;
    use tracing_subscriber::filter::Targets;
    use tracing_subscriber::fmt::time::ChronoLocal;
    use tracing_subscriber::layer::SubscriberExt as _;
    use tracing_subscriber::util::SubscriberInitExt as _;

    /// Acima disto o registro vira `janela.1.log`, e comeca outro.
    const REGISTRO_MAXIMO: u64 = 1024 * 1024;

    /// A pasta pedida em `--dados`, ou `dados` ao lado do programa.
    fn pasta_dos_dados(mut args: impl Iterator<Item = OsString>) -> Result<PathBuf, Falha> {
        match (args.next(), args.next(), args.next()) {
            (None, _, _) => {
                let exe = std::env::current_exe().map_err(Falha::interna)?;
                let pasta = exe
                    .parent()
                    .ok_or_else(|| Falha::interna("o programa nao tem pasta"))?;
                Ok(pasta.join("dados"))
            }
            // sem nome, a pasta seria a atual, e o banco nasceria la' sem ninguem saber
            (Some(a), Some(pasta), None) if a == "--dados" && !pasta.is_empty() => Ok(pasta.into()),
            _ => Err(Falha::uso()),
        }
    }

    /// O cheio fica guardado ate' o proximo encher: quem reabre a janela depois de uma falha ainda acha o motivo.
    /// O erro que vem junto e' o de nao virar o cheio: so' se anota depois de o registro estar ligado.
    fn registro(pasta: &Path, maximo: u64) -> io::Result<(File, Option<io::Error>)> {
        let arquivo = pasta.join("janela.log");
        let cheio = std::fs::metadata(&arquivo).is_ok_and(|m| m.len() > maximo);
        // se outro programa segura o arquivo, segue no mesmo, e a proxima abertura tenta de novo
        let nao_virou = cheio
            .then(|| std::fs::rename(&arquivo, pasta.join("janela.1.log")).err())
            .flatten();
        let aberto = OpenOptions::new().create(true).append(true).open(arquivo)?;
        Ok((aberto, nao_virou))
    }

    /// Onde o programa parou. O texto que o panico montou na hora pode levar o que estava na tela, e fica de fora; o que ja'
    /// vem escrito no fonte, nao.
    fn onde_parou(p: &PanicHookInfo<'_>) -> String {
        let onde = p
            .location()
            .map_or_else(|| "lugar desconhecido".to_owned(), ToString::to_string);
        let dito = p.payload().downcast_ref::<&str>().copied();
        format!("panico em {onde}: {}", dito.unwrap_or("(sem o texto)"))
    }

    /// Sem console, o panico fecharia a janela sem deixar rastro.
    fn anotar_panico() {
        let antes = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |p| {
            tracing::error!("{}", onde_parou(p));
            antes(p);
        }));
    }

    /// O `janela.log`, depois que a pasta de dados e' conhecida.
    static REGISTRO: OnceLock<File> = OnceLock::new();

    /// Anota no `janela.log`; antes dele, ou sem ele, na saida de erro.
    fn anotar() {
        let filtro = Targets::new()
            .with_default(tracing::Level::ERROR)
            .with_target("mockcf_gpui", tracing::Level::INFO)
            .with_target("mockcf_core", tracing::Level::WARN);
        let saida = tracing_subscriber::fmt::layer()
            .with_writer(|| -> Box<dyn io::Write> {
                match REGISTRO.get() {
                    Some(a) => Box::new(a),
                    None => Box::new(io::stderr()),
                }
            })
            // a hora deste computador, com o fuso escrito
            .with_timer(ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f %:z".to_owned()))
            .with_ansi(false);
        tracing_subscriber::registry()
            .with(saida.with_filter(filtro))
            .init();
    }

    /// Sem console para escrever, o que impede de comecar tambem se le numa janela.
    fn so_o_recado(f: Falha, com_registro: bool) -> bool {
        tracing::error!("nao comecei: {}", f.mensagem);
        let _abriu = telas::executar(PathBuf::from("dados"), com_registro, async { Err(f) });
        false
    }

    /// `false`: o programa nao chegou a funcionar.
    pub(super) fn rodar() -> bool {
        anotar();
        anotar_panico();
        let pasta = match pasta_dos_dados(std::env::args_os().skip(1)) {
            Ok(p) => p,
            Err(f) => return so_o_recado(f, false),
        };
        // se a pasta nao der para criar, o banco tambem nao abre, e a janela diz
        let sem_pasta = std::fs::create_dir_all(&pasta).err();
        // sem registro o programa segue; se algo falhar, a janela diz que o motivo nao foi anotado
        let com_registro = match registro(&pasta, REGISTRO_MAXIMO) {
            Ok((a, nao_virou)) => {
                let ligou = REGISTRO.set(a).is_ok();
                if let Some(e) = nao_virou {
                    tracing::warn!("nao virei o janela.log: {e}");
                }
                ligou
            }
            Err(e) => {
                tracing::error!("nao abri o janela.log: {e}");
                false
            }
        };
        tracing::info!("mockcf-gpui {} abriu", env!("CARGO_PKG_VERSION"));
        if let Some(e) = sem_pasta {
            tracing::error!("nao criei a pasta de dados: {e}");
        }
        let tokio = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build();
        let tokio = match tokio {
            Ok(t) => t,
            Err(e) => return so_o_recado(Falha::interna(e), com_registro),
        };
        let aberto: Arc<OnceLock<Servicos>> = Arc::default();
        let (banco, guarda) = (pasta.join("mockcf.db"), aberto.clone());
        let abertura = tokio.spawn(async move {
            let servicos = Servicos::abrir(&banco).await?;
            Ok::<_, Falha>(guarda.get_or_init(|| servicos).clone())
        });
        let abriu = telas::executar(pasta, com_registro, async move {
            match abertura.await {
                Ok(r) => r,
                Err(e) => Err(Falha::interna(e)),
            }
        });
        // junta o `-wal` ao arquivo principal: o banco fica num arquivo so' depois de fechar
        if let Some(s) = aberto.get() {
            tokio.block_on(s.fechar());
        }
        abriu && aberto.get().is_some()
    }

    #[cfg(test)]
    #[allow(clippy::panic, clippy::unwrap_used)]
    mod testes {
        use std::io::Write as _;
        use std::sync::Mutex;

        use super::*;

        fn com(args: &[&str]) -> Result<PathBuf, Falha> {
            pasta_dos_dados(args.iter().map(OsString::from))
        }

        #[test]
        fn o_registro_cheio_fica_guardado() {
            let pasta = tempfile::tempdir().unwrap();
            let ler = |nome: &str| std::fs::read_to_string(pasta.path().join(nome)).ok();
            for linha in ["primeira 1\n", "segunda 22\n", "terceira\n"] {
                let (mut a, nao_virou) = registro(pasta.path(), 10).unwrap();
                assert!(nao_virou.is_none());
                a.write_all(linha.as_bytes()).unwrap();
            }
            assert_eq!(ler("janela.log").as_deref(), Some("terceira\n"));
            assert_eq!(ler("janela.1.log").as_deref(), Some("segunda 22\n"));
            // cabendo, continua no mesmo
            let (mut a, _) = registro(pasta.path(), 10).unwrap();
            a.write_all(b"quarta\n").unwrap();
            drop(a);
            assert_eq!(ler("janela.log").as_deref(), Some("terceira\nquarta\n"));
            // sem poder virar, segue no mesmo e diz por que
            std::fs::remove_file(pasta.path().join("janela.1.log")).unwrap();
            std::fs::create_dir(pasta.path().join("janela.1.log")).unwrap();
            let (_, nao_virou) = registro(pasta.path(), 10).unwrap();
            assert!(nao_virou.is_some());
            assert_eq!(ler("janela.log").as_deref(), Some("terceira\nquarta\n"));
        }

        #[test]
        fn o_panico_diz_onde_e_nao_leva_dado() {
            static DITO: Mutex<Vec<String>> = Mutex::new(Vec::new());
            let antes = std::panic::take_hook();
            std::panic::set_hook(Box::new(|p| DITO.lock().unwrap().push(onde_parou(p))));
            let nome = String::from("Abel");
            std::panic::catch_unwind(|| panic!("do fonte")).unwrap_err();
            std::panic::catch_unwind(move || panic!("com {nome}")).unwrap_err();
            std::panic::set_hook(antes);
            let dito = DITO.lock().unwrap();
            assert!(
                dito[0].contains("main.rs:") && dito[0].ends_with(": do fonte"),
                "{dito:?}"
            );
            assert!(
                dito[1].contains("main.rs:") && !dito[1].contains("Abel"),
                "{dito:?}"
            );
        }

        #[test]
        fn a_pasta_vem_do_argumento_ou_do_lado_do_programa() {
            assert_eq!(com(&["--dados", "x y"]), Ok(PathBuf::from("x y")));
            assert!(com(&[]).is_ok_and(|p| p.is_absolute() && p.ends_with("dados")));
            for errado in [
                &["--xyz"][..],
                &["--dados"],
                &["--dados", ""],
                &["--dados", "a", "b"],
                &["a", "b"],
            ] {
                assert_eq!(com(errado), Err(Falha::uso()), "{errado:?}");
            }
        }
    }
}
