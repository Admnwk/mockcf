// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Abre a tela numa janela propria do navegador, sem abas nem barra de endereco.

use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::{Child, Command};

/// Na ordem de preferencia: o Edge vem com o Windows. Caminho relativo a uma das pastas de programas.
#[cfg(windows)]
const NAVEGADORES: [&[&str]; 3] = [
    &["Microsoft", "Edge", "Application", "msedge.exe"],
    &["Google", "Chrome", "Application", "chrome.exe"],
    &["BraveSoftware", "Brave-Browser", "Application", "brave.exe"],
];

/// Na ordem de preferencia, pelo nome do comando. O Chromium fica por ultimo: o do Ubuntu e' um snap, que nao enxerga toda pasta.
#[cfg(not(windows))]
const NAVEGADORES: [&str; 7] = [
    "google-chrome-stable",
    "google-chrome",
    "microsoft-edge-stable",
    "microsoft-edge",
    "brave-browser",
    "chromium",
    "chromium-browser",
];

/// Onde cada navegador pode estar. `variavel` le a variavel de ambiente (de fora, para o teste).
#[cfg(windows)]
fn candidatos(variavel: impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let raizes: Vec<PathBuf> = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(|v| variavel(v).filter(|p| !p.is_empty()))
        .map(PathBuf::from)
        .collect();
    NAVEGADORES
        .iter()
        .flat_map(|partes| {
            raizes
                .iter()
                .map(|r| partes.iter().fold(r.clone(), |c, p| c.join(p)))
        })
        .collect()
}

#[cfg(not(windows))]
fn candidatos(variavel: impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let Some(path) = variavel("PATH") else {
        return Vec::new();
    };
    let pastas: Vec<PathBuf> = std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .collect();
    NAVEGADORES
        .iter()
        .flat_map(|nome| pastas.iter().map(move |p| p.join(nome)))
        .collect()
}

/// `existe` confere o arquivo (de fora, para o teste).
fn navegador(
    variavel: impl Fn(&str) -> Option<OsString>,
    existe: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    candidatos(variavel).into_iter().find(|p| existe(p))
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
        // sem isto o Edge entra sozinho com a conta do Windows neste perfil, e abre um dialogo de sincronizacao por cima
        "--disable-sync".into(),
        "--disable-features=msImplicitSignin".into(),
    ];
    if cfg!(not(windows)) {
        // sem isto o navegador pede a senha do chaveiro do sistema para abrir um perfil novo, que nao guarda senha nenhuma
        a.push("--password-store=basic".into());
    }
    if let Some(i) = impressao {
        // confia neste certificado e em nenhum outro; so' vale dentro deste perfil
        a.push(format!("--ignore-certificate-errors-spki-list={i}").into());
    }
    a
}

/// Um perfil que so' esta janela usa. O navegador com o perfil ja' aberto entrega a janela nova ao processo antigo e sai na
/// hora; por isso a segunda janela do mesmo `dados` usa outro perfil. A trava vale enquanto o arquivo devolvido existir.
fn reservar_perfil(dados: &Path) -> io::Result<(PathBuf, File)> {
    for n in 1..=9 {
        let nome = match n {
            1 => "janela".to_owned(),
            _ => format!("janela-{n}"),
        };
        let trava = File::create(dados.join(format!("{nome}.trava")))?;
        match trava.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => continue,
            Err(TryLockError::Error(e)) => return Err(e),
        }
        let perfil = dados.join(nome);
        if !navegador_usa(&perfil) {
            return Ok((perfil, trava));
        }
    }
    Err(io::Error::other("ha' janelas demais abertas; feche uma"))
}

/// A janela pode ter ficado aberta depois de o programa parar. O navegador segura `lockfile` enquanto usa o perfil; o que
/// sobrou de uma queda de energia se deixa apagar.
#[cfg(windows)]
fn navegador_usa(perfil: &Path) -> bool {
    match std::fs::remove_file(perfil.join("lockfile")) {
        Ok(()) => false,
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    }
}

/// Fora do Windows, o navegador deixa no perfil o atalho `SingletonLock`, que aponta para `MAQUINA-PROCESSO`. O que sobrou de uma
/// queda de energia aponta para um processo que ja' nao existe. De outra maquina (a pasta veio num pendrive), o navegador recusa o
/// perfil, e por isso ele conta como usado.
#[cfg(not(windows))]
fn navegador_usa(perfil: &Path) -> bool {
    let alvo = match std::fs::read_link(perfil.join("SingletonLock")) {
        Ok(a) => a,
        Err(e) => return e.kind() != io::ErrorKind::NotFound,
    };
    let alvo = alvo.to_string_lossy();
    let Some((maquina, processo)) = alvo.rsplit_once('-') else {
        return true;
    };
    let desta = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .is_ok_and(|nome| nome.trim_end() == maquina);
    !desta || Path::new("/proc").join(processo).exists()
}

