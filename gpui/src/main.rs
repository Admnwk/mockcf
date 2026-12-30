// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    match programa::rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mockcf-gpui: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("mockcf-gpui: esta janela so' existe para Windows.");
    ExitCode::FAILURE
}

#[cfg(windows)]
mod programa {
    use std::error::Error;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, OnceLock};

    use mockcf_gpui::servicos::{Falha, Servicos};
    use mockcf_gpui::telas;
    use tracing_subscriber::Layer as _;
    use tracing_subscriber::filter::Targets;
    use tracing_subscriber::layer::SubscriberExt as _;
    use tracing_subscriber::util::SubscriberInitExt as _;

    /// Acima disto o registro recomeca.
    const REGISTRO_MAXIMO: u64 = 1024 * 1024;

    fn pasta_dos_dados() -> Result<PathBuf, Box<dyn Error>> {
        let mut args = std::env::args_os().skip(1);
        match (args.next(), args.next(), args.next()) {
            (None, _, _) => {
                let exe = std::env::current_exe()?;
                Ok(exe
                    .parent()
                    .map(PathBuf::from)
                    .unwrap_or_default()
                    .join("dados"))
            }
            (Some(a), Some(pasta), None) if a == "--dados" => Ok(pasta.into()),
            _ => Err("uso: mockcf-gpui [--dados PASTA]".into()),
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

    pub(super) fn rodar() -> Result<(), Box<dyn Error>> {
        let pasta = pasta_dos_dados()?;
        // se a pasta nao der para criar, o banco tambem nao abre, e a janela diz
        let sem_pasta = std::fs::create_dir_all(&pasta).err();
        if let Ok(arquivo) = registro(&pasta) {
            let filtro = Targets::new()
                .with_default(tracing::Level::ERROR)
                .with_target("mockcf_gpui", tracing::Level::WARN)
                .with_target("mockcf_core", tracing::Level::WARN);
            let saida = tracing_subscriber::fmt::layer()
                .with_writer(Arc::new(arquivo))
                .with_ansi(false);
            tracing_subscriber::registry()
                .with(saida.with_filter(filtro))
                .init();
        }
        if let Some(e) = sem_pasta {
            tracing::error!("nao criei a pasta de dados: {e}");
        }
        let tokio = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;
        let aberto: Arc<OnceLock<Servicos>> = Arc::default();
        let (banco, guarda) = (pasta.join("mockcf.db"), aberto.clone());
        let abertura = tokio.spawn(async move {
            let servicos = Servicos::abrir(&banco).await?;
            Ok::<_, Falha>(guarda.get_or_init(|| servicos).clone())
        });
        telas::executar(pasta, async move {
            match abertura.await {
                Ok(r) => r,
                Err(e) => Err(Falha::interna(e)),
            }
        });
        // junta o `-wal` ao arquivo principal: o banco fica num arquivo so' depois de fechar
        if let Some(s) = aberto.get() {
            tokio.block_on(s.fechar());
        }
        Ok(())
    }
}
