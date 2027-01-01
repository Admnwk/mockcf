// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As regras puras em WebAssembly, cronometradas dentro de um navegador de verdade. Cada chamada abre um navegador novo, sem
//! nada guardado do anterior, e sai do mesmo jeito que o cronometro das regras fora dele: uma linha por regra.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value, json};

use crate::regras::{DE_TEXTO, RECORTAR, lidos};
use crate::{Falha, prazo};

const PROGRAMA: &str = include_str!("navegador.js");
/// Menor que o de quem chama, para o navegador nunca ficar aberto sozinho.
const PRAZO: Duration = Duration::from_secs(300);
/// Por regra, antes de contar o tempo.
const AQUECER: Duration = Duration::from_secs(1);

/// As duas compilacoes de cada modulo, com o nome de cada uma na tabela e o fim do nome do arquivo.
pub const COMPILACOES: [(&str, &str); 2] =
    [("navegador", ""), ("navegador, módulo menor", "-menor")];

/// Um modulo na pasta `modulos`: `rust.wasm`, `blood-menor.wasm`.
#[must_use]
pub fn arquivo(modulos: &Path, linguagem: &str, fim: &str) -> PathBuf {
    modulos.join(format!("{linguagem}{fim}.wasm"))
}

/// O tamanho do modulo e o dele comprimido com gzip, que e' como um site o manda.
pub fn tamanhos(modulo: &Path) -> Result<(usize, usize), Falha> {
    let bytes = std::fs::read(modulo)?;
    let mut gzip = GzEncoder::new(Vec::new(), Compression::best());
    gzip.write_all(&bytes)?;
    Ok((bytes.len(), gzip.finish()?.len()))
}

pub fn cronometrar(
    navegador: &Path,
    modulo: &Path,
    casos: &Path,
    voltas: u32,
) -> Result<(), Falha> {
    let casos: Value = serde_json::from_str(&std::fs::read_to_string(casos)?)?;
    let pasta = tempfile::tempdir()?;
    let pagina = pasta.path().join("regras.html");
    std::fs::write(&pagina, montar(&std::fs::read(modulo)?, &casos, voltas)?)?;
    let mut comando = Command::new(navegador);
    comando
        .args([
            "--headless",
            "--disable-gpu",
            "--disable-extensions",
            "--disable-background-networking",
            "--no-first-run",
            "--no-default-browser-check",
            "--dump-dom",
        ])
        .arg(format!(
            "--user-data-dir={}",
            pasta.path().join("perfil").display()
        ))
        .arg(&pagina);
    let saida = prazo::rodar(&mut comando, PRAZO)?;
    let tela = String::from_utf8_lossy(&saida.stdout);
    match resultado(&tela) {
        Some(linhas) => {
            println!("{linhas}");
            Ok(())
        }
        None => Err(Falha::Resposta(format!(
            "o navegador nao mediu as regras: {}{}",
            escrito(&tela).unwrap_or("a pagina nao abriu. "),
            String::from_utf8_lossy(&saida.stderr)
        ))),
    }
}

/// A pagina inteira num arquivo so', com o modulo e os casos dentro: nao ha' servidor.
fn montar(modulo: &[u8], casos: &Value, voltas: u32) -> Result<String, Falha> {
    let mut regras = Vec::new();
    for regra in DE_TEXTO {
        regras.push(json!([regra, lidos(casos, regra)?]));
    }
    regras.push(json!([RECORTAR, []]));
    let pedido = json!({
        "modulo": STANDARD.encode(modulo),
        "regras": regras,
        "voltas": voltas,
        "aquecer": AQUECER.as_millis(),
    });
    // um "</script>" num caso fecharia o programa no meio
    let pedido = pedido.to_string().replace('<', "\\u003c");
    Ok(format!(
        "<!doctype html>\n<meta charset=\"utf-8\">\n<pre id=\"saida\"></pre>\n\
         <script>\nconst PEDIDO = {pedido};\n{PROGRAMA}</script>\n"
    ))
}

/// O que a pagina escreveu.
fn escrito(tela: &str) -> Option<&str> {
    let (_, resto) = tela.split_once("<pre id=\"saida\">")?;
    Some(resto.split_once("</pre>")?.0.trim())
}

fn resultado(tela: &str) -> Option<&str> {
    escrito(tela).filter(|s| !s.is_empty() && !s.starts_with("ERRO"))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_pagina_leva_os_casos_e_nao_fecha_antes_da_hora() {
        let mut casos = json!({});
        for regra in DE_TEXTO {
            casos[regra] = json!([["</script>", ""]]);
        }
        let pagina = montar(b"\0asm", &casos, 7).unwrap();
        assert_eq!(pagina.matches("</script>").count(), 1);
        assert!(pagina.contains("AGFzbQ==") && pagina.contains("\"voltas\":7"));
        casos["cep"] = json!([]);
        assert!(montar(b"\0asm", &casos, 7).is_err());
    }

    #[test]
    fn so_vale_a_pagina_que_mediu() {
        let tela = |s: &str| format!("<html><pre id=\"saida\">{s}</pre></html>");
        assert_eq!(resultado(&tela("cep 1 2 3")), Some("cep 1 2 3"));
        for ruim in [
            tela(""),
            tela("ERRO sem memoria"),
            "<html></html>".to_owned(),
        ] {
            assert_eq!(resultado(&ruim), None, "{ruim}");
        }
    }
}
