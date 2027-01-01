// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `mockcf-medida medir`: mede e guarda o dado bruto. `mockcf-medida tabela`: mostra a tabela de um arquivo desses.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use clap::{Args, Parser, Subcommand};
use mockcf_medida::regras::{Cronometro, cronometrar};
use mockcf_medida::relatorio::{Ambiente, Execucao, Executavel, tabela};
use mockcf_medida::servidor::Programa;
use mockcf_medida::testes::{Grupo, Medidas, Medidor};
use mockcf_medida::{Falha, conferencia};

#[derive(Debug, Parser)]
#[command(version, about)]
struct Opcoes {
    #[command(subcommand)]
    faz: Faz,
}

#[derive(Debug, Subcommand)]
enum Faz {
    /// Mede os dois servidores, intercalados, e uma copia do primeiro contra ele mesmo
    Medir(Box<Medir>),
    /// Mede a mesma coisa com o medidor e com o `oha`; sai com erro se nao baterem
    Conferir(Conferir),
    /// Cronometra as regras puras em Rust, uma linha por regra
    Regras { casos: PathBuf, voltas: u32 },
    /// Mostra a tabela de um resultado guardado
    Tabela { arquivo: PathBuf },
}

#[derive(Debug, Args)]
struct Conferir {
    /// O servidor em Rust
    #[arg(long)]
    rust: PathBuf,
    /// O programa `oha`
    #[arg(long)]
    oha: PathBuf,
}

#[derive(Debug, Args)]
struct Medir {
    /// O servidor em Rust
    #[arg(long)]
    rust: PathBuf,
    /// O servidor em Blood
    #[arg(long)]
    blood: PathBuf,
    /// A tela montada, que o servidor em Blood le' de uma pasta
    #[arg(long)]
    tela: PathBuf,
    /// A pasta `fontes`, que o servidor em Blood le' ao abrir
    #[arg(long)]
    fontes: PathBuf,
    /// O cronometro das regras em Blood (`blood/medida`)
    #[arg(long, requires = "casos")]
    regras_blood: Option<PathBuf>,
    /// Os casos das regras: `contrato/regras.json`
    #[arg(long)]
    casos: Option<PathBuf>,
    /// Onde guardar o dado bruto
    #[arg(long)]
    saida: PathBuf,
    /// O que medir; sem a opcao, tudo
    #[arg(long, value_enum, value_delimiter = ',')]
    grupos: Vec<Grupo>,
    /// Quantos contatos no banco; `http`, `entrada` e `pessoas` usam so' o maior
    #[arg(long, value_delimiter = ',', default_values_t = [1_000, 50_000], value_parser = clap::value_parser!(u32).range(100..))]
    contatos: Vec<u32>,
    #[arg(long, default_value_t = Medidas::default().rodadas, value_parser = clap::value_parser!(u32).range(1..))]
    rodadas: u32,
    /// Ensaio: tudo bem mais curto. Nao serve para publicar
    #[arg(long)]
    ensaio: bool,
}

fn main() -> ExitCode {
    let feito = match Opcoes::parse().faz {
        Faz::Medir(m) => medir(*m),
        Faz::Conferir(c) => conferir(&c),
        Faz::Regras { casos, voltas } => cronometrar(&casos, voltas),
        Faz::Tabela { arquivo } => mostrar(&arquivo),
    };
    match feito {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mockcf-medida: {e}");
            ExitCode::FAILURE
        }
    }
}

fn mostrar(arquivo: &PathBuf) -> Result<(), Falha> {
    let e: Execucao = serde_json::from_str(&std::fs::read_to_string(arquivo)?)?;
    println!("{}", tabela(&e));
    Ok(())
}

fn em_rust(exe: &Path) -> Result<Programa, Falha> {
    Ok(Programa {
        nome: "Rust".to_owned(),
        exe: std::path::absolute(exe)?,
        argumentos: vec!["--sem-janela".to_owned()],
        banco: "mockcf.db".to_owned(),
    })
}

/// Um pedido curto e um comprido: no curto pesa o programa que mede, e no comprido, o servidor.
fn conferir(c: &Conferir) -> Result<(), Falha> {
    let programas = [em_rust(&c.rust)?];
    let pasta = tempfile::tempdir()?;
    let mut medidor = Medidor::novo(&programas, Medidas::default(), pasta.path());
    let mut batem = true;
    for p in &programas {
        let servidor = medidor.aberto(p, 1_000)?;
        for rota in ["/contatos/500", "/contatos?q=90000"] {
            let r = conferencia::conferir(&c.oha, &servidor.base, rota)?;
            println!(
                "{rota}: medidor {:.3} ms, oha {:.3} ms, {}",
                r.nosso,
                r.oha,
                if r.bate() { "batem" } else { "NAO batem" }
            );
            batem &= r.bate();
        }
    }
    if batem {
        Ok(())
    } else {
        Err(Falha::Resposta(
            "o medidor e o oha nao chegaram ao mesmo tempo".to_owned(),
        ))
    }
}

