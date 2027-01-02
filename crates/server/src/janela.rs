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

#[cfg(windows)]
fn e_programa(arquivo: &Path) -> bool {
    arquivo.is_file()
}

#[cfg(not(windows))]
fn e_programa(arquivo: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;

    std::fs::metadata(arquivo).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// `existe` confere o arquivo (de fora, para o teste).
fn navegador(
    variavel: impl Fn(&str) -> Option<OsString>,
    existe: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    candidatos(variavel).into_iter().find(|p| existe(p))
}

const PERFIL: &str = "--user-data-dir=";

fn argumentos(url: &str, perfil: &Path, impressao: Option<&str>) -> Vec<OsString> {
    let mut pasta = OsString::from(PERFIL);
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
        // com o disco lento, a parte do navegador que busca a pagina leva mais de 15 s para se ligar a ele, desiste e sai: a janela
        // ficava em branco para sempre
        "--ipc-connection-timeout=300".into(),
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
/// queda de energia se apaga aqui: se a maquina trocou de nome, o navegador nao o apagaria sozinho.
#[cfg(not(windows))]
fn navegador_usa(perfil: &Path) -> bool {
    let trava = perfil.join("SingletonLock");
    let alvo = match std::fs::read_link(&trava) {
        Ok(a) => a,
        Err(e) => return e.kind() != io::ErrorKind::NotFound,
    };
    let alvo = alvo.to_string_lossy();
    let processo = alvo.rsplit_once('-').map(|(_, numero)| numero);
    processo.is_some_and(|p| processo_usa(p, perfil)) || std::fs::remove_file(trava).is_err()
}

/// O numero do processo pode ja' ser de outro programa: so' conta quem foi aberto com este perfil.
#[cfg(not(windows))]
fn processo_usa(numero: &str, perfil: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt as _;

    let linha = match std::fs::read(Path::new("/proc").join(numero).join("cmdline")) {
        Ok(l) => l,
        Err(e) => return e.kind() != io::ErrorKind::NotFound,
    };
    let Ok(este) = std::fs::canonicalize(perfil) else {
        return true;
    };
    // o navegador pode regravar a propria linha com espaco no lugar do separador, e a pasta tambem pode ter espaco no nome: serve
    // qualquer fim possivel que de' nesta pasta
    linha.windows(PERFIL.len()).enumerate().any(|(i, parte)| {
        let resto = linha.get(i + PERFIL.len()..).unwrap_or(&[]);
        parte == PERFIL.as_bytes()
            && (0..=resto.len())
                .filter(|fim| matches!(resto.get(*fim), None | Some(0 | b' ')))
                .filter_map(|fim| resto.get(..fim))
                .any(|p| {
                    std::fs::canonicalize(std::ffi::OsStr::from_bytes(p)).is_ok_and(|p| p == este)
                })
    })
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
    let Some(programa) = navegador(|v| std::env::var_os(v), e_programa) else {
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
    fn arquivo_que_nao_se_executa_nao_e_navegador() {
        use std::os::unix::fs::PermissionsExt as _;

        let pasta = tempfile::tempdir().unwrap();
        let (a, b) = (pasta.path().join("a"), pasta.path().join("b"));
        for (onde, modo) in [(&a, 0o644), (&b, 0o755)] {
            std::fs::create_dir(onde).unwrap();
            let programa = onde.join("google-chrome-stable");
            std::fs::write(&programa, "").unwrap();
            std::fs::set_permissions(programa, std::fs::Permissions::from_mode(modo)).unwrap();
        }
        std::fs::create_dir(a.join("google-chrome")).unwrap();
        let path = |_: &str| std::env::join_paths([&a, &b]).ok();
        let achou = navegador(path, e_programa).unwrap();
        assert_eq!(achou, b.join("google-chrome-stable"));
    }

    #[cfg(not(windows))]
    #[test]
    fn o_perfil_que_o_navegador_ainda_usa_fica_para_ele() {
        use std::os::unix::process::CommandExt as _;

        // com espaco no caminho, como numa pasta de gente
        let pasta = tempfile::Builder::new()
            .prefix("meus dados ")
            .tempdir()
            .unwrap();
        let (um, dois) = (pasta.path().join("janela"), pasta.path().join("janela-2"));
        std::fs::create_dir(&um).unwrap();
        let trava = um.join("SingletonLock");
        let com = |alvo: String| {
            std::os::unix::fs::symlink(alvo, &trava).unwrap();
            reservar_perfil(pasta.path()).unwrap().0
        };
        // o que sobrou se apaga: processo que nao existe, numero que ja' e' de outro programa, maquina com outro nome
        for alvo in [
            "maquina-99999999".to_owned(),
            format!("maquina-{}", std::process::id()),
            "sem numero".to_owned(),
        ] {
            assert_eq!(com(alvo.clone()), um, "{alvo}");
            assert!(!trava.is_symlink(), "{alvo}");
        }
        // um processo aberto com este perfil, como o navegador, e outro com a linha de comando regravada numa cadeia so'; o `:`
        // segura o `sh`, que senao viraria o `sleep`
        let este = format!("{PERFIL}{}", um.display());
        for (nome, mais) in [
            ("sh".to_owned(), Some(&este)),
            (format!("chrome --app=x {este} --no-first-run"), None),
        ] {
            let mut navegador = std::process::Command::new("sh")
                .arg0(&nome)
                .args(["-c", "sleep 30; :"])
                .args(mais)
                .spawn()
                .unwrap();
            // recem-nascido, o processo ainda mostra a linha de quem o abriu, ou nenhuma
            let linha = format!("/proc/{}/cmdline", navegador.id());
            for _ in 0..2_000 {
                let mostra = std::fs::read(&linha).unwrap();
                if mostra.windows(PERFIL.len()).any(|p| p == PERFIL.as_bytes()) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let achou = com(format!("maquina-{}", navegador.id()));
            navegador.kill().unwrap();
            navegador.wait().unwrap();
            assert_eq!(achou, dois, "{nome}");
            std::fs::remove_file(&trava).unwrap();
        }
        // ele fechou sem apagar a trava
        std::os::unix::fs::symlink("maquina-99999999", &trava).unwrap();
        assert_eq!(reservar_perfil(pasta.path()).unwrap().0, um);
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
    fn o_navegador_tem_tempo_de_abrir_num_disco_lento() {
        let a = argumentos("http://127.0.0.1:1/", Path::new("perfil"), None);
        assert!(a.contains(&"--ipc-connection-timeout=300".into()));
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