/// A janela aberta, com o perfil reservado para ela.
pub struct Janela {
    processo: Child,
    _reserva: File,
}

impl Janela {
    /// Espera a pessoa fechar a janela.
    pub async fn fechar(&mut self) -> io::Result<()> {
        self.processo.wait().await.map(drop)
    }
}

/// Abre a janela com um perfil proprio, dentro de `dados`, separado do navegador do dia a dia. `None`: nenhum navegador com janela de aplicativo neste computador.
pub fn abrir(url: &str, dados: &Path, impressao: Option<&str>) -> io::Result<Option<Janela>> {
    let Some(programa) = navegador(|v| std::env::var_os(v), Path::is_file) else {
        return Ok(None);
    };
    // o navegador nao roda na mesma pasta que este programa
    let (perfil, reserva) = reservar_perfil(&std::path::absolute(dados)?)?;
    let processo = Command::new(programa)
        .args(argumentos(url, &perfil, impressao))
        // o registro interno do navegador nao interessa a quem abriu este programa
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(Some(Janela {
        processo,
        _reserva: reserva,
    }))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn prefere_o_edge_e_cai_para_o_que_houver() {
        let pasta = |v: &str| (v == "ProgramFiles").then(|| OsString::from("P"));
        let achou = navegador(pasta, |_| true).unwrap();
        assert!(achou.ends_with("msedge.exe"));
        let achou = navegador(pasta, |p| p.ends_with("chrome.exe")).unwrap();
        assert!(achou.starts_with("P") && achou.ends_with("chrome.exe"));
        assert!(navegador(pasta, |_| false).is_none());
    }

    #[cfg(not(windows))]
    #[test]
    fn acha_o_navegador_pelo_path() {
        let path = |v: &str| (v == "PATH").then(|| OsString::from("/a:relativa:/b"));
        let achou = navegador(path, |_| true).unwrap();
        assert_eq!(achou, Path::new("/a/google-chrome-stable"));
        // manda a ordem dos navegadores, e nao a das pastas
        let ha = ["/a/chromium", "/b/microsoft-edge"].map(PathBuf::from);
        let achou = navegador(path, |p| ha.iter().any(|h| h == p)).unwrap();
        assert_eq!(achou, Path::new("/b/microsoft-edge"));
        assert!(navegador(path, |p| p.starts_with("relativa")).is_none());
        assert!(navegador(|_| None, |_| true).is_none());
    }

    #[cfg(not(windows))]
    #[test]
    fn o_perfil_que_o_navegador_ainda_usa_fica_para_ele() {
        let pasta = tempfile::tempdir().unwrap();
        let (um, dois) = (pasta.path().join("janela"), pasta.path().join("janela-2"));
        std::fs::create_dir(&um).unwrap();
        let nome = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap();
        let nome = nome.trim_end();
        let com = |alvo: String| {
            let atalho = um.join("SingletonLock");
            if atalho.is_symlink() {
                std::fs::remove_file(&atalho).unwrap();
            }
            std::os::unix::fs::symlink(alvo, atalho).unwrap();
            reservar_perfil(pasta.path()).unwrap().0
        };
        assert_eq!(com(format!("{nome}-{}", std::process::id())), dois);
        // queda de energia: nenhum processo chega a este numero
        assert_eq!(com(format!("{nome}-99999999")), um);
        assert_eq!(com("outra-maquina-99999999".to_owned()), dois);
        assert_eq!(com("sem numero".to_owned()), dois);
    }

    #[test]
    fn a_segunda_janela_usa_outro_perfil() {
        let pasta = tempfile::tempdir().unwrap();
        let reservar = || reservar_perfil(pasta.path()).unwrap();
        let (um, trava) = reservar();
        let (dois, _trava2) = reservar();
        assert_eq!(um, pasta.path().join("janela"));
        assert_eq!(dois, pasta.path().join("janela-2"));
        drop(trava);
        assert_eq!(reservar().0, um);
        // o que sobrou de uma queda de energia nao prende o perfil
        std::fs::create_dir(&um).unwrap();
        std::fs::write(um.join("lockfile"), "").unwrap();
        assert_eq!(reservar().0, um);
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
