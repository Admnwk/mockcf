// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Abre a tela numa janela propria do navegador, sem abas nem barra de endereco.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::{Child, Command};

/// Na ordem de preferencia: o Edge vem com o Windows. Caminho relativo a uma das pastas de programas.
const NAVEGADORES: [&[&str]; 3] = [
    &["Microsoft", "Edge", "Application", "msedge.exe"],
    &["Google", "Chrome", "Application", "chrome.exe"],
    &["BraveSoftware", "Brave-Browser", "Application", "brave.exe"],
];

/// `pasta` le a variavel de ambiente e `existe` confere o arquivo (os dois de fora, para o teste).
fn navegador(
    pasta: impl Fn(&str) -> Option<OsString>,
    existe: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let raizes: Vec<PathBuf> = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(|v| pasta(v).filter(|p| !p.is_empty()))
        .map(PathBuf::from)
        .collect();
    NAVEGADORES.iter().find_map(|partes| {
        raizes
            .iter()
            .map(|r| partes.iter().fold(r.clone(), |c, p| c.join(p)))
            .find(|p| existe(p))
    })
}

fn argumentos(url: &str, perfil: &Path, impressao: Option<&str>) -> Vec<OsString> {
    let mut pasta = OsString::from("--user-data-dir=");
    pasta.push(perfil);
    let mut a = vec![
        format!("--app={url}").into(),
        pasta,
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--disable-background-mode".into(),
    ];
    if let Some(i) = impressao {
        // confia neste certificado e em nenhum outro; so' vale dentro deste perfil
        a.push(format!("--ignore-certificate-errors-spki-list={i}").into());
    }
    a
}

/// A pasta de perfil desta janela. O navegador com o perfil ja' aberto entrega a janela nova ao processo antigo e sai na
/// hora; por isso a segunda janela do mesmo `dados` usa outro perfil.
fn perfil_livre(dados: &Path, em_uso: impl Fn(&Path) -> bool) -> io::Result<PathBuf> {
    (1..=9)
        .map(|n| match n {
            1 => dados.join("janela"),
            _ => dados.join(format!("janela-{n}")),
        })
        .find(|p| !em_uso(p))
        .ok_or_else(|| io::Error::other("ha' janelas demais abertas; feche uma"))
}

/// O navegador segura `lockfile` enquanto usa o perfil. O que sobrou de uma queda de energia se deixa apagar.
fn em_uso(perfil: &Path) -> bool {
    match std::fs::remove_file(perfil.join("lockfile")) {
        Ok(()) => false,
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    }
}

/// Abre a janela com um perfil proprio, dentro de `dados`, separado do navegador do dia a dia. O processo devolvido
/// termina quando a pessoa fecha a janela. `None`: nenhum navegador com janela de aplicativo neste computador.
pub fn abrir(url: &str, dados: &Path, impressao: Option<&str>) -> io::Result<Option<Child>> {
    let Some(programa) = navegador(|v| std::env::var_os(v), Path::is_file) else {
        return Ok(None);
    };
    // o navegador nao roda na mesma pasta que este programa
    let perfil = perfil_livre(&std::path::absolute(dados)?, em_uso)?;
    Command::new(programa)
        .args(argumentos(url, &perfil, impressao))
        // o registro interno do navegador nao interessa a quem abriu este programa
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(Some)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn prefere_o_edge_e_cai_para_o_que_houver() {
        let pasta = |v: &str| (v == "ProgramFiles").then(|| OsString::from("P"));
        let achou = navegador(pasta, |_| true).unwrap();
        assert!(achou.ends_with("msedge.exe"));
        let achou = navegador(pasta, |p| p.ends_with("chrome.exe")).unwrap();
        assert!(achou.starts_with("P") && achou.ends_with("chrome.exe"));
        assert!(navegador(pasta, |_| false).is_none());
    }

    #[test]
    fn a_segunda_janela_usa_outro_perfil() {
        let dados = Path::new("d");
        let livre = |ocupados: &[&str]| {
            let ocupados: Vec<_> = ocupados.iter().map(|o| dados.join(o)).collect();
            perfil_livre(dados, |p| ocupados.iter().any(|o| o == p))
        };
        assert_eq!(livre(&[]).unwrap(), dados.join("janela"));
        assert_eq!(livre(&["janela"]).unwrap(), dados.join("janela-2"));
        assert!(perfil_livre(dados, |_| true).is_err());
    }

    #[test]
    fn a_janela_so_confia_no_certificado_dado() {
        let a = argumentos("https://127.0.0.1:1/", Path::new("perfil"), Some("abc="));
        assert_eq!(a[0], "--app=https://127.0.0.1:1/");
        assert!(a.contains(&"--ignore-certificate-errors-spki-list=abc=".into()));
        let a = argumentos("http://127.0.0.1:1/", Path::new("perfil"), None);
        assert!(
            a.iter()
                .all(|x| !x.to_string_lossy().contains("certificate"))
        );
    }
}
