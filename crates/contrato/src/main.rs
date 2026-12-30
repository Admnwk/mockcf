// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::path::PathBuf;
use std::process::ExitCode;

/// `mockcf-contrato <endereco> [pasta dos cenarios]`: o endereco e' o de um servidor recem-criado, com os dados de exemplo.
fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(base) = args.next() else {
        eprintln!("uso: mockcf-contrato http://127.0.0.1:8641 [contrato/casos]");
        return ExitCode::FAILURE;
    };
    let pasta = PathBuf::from(args.next().unwrap_or_else(|| "contrato/casos".to_owned()));
    let cenarios = match mockcf_contrato::carregar(&pasta) {
        Ok(c) if !c.is_empty() => c,
        Ok(_) => {
            eprintln!("nenhum cenario em {}", pasta.display());
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut falhas = 0;
    for c in &cenarios {
        match mockcf_contrato::rodar(base.trim_end_matches('/'), c) {
            Ok(()) => println!("ok      {}", c.nome),
            Err(e) => {
                falhas += 1;
                println!("FALHOU  {e}");
            }
        }
    }
    println!(
        "{} de {} cenarios passaram",
        cenarios.len() - falhas,
        cenarios.len()
    );
    if falhas == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