/// Os tres, com os nomes dos servidores: a tabela e' a mesma.
fn cronometros(blood: &Path) -> Result<[Cronometro; 3], Falha> {
    let este = |nome: &str| -> Result<Cronometro, Falha> {
        Ok(Cronometro {
            nome: nome.to_owned(),
            exe: std::env::current_exe()?,
            argumentos: vec!["regras".to_owned()],
        })
    };
    let blood = Cronometro {
        nome: "Blood".to_owned(),
        exe: std::path::absolute(blood)?,
        argumentos: Vec::new(),
    };
    Ok([este("Rust")?, blood, este("Rust de novo")?])
}

fn medir(m: Medir) -> Result<(), Falha> {
    let rust = em_rust(&m.rust)?;
    let blood = Programa {
        nome: "Blood".to_owned(),
        exe: std::path::absolute(&m.blood)?,
        argumentos: vec![
            "--tela".to_owned(),
            std::path::absolute(&m.tela)?.display().to_string(),
            "--fontes".to_owned(),
            std::path::absolute(&m.fontes)?.display().to_string(),
        ],
        banco: "mockcf-blood.db".to_owned(),
    };
    let copia = Programa {
        nome: "Rust de novo".to_owned(),
        ..rust.clone()
    };
    let programas = [rust, blood, copia];
    let mut medidas = Medidas {
        rodadas: m.rodadas,
        ..Medidas::default()
    };
    if m.ensaio {
        medidas = Medidas {
            ensaio: true,
            pedidos: 50,
            limite: Duration::from_secs(1),
            juntos: Duration::from_secs(1),
            juntos_aquecer: Duration::from_millis(300),
            descanso: Duration::from_secs(1),
            lote: 200,
            voltas: 20_000,
            ..medidas
        };
    }
    let pasta = tempfile::tempdir()?;
    let executaveis = programas
        .iter()
        .map(Executavel::de)
        .collect::<Result<_, _>>()?;
    let ambiente = Ambiente::daqui(pasta.path())?;
    let mut grupos = if m.grupos.is_empty() {
        vec![
            Grupo::Regras,
            Grupo::Http,
            Grupo::Leitura,
            Grupo::Entrada,
            Grupo::Pessoas,
            Grupo::Relatorio,
        ]
    } else {
        m.grupos.clone()
    };
    // opcao que falta se descobre antes de criar o arquivo, para o mesmo comando, corrigido, servir
    if grupos.contains(&Grupo::Regras) {
        das_regras(&m)?;
    }
    // reservado antes de medir: dado bruto nunca se troca, e caminho ruim se descobre agora, e nao horas depois
    let mut saida = File::create_new(&m.saida)
        .map_err(|e| Falha::Resposta(format!("nao da' para criar {}: {e}", m.saida.display())))?;
    sem_repetir(&mut grupos);
    let mut medidor = Medidor::novo(&programas, medidas, pasta.path());
    let feito = rodar_grupos(&mut medidor, &m, &grupos);
    // com falha no meio, o que ja' foi medido se guarda do mesmo jeito, e o arquivo diz o que houve
    let execucao = Execucao {
        ambiente,
        executaveis,
        medidas,
        linhas: medidor.linhas,
        anulados: medidor.anulados,
        falha: feito.as_ref().err().map(ToString::to_string),
    };
    // o erro do arquivo so' volta depois da tabela: se o disco o recusar, a medida ainda fica na tela
    let gravado = saida.write_all(serde_json::to_string_pretty(&execucao)?.as_bytes());
    println!("{}", tabela(&execucao));
    gravado?;
    feito
}

/// O mesmo grupo duas vezes juntaria duas medidas como se fossem uma.
fn sem_repetir<T: PartialEq + Copy>(lista: &mut Vec<T>) {
    let mut vistos = Vec::new();
    lista.retain(|x| {
        let novo = !vistos.contains(x);
        vistos.push(*x);
        novo
    });
}

fn das_regras(m: &Medir) -> Result<(&Path, &Path), Falha> {
    match (&m.regras_blood, &m.casos) {
        (Some(blood), Some(casos)) => Ok((blood, casos)),
        _ => Err(Falha::Resposta(
            "as regras pedem --regras-blood e --casos".to_owned(),
        )),
    }
}

fn rodar_grupos(medidor: &mut Medidor<'_>, m: &Medir, grupos: &[Grupo]) -> Result<(), Falha> {
    let maior = m.contatos.iter().copied().max().unwrap_or(50_000);
    for grupo in grupos.iter().copied() {
        match grupo {
            Grupo::Regras => {
                let (blood, casos) = das_regras(m)?;
                medidor.regras(&cronometros(blood)?, casos)?;
            }
            Grupo::Leitura | Grupo::Relatorio => {
                let mut contatos = m.contatos.clone();
                sem_repetir(&mut contatos);
                for n in contatos {
                    medidor.rodar(grupo, n)?;
                }
            }
            _ => medidor.rodar(grupo, maior)?,
        }
    }
    Ok(())
}
