// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Abre a tela numa janela propria do navegador, sem abas nem barra de endereco.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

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

/// Abre a janela com um perfil proprio, separado do navegador do dia a dia. O processo devolvido termina quando a pessoa
/// fecha a janela. `None`: nenhum navegador com janela de aplicativo neste computador.
pub fn abrir(url: &str, perfil: &Path, impressao: Option<&str>) -> io::Result<Option<Child>> {
    let Some(programa) = navegador(|v| std::env::var_os(v), Path::is_file) else {
        return Ok(None);
    };
    Command::new(programa)
        .args(argumentos(url, perfil, impressao))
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
