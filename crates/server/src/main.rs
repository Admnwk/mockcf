// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::error::Error;
use std::io::{self, IsTerminal};
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use axum_server::Handle;
use clap::Parser;
use clap::builder::{PathBufValueParser, TypedValueParser as _};
use mockcf::{Estado, janela, parar, reservar, rotas, servir, tls};
use mockcf_core::Banco;

mod registro;

/// Janela que dura menos que isto nao foi fechada por uma pessoa: o navegador nao chegou a mostra-la.
const JANELA_MINIMA: Duration = Duration::from_secs(2);
const PORTA: u16 = 8641;
/// Quantas portas seguidas a janela tenta antes de aceitar qualquer uma.
const JANELAS: u16 = 9;

/// CRUD de referencia: contatos, categorias e parametros. So' ouve neste computador.
#[derive(Debug, Parser)]
#[command(version)]
struct Opcoes {
    /// Porta em 127.0.0.1 (0 escolhe uma livre) [padrao: 8641; ocupada, a janela usa a seguinte]
    #[arg(long)]
    porta: Option<u16>,
    /// Pasta do banco e do perfil da janela [padrao: `dados`, ao lado do executavel]
    #[arg(long, value_parser = PathBufValueParser::new().try_map(com_nome))]
    dados: Option<PathBuf>,
    /// So' o servidor, sem abrir a janela
    #[arg(long)]
    sem_janela: bool,
    /// HTTPS com troca de chaves hibrida pos-quantica (X25519MLKEM768). A janela mostra um aviso do navegador, porque o
    /// certificado e' criado aqui mesmo
    #[arg(long)]
    https: bool,
}

/// Uma pasta vazia (`--dados ""`, de uma variavel que nao existe) poria o banco na pasta atual, calado.
fn com_nome(pasta: PathBuf) -> Result<PathBuf, &'static str> {
    if pasta.as_os_str().is_empty() {
        Err("diga o nome da pasta")
    } else {
        Ok(pasta)
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let opcoes = Opcoes::parse();
    let com_janela = !opcoes.sem_janela;
    match rodar(opcoes).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mockcf: {}", com_causa(&*e));
            // aberto com dois cliques, o console se fecha junto com o programa e levaria o motivo
            if cfg!(windows) && com_janela && io::stdin().is_terminal() {
                eprintln!("Aperte Enter para fechar.");
                if let Err(e) = io::stdin().read_line(&mut String::new()) {
                    eprintln!("mockcf: {e}");
                }
            }
            ExitCode::FAILURE
        }
    }
}

/// O erro com o que esta' por tras dele. O texto do nucleo serve para a tela e nao conta o motivo; aqui quem le' e' a pessoa
/// que abriu o programa, e e' o motivo que diz o que fazer.
fn com_causa(e: &dyn Error) -> String {
    let mut texto = e.to_string();
    let mut causa = e.source();
    while let Some(c) = causa {
        let parte = c.to_string();
        if !texto.contains(&parte) {
            texto = format!("{texto} ({parte})");
        }
        causa = c.source();
    }
    texto
}

/// Sem porta pedida, quem abre a janela nao precisa saber que a de sempre esta' ocupada: servem as seguintes, em ordem, para
/// a segunda janela cair sempre no mesmo endereco e o navegador lembrar o tema dela. Porta pedida, ou servidor sem janela,
/// e' a que a pessoa vai digitar no navegador: ocupada, e' erro.
fn escolher_porta(pedida: Option<u16>, padrao: u16, com_janela: bool) -> io::Result<TcpListener> {
    let primeira = reservar(pedida.unwrap_or(padrao));
    if primeira.is_ok() || pedida.is_some() || !com_janela {
        return primeira;
    }
    (1..JANELAS)
        .filter_map(|n| padrao.checked_add(n))
        .find_map(|porta| reservar(porta).ok())
        .map_or_else(|| reservar(0), Ok)
}

fn pasta_padrao() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    Ok(exe
        .parent()
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("dados"))
}

async fn rodar(o: Opcoes) -> Result<(), Box<dyn Error>> {
    let ouvinte = escolher_porta(o.porta, PORTA, !o.sem_janela).map_err(|e| {
        format!(
            "nao consegui usar a porta {}: {e}. O mockcf ja' esta' aberto? Tente --porta 0.",
            o.porta.unwrap_or(PORTA)
        )
    })?;
    let endereco = ouvinte.local_addr()?;
    let dados = match o.dados {
        Some(p) => p,
        None => pasta_padrao()?,
    };
    std::fs::create_dir_all(&dados)
        .map_err(|e| format!("nao consegui criar a pasta de dados: {e}"))?;
    registro::ligar(&dados);
    let banco = match Banco::abrir(&dados.join("mockcf.db")).await {
        Ok(b) => b,
        Err(e) => {
            tracing::error!(motivo = com_causa(&e), "nao abri o banco");
            return Err(e.into());
        }
    };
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
    tracing::info!(versao = env!("CARGO_PKG_VERSION"), url, "aberto");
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn porta_ocupada_so_troca_quando_ninguem_vai_digita_la() {
        let ocupada = reservar(0).unwrap();
        let n = ocupada.local_addr().unwrap().port();
        let outra = escolher_porta(None, n, true).unwrap();
        assert_ne!(outra.local_addr().unwrap().port(), n);
        assert!(escolher_porta(Some(n), n, true).is_err());
        assert!(escolher_porta(None, n, false).is_err());
    }

    #[test]
    fn pasta_sem_nome_e_recusada() {
        assert!(Opcoes::try_parse_from(["mockcf", "--dados", ""]).is_err());
        let o = Opcoes::try_parse_from(["mockcf", "--dados", "x y"]).unwrap();
        assert_eq!(o.dados, Some(PathBuf::from("x y")));
    }

    #[tokio::test]
    async fn o_banco_que_nao_abre_diz_por_que() {
        let pasta = tempfile::tempdir().unwrap();
        // uma pasta no lugar do arquivo de trava
        std::fs::create_dir(pasta.path().join("t.trava")).unwrap();
        let e = Banco::abrir(&pasta.path().join("t.db")).await.unwrap_err();
        let motivo = std::fs::File::create(pasta.path().join("t.trava")).unwrap_err();
        let texto = com_causa(&e);
        assert!(!e.to_string().contains(&motivo.to_string()));
        assert!(texto.contains(&motivo.to_string()), "{texto}");
    }
}
