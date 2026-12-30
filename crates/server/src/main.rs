// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::error::Error;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use axum_server::Handle;
use clap::Parser;
use mockcf::{Estado, janela, parar, reservar, rotas, servir, tls};
use mockcf_core::Banco;

/// Janela que dura menos que isto nao foi fechada por uma pessoa: o navegador nao chegou a mostra-la.
const JANELA_MINIMA: Duration = Duration::from_secs(2);

/// CRUD de referencia: contatos, categorias e parametros. So' ouve neste computador.
#[derive(Debug, Parser)]
#[command(version)]
struct Opcoes {
    /// Porta em 127.0.0.1 (0 escolhe uma livre)
    #[arg(long, default_value_t = 8641)]
    porta: u16,
    /// Pasta do banco e do perfil da janela [padrao: `dados`, ao lado do executavel]
    #[arg(long)]
    dados: Option<PathBuf>,
    /// So' o servidor, sem abrir a janela
    #[arg(long)]
    sem_janela: bool,
    /// HTTPS com troca de chaves hibrida pos-quantica (X25519MLKEM768). A janela mostra um aviso do navegador, porque o
    /// certificado e' criado aqui mesmo
    #[arg(long)]
    https: bool,
}

#[tokio::main]
async fn main() -> ExitCode {
    let filtro = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "warn,mockcf=info".into());
    tracing_subscriber::fmt()
        .with_env_filter(filtro)
        .with_writer(std::io::stderr)
        .init();
    match rodar(Opcoes::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mockcf: {e}");
            ExitCode::FAILURE
        }
    }
}

fn pasta_padrao() -> std::io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    Ok(exe
        .parent()
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("dados"))
}

async fn rodar(o: Opcoes) -> Result<(), Box<dyn Error>> {
    let ouvinte = reservar(o.porta).map_err(|e| {
        format!(
            "nao consegui usar a porta {}: {e}. O mockcf ja' esta' aberto? Tente --porta 0.",
            o.porta
        )
    })?;
    let endereco = ouvinte.local_addr()?;
    let dados = match o.dados {
        Some(p) => p,
        None => pasta_padrao()?,
    };
    std::fs::create_dir_all(&dados)
        .map_err(|e| format!("nao consegui criar a pasta de dados: {e}"))?;
    let banco = Banco::abrir(&dados.join("mockcf.db")).await?;
    let tls = if o.https {
        Some(tls::preparar()?)
    } else {
        None
    };
    let (config, impressao) = match tls {
        Some(t) => (Some(t.config), Some(t.impressao)),
        None => (None, None),
    };
    let esquema = if config.is_some() { "https" } else { "http" };
    let url = format!("{esquema}://{endereco}/app/");
    let controle: Handle<SocketAddr> = Handle::new();
    let estado = Estado {
        banco: banco.clone(),
        cifrado: config.is_some(),
    };
    let servidor = tokio::spawn(servir(ouvinte, rotas(estado), config, controle.clone()));
    println!("mockcf em {url} (Ctrl+C para parar)");
    if o.sem_janela {
        tokio::signal::ctrl_c().await?;
    } else {
        match janela::abrir(&url, &dados, impressao.as_deref())? {
            Some(mut j) => {
                let abriu = Instant::now();
                tokio::select! {
                    fim = j.fechar() => {
                        fim?;
                        if abriu.elapsed() < JANELA_MINIMA {
                            return Err("a janela fechou assim que abriu. Tente de novo, ou use --sem-janela e abra o \
                                        endereco no navegador.".into());
                        }
                    }
                    sinal = tokio::signal::ctrl_c() => sinal?,
                }
            }
            None => {
                println!(
                    "Nao achei Edge, Chrome nem Brave: abra o endereco acima no seu navegador."
                );
                tokio::signal::ctrl_c().await?;
            }
        }
    }
    parar(&controle);
    servidor.await??;
    banco.fechar().await;
    Ok(())
}
