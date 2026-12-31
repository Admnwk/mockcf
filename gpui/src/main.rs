// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    if programa::rodar() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("mockcf-gpui: esta janela so' existe para Windows.");
    ExitCode::FAILURE
}

#[cfg(windows)]
mod programa {
    use std::ffi::OsString;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, OnceLock};

    use mockcf_gpui::servicos::{Falha, Servicos};
    use mockcf_gpui::telas;
    use tracing_subscriber::Layer as _;
    use tracing_subscriber::filter::Targets;
    use tracing_subscriber::fmt::time::ChronoLocal;
    use tracing_subscriber::layer::SubscriberExt as _;
    use tracing_subscriber::util::SubscriberInitExt as _;

    /// Acima disto o registro recomeca.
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

    fn registro(pasta: &Path) -> io::Result<File> {
        let arquivo = pasta.join("janela.log");
        let recomeca = std::fs::metadata(&arquivo).is_ok_and(|m| m.len() > REGISTRO_MAXIMO);
        if recomeca {
            File::create(&arquivo)?;
        }
        OpenOptions::new().create(true).append(true).open(arquivo)
    }

    /// O `janela.log`, depois que a pasta de dados e' conhecida.
    static REGISTRO: OnceLock<File> = OnceLock::new();

    /// Anota no `janela.log`; antes dele, ou sem ele, na saida de erro.
    fn anotar() {
        let filtro = Targets::new()
            .with_default(tracing::Level::ERROR)
            .with_target("mockcf_gpui", tracing::Level::WARN)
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
        let pasta = match pasta_dos_dados(std::env::args_os().skip(1)) {
            Ok(p) => p,
            Err(f) => return so_o_recado(f, false),
        };
        // se a pasta nao der para criar, o banco tambem nao abre, e a janela diz
        let sem_pasta = std::fs::create_dir_all(&pasta).err();
        // sem registro o programa segue; se algo falhar, a janela diz que o motivo nao foi anotado
        let com_registro = match registro(&pasta) {
            Ok(a) => REGISTRO.set(a).is_ok(),
            Err(e) => {
                tracing::error!("nao abri o janela.log: {e}");
                false
            }
        };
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
    mod testes {
        use super::*;

        fn com(args: &[&str]) -> Result<PathBuf, Falha> {
            pasta_dos_dados(args.iter().map(OsString::from))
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
