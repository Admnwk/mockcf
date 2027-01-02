// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que se pergunta ao Linux sobre um programa com janela: onde ela esta', como ela aparece e quanto ela gasta. O par de
//! `janela.rs`, pelo X11 e pelo `/proc`.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use rustix::param::clock_ticks_per_second;
use rustix::process::{
    Pid, Signal, WaitOptions, getpid, kill_process, set_child_subreaper, waitpid,
};
use x11rb::connection::Connection as _;
use x11rb::errors::{ConnectionError, ReplyError};
use x11rb::protocol::ErrorKind;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::res::{ClientIdMask, ClientIdSpec, ConnectionExt as _};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, ImageFormat, MapState,
};
use x11rb::rust_connection::RustConnection;

use crate::Falha;
use crate::prazo;
use crate::servidor::Consumo;
use crate::telas::{Foto, SEM_PLACA, Tela};

/// Menor que isto e' dica, sombra ou janela de servico.
const MENOR: (i32, i32) = (300, 200);
/// Um processo aberto por outro, que foi aberto por outro: o navegador nao passa de meia duzia.
const GERACOES: usize = 64;

fn sistema(o_que: &str, e: impl Display) -> Falha {
    Falha::Servidor(format!("{o_que}: {e}"))
}

/// Aqui as medidas da janela ja' sao as de verdade; quem precisa pedir e' o Windows.
pub(crate) fn em_pontos_de_verdade() {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Processo {
    pid: u32,
    pai: u32,
    /// Ja' saiu, e espera o pai ver. A conta do processador dele ainda esta' la'.
    morto: bool,
    /// O processador gasto por ele e pelos filhos que ja' sairam.
    tiques: u64,
    /// Em tiques desde que o computador ligou.
    nasceu: u64,
}

/// Uma linha de `/proc/N/stat`. O nome do programa vem entre parenteses e pode ter qualquer coisa dentro, ate' parentese.
fn ler_processo(linha: &str) -> Option<Processo> {
    let (pid, resto) = linha.split_once(' ')?;
    let (_, resto) = resto.rsplit_once(") ")?;
    let campos: Vec<&str> = resto.split_ascii_whitespace().collect();
    // CALADO-OK: sem o numero a linha toda vira `None`, e `processo` para a medida com erro
    let numero = |i: usize| campos.get(i)?.parse::<u64>().ok();
    Some(Processo {
        pid: pid.parse().ok()?,
        pai: campos.get(1)?.parse().ok()?,
        morto: matches!(*campos.first()?, "Z" | "X"),
        tiques: numero(11)? + numero(12)? + numero(13)? + numero(14)?,
        nasceu: numero(19)?,
    })
}

/// `None`: o processo saiu, ou fechou o que se ia olhar.
fn se_ficou<T>(arquivo: &Path, leu: io::Result<T>) -> Result<Option<T>, Falha> {
    /// O que o Linux responde quando o processo sai no meio da leitura (`ESRCH`).
    const SAIU: i32 = 3;
    match leu {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound || e.raw_os_error() == Some(SAIU) => Ok(None),
        Err(e) => Err(sistema(&format!("nao li {}", arquivo.display()), e)),
    }
}

fn do_proc(arquivo: &Path) -> Result<Option<String>, Falha> {
    let b = se_ficou(arquivo, fs::read(arquivo))?;
    Ok(b.map(|b| String::from_utf8_lossy(&b).into_owned()))
}

fn pasta_de(pid: u32) -> PathBuf {
    Path::new("/proc").join(pid.to_string())
}

fn processo(pid: u32) -> Result<Option<Processo>, Falha> {
    let Some(linha) = do_proc(&pasta_de(pid).join("stat"))? else {
        return Ok(None);
    };
    ler_processo(&linha)
        .map(Some)
        .ok_or_else(|| Falha::Servidor(format!("nao entendi o /proc/{pid}/stat")))
}

fn todos() -> Result<BTreeMap<u32, Processo>, Falha> {
    let mut todos = BTreeMap::new();
    for pasta in fs::read_dir("/proc")? {
        // o que nao e' numero nao e' processo
        let Some(pid) = pasta?.file_name().to_str().and_then(|n| n.parse().ok()) else {
            continue;
        };
        if let Some(p) = processo(pid)? {
            todos.insert(pid, p);
        }
    }
    Ok(todos)
}

/// A memoria anonima em uso: a que so' existe por causa do programa, sem os arquivos dele. Quem ja' saiu nao tem a linha.
fn ler_memoria(situacao: &str) -> Option<u64> {
    let kb = situacao
        .lines()
        .find_map(|l| l.strip_prefix("RssAnon:"))?
        .split_ascii_whitespace()
        .next()?
        .parse::<u64>()
        .ok()?;
    Some(kb * 1024)
}

/// Um programa e tudo o que ele abriu. Solto, leva todos embora: nada que a medida abriu fica aberto.
///
/// Um por vez: enquanto existe, todo filho novo do medidor conta como dele.
#[derive(Debug)]
pub(crate) struct Grupo {
    filho: Child,
    nasceu: u64,
    pub(crate) inicio: Instant,
}

impl Grupo {
    pub(crate) fn abrir(comando: &mut Command) -> Result<Self, Falha> {
        // quem perder o pai passa a ser filho do medidor, e nao some da conta
        set_child_subreaper(Some(getpid()))
            .map_err(|e| sistema("nao juntei os processos do programa", e))?;
        let inicio = Instant::now();
        let mut filho = comando
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| sistema(&format!("{comando:?}"), e))?;
        // mesmo que ja' tenha saido, ninguem o recolheu, e ele ainda esta' la'
        match processo(filho.id()) {
            Ok(Some(p)) => Ok(Self {
                filho,
                nasceu: p.nasceu,
                inicio,
            }),
            outro => {
                drop(filho.kill());
                drop(filho.wait());
                outro?;
                Err(Falha::Servidor(format!(
                    "{comando:?}: nao achei o processo que acabei de abrir"
                )))
            }
        }
    }

    /// Sobe de pai em pai ate' achar o programa, ou o medidor, que adota quem ficou sem pai.
    fn e_meu(
        &self,
        pid: u32,
        ver: impl Fn(u32) -> Result<Option<Processo>, Falha>,
    ) -> Result<bool, Falha> {
        let eu = std::process::id();
        let mut este = pid;
        for _ in 0..GERACOES {
            if este == self.filho.id() {
                return Ok(true);
            }
            match ver(este)? {
                Some(p) if p.pai == eu => return Ok(p.nasceu >= self.nasceu),
                Some(p) if p.pai > 1 => este = p.pai,
                _ => return Ok(false),
            }
        }
        Ok(false)
    }

    /// Os do programa, com os que ja' sairam e ninguem recolheu.
    fn meus(&self) -> Result<Vec<Processo>, Falha> {
        let todos = todos()?;
        let mut meus = Vec::new();
        for p in todos.values() {
            if self.e_meu(p.pid, |pid| Ok(todos.get(&pid).copied()))? {
                meus.push(*p);
            }
        }
        Ok(meus)
    }

    /// O processador conta ate' o de quem ja' saiu, de 10 em 10 ms; a memoria e' a anonima em uso.
    pub(crate) fn consumo(&self) -> Result<Consumo, Falha> {
        let meus = self.meus()?;
        let mut memoria = 0;
        for p in meus.iter().filter(|p| !p.morto) {
            let situacao = do_proc(&pasta_de(p.pid).join("status"))?;
            // quem saiu depois da lista ja' nao tem memoria
            if let Some(m) = situacao.as_deref().and_then(ler_memoria) {
                memoria += m;
            }
        }
        if memoria == 0 {
            return Err(Falha::Servidor(
                "o programa saiu antes de se ver a memoria".to_owned(),
            ));
        }
        let tiques: u64 = meus.iter().map(|p| p.tiques).sum();
        Ok(Consumo {
            memoria,
            processador_ms: tiques * 1_000 / clock_ticks_per_second().max(1),
        })
    }

    pub(crate) fn saiu(&mut self) -> Result<Option<String>, Falha> {
        Ok(self.filho.try_wait()?.map(|s| s.to_string()))
    }

    /// A janela de um destes processos que esta' na tela, se ja' ha'.
    pub(crate) fn janela(&self) -> Result<Option<Janela>, Falha> {
        let m = mesa()?;
        for j in numeros(m.raiz, m.nomes._NET_CLIENT_LIST)?
            .into_iter()
            .map(Janela)
        {
            if self.dona(j)? && j.na_tela()? {
                return Ok(Some(j));
            }
        }
        Ok(None)
    }

    fn dona(&self, j: Janela) -> Result<bool, Falha> {
        match j.processo()? {
            Some(pid) => self.e_meu(pid, processo),
            None => Ok(false),
        }
    }

    /// A pessoa so' ve o que esta' na frente, e o GPUI desenha menos quando nao esta'.
    pub(crate) fn na_frente(&self) -> Result<bool, Falha> {
        match da_frente()? {
            Some(j) => self.dona(j),
            None => Ok(false),
        }
    }

    /// Fecha como a pessoa fecharia. `false`: nao saiu no prazo, e vai embora a' forca.
    pub(crate) fn fechar(mut self, janela: Janela, prazo: Duration) -> Result<bool, Falha> {
        janela.pedir_para_fechar()?;
        let pedido = Instant::now();
        while pedido.elapsed() < prazo {
            let saiu = self.filho.try_wait()?.is_some();
            let meus = self.meus()?;
            self.recolher(&meus)?;
            if saiu && meus.iter().all(|p| p.morto) {
                return Ok(true);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(false)
    }

    /// Os adotados que ja' sairam so' somem quando o medidor olha. O programa em si e' do `filho`.
    fn recolher(&self, meus: &[Processo]) -> Result<(), Falha> {
        let eu = std::process::id();
        for p in meus {
            if p.morto
                && p.pai == eu
                && p.pid != self.filho.id()
                && let Some(pid) = numero_de(p)
            {
                match waitpid(Some(pid), WaitOptions::NOHANG) {
                    // ja' se olhou
                    Ok(_) | Err(Errno::CHILD) => {}
                    Err(e) => return Err(io::Error::from(e).into()),
                }
            }
        }
        Ok(())
    }

    /// Encerra a' forca tudo o que ainda esta' aberto.
    fn encerrar(&mut self) -> Result<(), Falha> {
        // um processo pode abrir outro enquanto se encerra; por isso, ate' nao sobrar nenhum
        for _ in 0..200 {
            let meus = self.meus()?;
            if meus.is_empty() {
                return Ok(());
            }
            for pid in meus.iter().filter(|p| !p.morto).filter_map(numero_de) {
                match kill_process(pid, Signal::KILL) {
                    // saiu neste meio tempo
                    Ok(()) | Err(Errno::SRCH) => {}
                    Err(e) => return Err(io::Error::from(e).into()),
                }
            }
            self.filho.try_wait()?;
            self.recolher(&meus)?;
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(Falha::Servidor("nao saiu a tempo".to_owned()))
    }

    /// A placa de video em que os processos mais desenharam, pelo endereco dela no computador.
    pub(crate) fn placa(&self) -> Result<String, Falha> {
        let mut placas = Placas::default();
        let mut abriu_nvidia = false;
        let meus = self.meus()?;
        for p in meus.iter().filter(|p| !p.morto) {
            let pasta = pasta_de(p.pid);
            let fd = pasta.join("fd");
            let Some(abertos) = se_ficou(&fd, fs::read_dir(&fd))? else {
                continue;
            };
            for aberto in abertos {
                let Some(aberto) = se_ficou(&fd, aberto)? else {
                    continue;
                };
                let Some(alvo) = se_ficou(&fd, fs::read_link(aberto.path()))? else {
                    continue;
                };
                if da_nvidia(&alvo) {
                    abriu_nvidia = true;
                } else if alvo.starts_with("/dev/dri")
                    && let Some(t) = do_proc(&pasta.join("fdinfo").join(aberto.file_name()))?
                {
                    placas.juntar(&t, &alvo);
                }
            }
        }
        if abriu_nvidia {
            placas.nvidia = na_nvidia()?
                .into_iter()
                .filter(|(_, pid)| meus.iter().any(|p| p.pid == *pid))
                .map(|(placa, _)| placa)
                .collect();
        }
        placas.qual()
    }
}

impl Drop for Grupo {
    fn drop(&mut self) {
        if let Err(e) = self.encerrar() {
            eprintln!("AVISO: pode ter ficado aberto um processo do programa medido: {e}");
            if self.filho.kill().is_ok() {
                drop(self.filho.wait());
            }
        }
    }
}

fn numero_de(p: &Processo) -> Option<Pid> {
    Pid::from_raw(i32::try_from(p.pid).ok()?)
}

/// A da NVIDIA com o programa dela nao passa pelo `/dev/dri`, nem diz quanto trabalhou.
fn da_nvidia(alvo: &Path) -> bool {
    alvo.to_str()
        .and_then(|a| a.strip_prefix("/dev/nvidia"))
        .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
}

/// Quem trabalha em cada placa da NVIDIA. Quem so' a abriu, para ver que placas ha', nao aparece.
fn na_nvidia() -> Result<Vec<(String, u32)>, Falha> {
    let mut comando = Command::new("nvidia-smi");
    comando.args(["-q", "-d", "PIDS"]);
    let r = prazo::rodar(&mut comando, Duration::from_secs(20))
        .map_err(|e| sistema("o programa abriu a placa da NVIDIA; nvidia-smi", e))?;
    if !r.status.success() {
        return Err(Falha::Servidor(format!("nvidia-smi: {}", r.status)));
    }
    ler_nvidia(&String::from_utf8_lossy(&r.stdout))
        .ok_or_else(|| Falha::Servidor("nao entendi o nvidia-smi".to_owned()))
}

/// O endereco de cada placa, escrito como no `fdinfo`, com cada processo dela.
fn ler_nvidia(texto: &str) -> Option<Vec<(String, u32)>> {
    let mut placa = None;
    let mut processos = None;
    for linha in texto.lines() {
        if let Some(endereco) = linha.strip_prefix("GPU ") {
            // aqui o dominio tem 8 algarismos, e la' tem 4
            placa = Some(endereco.trim().strip_prefix("0000")?.to_lowercase());
        }
        let (nome, valor) = linha.split_once(':').unwrap_or((linha, ""));
        match nome.trim() {
            "Processes" => {
                processos.get_or_insert_with(Vec::new);
            }
            "Process ID" => processos
                .as_mut()?
                .push((placa.clone()?, valor.trim().parse().ok()?)),
            _ => {}
        }
    }
    processos
}

/// Quem trabalhou menos que isto so' foi aberta: uma lista rolando por um segundo pede mais.
const MINIMO_NS: u64 = 2_000_000;
/// O mesmo nas Intel novas, que contam em voltas de um relogio de 19,2 MHz.
const MINIMO_CICLOS: u64 = 38_400;

/// O que uma placa de video trabalhou para um programa, na conta que o driver dela faz. Sem nenhuma das duas, ela nao conta.
#[derive(Debug, Default)]
struct Trabalho {
    ns: Option<u64>,
    ciclos: Option<u64>,
}

impl Trabalho {
    fn desenhou(&self) -> bool {
        match (self.ns, self.ciclos) {
            (Some(ns), _) => ns >= MINIMO_NS,
            (None, Some(ciclos)) => ciclos >= MINIMO_CICLOS,
            (None, None) => false,
        }
    }

    fn quanto(&self) -> Option<u64> {
        self.ns.or(self.ciclos)
    }
}

/// As placas de video que um programa abriu.
#[derive(Debug, Default)]
struct Placas {
    trabalho: BTreeMap<String, Trabalho>,
    vistos: BTreeSet<(String, String)>,
    /// As da NVIDIA em que ele trabalha: o driver dela nao diz quanto.
    nvidia: BTreeSet<String>,
}

impl Placas {
    /// Um arquivo do `fdinfo`: <https://docs.kernel.org/gpu/drm-usage-stats.html>. O mesmo cliente aparece em mais de um arquivo.
    /// `aberto` e' o caminho em `/dev/dri`, que vale de nome para a placa cujo driver nao escreve nada, como a nouveau.
    fn juntar(&mut self, texto: &str, aberto: &Path) {
        let campo = |nome: &str| {
            texto
                .lines()
                .filter_map(|l| l.split_once(':'))
                .find(|(n, _)| *n == nome)
                .map(|(_, v)| v.trim().to_owned())
        };
        let driver = campo("drm-driver");
        // a da AMD, parada, nao diz nada: as outras dizem zero
        let calada_e_parada = driver.as_deref() == Some("amdgpu");
        let placa = campo("drm-pdev")
            .or(driver)
            .unwrap_or_else(|| aberto.display().to_string());
        if let Some(cliente) = campo("drm-client-id")
            && !self.vistos.insert((placa.clone(), cliente))
        {
            return;
        }
        let soma = self.trabalho.entry(placa).or_default();
        if calada_e_parada {
            soma.ns.get_or_insert(0);
        }
        for (nome, valor) in texto.lines().filter_map(|l| l.split_once(':')) {
            let conta = if nome.starts_with("drm-cycles-") {
                &mut soma.ciclos
            } else if nome.starts_with("drm-engine-") && !nome.starts_with("drm-engine-capacity-") {
                &mut soma.ns
            } else {
                continue;
            };
            if let Some(Ok(v)) = valor.split_ascii_whitespace().next().map(str::parse::<u64>) {
                *conta.get_or_insert(0) += v;
            }
        }
    }

    /// So' diz a placa quando a conta nao deixa duvida: o nome errado sairia no resultado como certo.
    fn qual(&self) -> Result<String, Falha> {
        let desenharam: Vec<_> = self.trabalho.iter().filter(|(_, t)| t.desenhou()).collect();
        let todas_contam = self.trabalho.values().all(|t| t.quanto().is_some());
        // tempo e ciclo nao se comparam
        let mesma_conta = desenharam.iter().all(|(_, t)| t.ns.is_some())
            || desenharam.iter().all(|(_, t)| t.ns.is_none());
        if mesma_conta
            && todas_contam
            && self.nvidia.is_empty()
            && let Some((placa, _)) = desenharam.iter().max_by_key(|(_, t)| t.quanto())
        {
            return Ok((*placa).clone());
        }
        if self.trabalho.values().all(|t| t.quanto() == Some(0)) && self.nvidia.len() <= 1 {
            let qual = self.nvidia.first();
            return Ok(qual.map_or_else(|| SEM_PLACA.to_owned(), Clone::clone));
        }
        Err(Falha::Servidor(format!(
            "nao sei em que placa de video o programa desenha: {:?}, e da NVIDIA {:?}. Deixe so' uma, com a variavel VK_DRIVER_FILES",
            self.trabalho, self.nvidia
        )))
    }
}

x11rb::atom_manager! {
    Nomes: NomesCookie {
        _NET_CLIENT_LIST,
        _NET_ACTIVE_WINDOW,
        _NET_CLOSE_WINDOW,
        _NET_WM_NAME,
        _GTK_FRAME_EXTENTS,
    }
}

/// A ligacao com o X11, uma so' para o programa todo.
struct Mesa {
    x: RustConnection,
    raiz: u32,
    largura: i32,
    altura: i32,
    nomes: Nomes,
}

fn abrir_mesa() -> Result<Mesa, String> {
    // num Wayland o X11 tambem responde, mas as janelas nao estao nele
    if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
        return Err(
            "esta medida pede uma sessao X11, e esta e' Wayland: escolha a outra ao entrar"
                .to_owned(),
        );
    }
    let erro = |e: &dyn Display| format!("nao falei com o X11: {e}");
    let (x, qual) = x11rb::connect(None).map_err(|e| erro(&e))?;
    let nomes = Nomes::new(&x)
        .map_err(|e| erro(&e))?
        .reply()
        .map_err(|e| erro(&e))?;
    let (raiz, largura, altura) = x
        .setup()
        .roots
        .get(qual)
        .map(|t| (t.root, t.width_in_pixels, t.height_in_pixels))
        .ok_or_else(|| erro(&"sem tela"))?;
    Ok(Mesa {
        x,
        raiz,
        largura: largura.into(),
        altura: altura.into(),
        nomes,
    })
}

fn mesa() -> Result<&'static Mesa, Falha> {
    static MESA: OnceLock<Result<Mesa, String>> = OnceLock::new();
    MESA.get_or_init(abrir_mesa)
        .as_ref()
        .map_err(|e| Falha::Servidor(e.clone()))
}

fn pedir<T>(pedido: Result<T, ConnectionError>) -> Result<T, Falha> {
    pedido.map_err(|e| sistema("o X11 caiu", e))
}

/// `None`: a janela ja' se foi.
fn se_existe<T>(resposta: Result<T, ReplyError>) -> Result<Option<T>, Falha> {
    match resposta {
        Ok(r) => Ok(Some(r)),
        Err(ReplyError::X11Error(e))
            if matches!(e.error_kind, ErrorKind::Window | ErrorKind::Drawable) =>
        {
            Ok(None)
        }
        Err(ReplyError::X11Error(e)) => Err(sistema("o X11 recusou", format!("{e:?}"))),
        Err(e) => Err(sistema("o X11 caiu", e)),
    }
}

/// O valor de uma propriedade da janela: quantos bits tem cada parte, e os bytes. `None`: nao tem, ou a janela se foi.
fn propriedade(janela: u32, qual: Atom) -> Result<Option<(u8, Vec<u8>)>, Falha> {
    let x = &mesa()?.x;
    let r = pedir(x.get_property(false, janela, qual, AtomEnum::ANY, 0, 65_536))?.reply();
    Ok(se_existe(r)?
        .filter(|r| r.format != 0)
        .map(|r| (r.format, r.value)))
}

/// Uma propriedade que e' uma lista de numeros; quem nao a tem, tem a lista vazia.
fn numeros(janela: u32, qual: Atom) -> Result<Vec<u32>, Falha> {
    Ok(match propriedade(janela, qual)? {
        Some((32, v)) => {
            let (quatro, _) = v.as_chunks::<4>();
            quatro.iter().map(|n| u32::from_ne_bytes(*n)).collect()
        }
        _ => Vec::new(),
    })
}

fn da_frente() -> Result<Option<Janela>, Falha> {
    let m = mesa()?;
    Ok(numeros(m.raiz, m.nomes._NET_ACTIVE_WINDOW)?
        .first()
        // zero: nenhuma janela na frente
        .filter(|j| **j != 0)
        .map(|j| Janela(*j)))
}

/// O titulo da janela da frente, para dizer a quem mede o que atrapalhou. Nao vai para o arquivo.
pub(crate) fn quem_esta_na_frente() -> String {
    let titulo = || -> Result<Option<(u8, Vec<u8>)>, Falha> {
        match da_frente()? {
            Some(j) => propriedade(j.0, mesa()?.nomes._NET_WM_NAME),
            None => Ok(None),
        }
    };
    match titulo() {
        Ok(Some((_, letras))) => String::from_utf8_lossy(&letras).into_owned(),
        Ok(None) => "nenhuma janela com nome".to_owned(),
        Err(e) => e.to_string(),
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Janela(u32);

/// Onde a janela esta' na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Contorno {
    x: i32,
    y: i32,
    largura: i32,
    altura: i32,
}

impl Contorno {
    /// Sem a sombra, que o programa as vezes desenha dentro da propria janela: esquerda, direita, em cima e embaixo.
    fn sem_sombra(self, sombra: &[u32]) -> Self {
        let de = |i: usize| sombra.get(i).and_then(|v| i32::try_from(*v).ok());
        match (de(0), de(1), de(2), de(3)) {
            (Some(e), Some(d), Some(c), Some(b)) => Self {
                x: self.x + e,
                y: self.y + c,
                largura: self.largura - e - d,
                altura: self.altura - c - b,
            },
            _ => self,
        }
    }

    /// So' o que cabe na tela: o X11 nao fotografa fora dela.
    fn dentro_de(self, largura: i32, altura: i32) -> Self {
        let (x, y) = (self.x.max(0), self.y.max(0));
        Self {
            x,
            y,
            largura: (self.x + self.largura).min(largura) - x,
            altura: (self.y + self.altura).min(altura) - y,
        }
    }
}

fn sumiu() -> Falha {
    Falha::Servidor("a janela sumiu".to_owned())
}

impl Janela {
    fn processo(self) -> Result<Option<u32>, Falha> {
        let de_quem = ClientIdSpec {
            client: self.0,
            mask: ClientIdMask::LOCAL_CLIENT_PID,
        };
        let r = pedir(mesa()?.x.res_query_client_ids(&[de_quem]))?.reply();
        Ok(se_existe(r)?.and_then(|r| r.ids.first()?.value.first().copied()))
    }

    fn contorno(self) -> Result<Option<Contorno>, Falha> {
        let m = mesa()?;
        let tamanho = pedir(m.x.get_geometry(self.0))?;
        let lugar = pedir(m.x.translate_coordinates(self.0, m.raiz, 0, 0))?;
        let (Some(t), Some(l)) = (se_existe(tamanho.reply())?, se_existe(lugar.reply())?) else {
            return Ok(None);
        };
        let tudo = Contorno {
            x: l.dst_x.into(),
            y: l.dst_y.into(),
            largura: t.width.into(),
            altura: t.height.into(),
        };
        let sombra = numeros(self.0, m.nomes._GTK_FRAME_EXTENTS)?;
        Ok(Some(tudo.sem_sombra(&sombra)))
    }

    fn visivel(self) -> Result<Option<bool>, Falha> {
        let r = pedir(mesa()?.x.get_window_attributes(self.0))?.reply();
        Ok(se_existe(r)?.map(|a| a.map_state == MapState::VIEWABLE))
    }

    /// Minimizada ou coberta ainda existe; fechada, nao.
    pub(crate) fn existe(self) -> bool {
        // sem resposta do X11, a proxima pergunta que precisar dela diz o motivo
        matches!(self.visivel(), Ok(Some(_)))
    }

    fn na_tela(self) -> Result<bool, Falha> {
        if self.visivel()? != Some(true) {
            return Ok(false);
        }
        Ok(self
            .contorno()?
            .is_some_and(|c| c.largura >= MENOR.0 && c.altura >= MENOR.1))
    }

    fn pedir_para_fechar(self) -> Result<(), Falha> {
        let m = mesa()?;
        // a hora zero e' "agora", e o 2 diz que foi a pessoa que pediu
        let dados = [0_u32, 2, 0, 0, 0];
        let recado = ClientMessageEvent::new(32, self.0, m.nomes._NET_CLOSE_WINDOW, dados);
        let a_quem = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        pedir(m.x.send_event(false, m.raiz, a_quem, recado))?;
        pedir(m.x.flush())
    }

    /// O que a tela mostra no lugar da janela, em tons de cinza, um ponto sim e um nao para cada lado.
    pub(crate) fn fotografar(self) -> Result<Foto, Falha> {
        let m = mesa()?;
        let c = self
            .contorno()?
            .ok_or_else(sumiu)?
            .dentro_de(m.largura, m.altura);
        let (Ok(x), Ok(y), Ok(largura), Ok(altura)) = (
            i16::try_from(c.x),
            i16::try_from(c.y),
            u16::try_from(c.largura),
            u16::try_from(c.altura),
        ) else {
            return Err(sumiu());
        };
        if largura < 2 || altura < 2 {
            return Err(sumiu());
        }
        // da tela, e nao da janela: e' o que a pessoa ve, com o que estiver por cima
        let formato = ImageFormat::Z_PIXMAP;
        let imagem = pedir(m.x.get_image(formato, m.raiz, x, y, largura, altura, u32::MAX))?
            .reply()
            .map_err(|e| sistema("nao fotografei a janela", e))?;
        let (pontos, sobra) = imagem.data.as_chunks::<4>();
        if !sobra.is_empty() || pontos.len() != usize::from(largura) * usize::from(altura) {
            return Err(Falha::Servidor(format!(
                "a tela tem de ter 32 bits por ponto; esta tem {} de cor",
                imagem.depth
            )));
        }
        Ok(Foto::de(pontos, largura.into()))
    }

    /// A tela em que a janela esta'.
    pub(crate) fn tela(self) -> Result<Tela, Falha> {
        let m = mesa()?;
        let c = self.contorno()?.ok_or_else(sumiu)?;
        let (x, y) = (c.x + c.largura / 2, c.y + c.altura / 2);
        let recusou = |e: ReplyError| sistema("nao sei em que tela a janela esta'", e);
        let telas = pedir(m.x.randr_get_screen_resources_current(m.raiz))?
            .reply()
            .map_err(recusou)?;
        for qual in &telas.crtcs {
            let t = pedir(m.x.randr_get_crtc_info(*qual, telas.config_timestamp))?
                .reply()
                .map_err(recusou)?;
            let Some(modo) = telas.modes.iter().find(|m| m.id == t.mode) else {
                // desligada
                continue;
            };
            let (esquerda, cima) = (i32::from(t.x), i32::from(t.y));
            if (esquerda..esquerda + i32::from(t.width)).contains(&x)
                && (cima..cima + i32::from(t.height)).contains(&y)
            {
                return Ok(Tela {
                    largura: t.width.into(),
                    altura: t.height.into(),
                    por_segundo: por_segundo(modo.dot_clock, modo.htotal, modo.vtotal),
                    escala: escala()?,
                    placa: placa_da_tela(Path::new("/sys/class/drm"))?,
                    ..Tela::default()
                });
            }
        }
        Err(Falha::Servidor(
            "nao sei em que tela a janela esta'".to_owned(),
        ))
    }
}

/// Quantas vezes por segundo a tela se renova. Zero: ela nao diz, como a de mentira do Xvfb.
fn por_segundo(pontos_por_segundo: u32, largura: u16, altura: u16) -> u32 {
    let pontos = u32::from(largura) * u32::from(altura);
    if pontos == 0 {
        return 0;
    }
    pontos_por_segundo.saturating_add(pontos / 2) / pontos
}

/// Em porcento.
fn escala() -> Result<u32, Falha> {
    let ajustes = propriedade(mesa()?.raiz, AtomEnum::RESOURCE_MANAGER.into())?;
    ajustes.map_or(Ok(100), |(_, t)| ler_escala(&String::from_utf8_lossy(&t)))
}

/// Quem nunca aumentou nada nao tem o valor, e a escala e' a normal.
fn ler_escala(ajustes: &str) -> Result<u32, Falha> {
    let Some(dita) = ajustes.lines().find_map(|l| l.strip_prefix("Xft.dpi:")) else {
        return Ok(100);
    };
    let inteiro = dita.split_once('.').map_or(dita, |(i, _)| i).trim();
    match inteiro.parse::<u32>() {
        Ok(dpi) if dpi > 0 => Ok(dpi.saturating_mul(100) / 96),
        _ => Err(Falha::Servidor(format!(
            "nao entendi a escala da tela: Xft.dpi{dita}"
        ))),
    }
}

/// O nome da placa de video em que a tela esta' ligada; com mais de uma tela em placas diferentes, todas.
fn placa_da_tela(pasta: &Path) -> Result<String, Falha> {
    let saidas = match fs::read_dir(pasta) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(SEM_PLACA.to_owned()),
        Err(e) => return Err(e.into()),
    };
    let mut nomes = BTreeSet::new();
    for saida in saidas {
        // cada saida de video de cada placa e' uma pasta, como `card1-eDP-1`
        let saida = saida?.path();
        let diz = |arquivo: &str, valor: &str| match fs::read_to_string(saida.join(arquivo)) {
            Ok(t) => Ok(t.trim() == valor),
            // a pasta tem tambem a placa e o numero da versao, que nao sao saidas
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                Ok(false)
            }
            Err(e) => Err(sistema("nao li em que placa a tela esta'", e)),
        };
        if diz("status", "connected")? && diz("enabled", "enabled")? {
            let da_placa = saida.join("device/device");
            let numero = |arquivo: &str| {
                let arquivo = da_placa.join(arquivo);
                let lido = se_ficou(&arquivo, fs::read_to_string(&arquivo))?;
                Ok::<_, Falha>(lido.map(|t| t.trim().trim_start_matches("0x").to_lowercase()))
            };
            nomes.insert(match (numero("vendor")?, numero("device")?) {
                (Some(fabrica), Some(modelo)) => nome_da_placa(&fabrica, &modelo),
                // de maquina virtual, ou de processador que traz a placa dentro: vai o nome da saida
                _ => saida
                    .file_name()
                    .map_or_else(String::new, |n: &OsStr| n.to_string_lossy().into_owned()),
            });
        }
    }
    if nomes.is_empty() {
        return Ok(SEM_PLACA.to_owned());
    }
    Ok(nomes.into_iter().collect::<Vec<_>>().join(" e "))
}

fn nome_da_placa(fabrica: &str, modelo: &str) -> String {
    ["/usr/share/misc/pci.ids", "/usr/share/hwdata/pci.ids"]
        .iter()
        .filter_map(|lista| fs::read(lista).ok())
        .find_map(|l| na_lista(&String::from_utf8_lossy(&l), fabrica, modelo))
        // sem a lista de nomes vao os numeros, que dizem a mesma coisa
        .unwrap_or_else(|| format!("{fabrica}:{modelo}"))
}

/// Na lista, o fabricante fica na margem, e os modelos dele, abaixo, com uma tabulacao.
fn na_lista(lista: &str, fabrica: &str, modelo: &str) -> Option<String> {
    let mut linhas = lista.lines();
    let marca = linhas.find_map(|l| l.strip_prefix(fabrica)?.strip_prefix("  "))?;
    let nome = linhas
        .take_while(|l| l.starts_with(['\t', '#']))
        .find_map(|l| {
            l.strip_prefix('\t')?
                .strip_prefix(modelo)?
                .strip_prefix("  ")
        })?;
    Some(format!("{marca} {nome}"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod testes {
    use super::*;

    #[test]
    fn le_o_processo_com_qualquer_nome() {
        let linha = "4242 (a) b (c) Z 17 1 1 0 -1 4194560 9 8 7 6 50 20 3 2 20 0 1 0 98765 1 2";
        assert_eq!(
            ler_processo(linha),
            Some(Processo {
                pid: 4242,
                pai: 17,
                morto: true,
                tiques: 75,
                nasceu: 98765
            })
        );
        assert_eq!(ler_processo("4242 (sh) S 17"), None);
        let eu = processo(std::process::id()).unwrap().unwrap();
        assert!(!eu.morto && eu.pai > 0);
        assert!(processo(u32::MAX).unwrap().is_none());
    }

    #[test]
    fn a_memoria_e_a_do_programa() {
        let s = "VmRSS:\t   9000 kB\nRssAnon:\t    1500 kB\nRssFile:\t 7500 kB\n";
        assert_eq!(ler_memoria(s), Some(1_500 * 1024));
        assert_eq!(ler_memoria("State:\tZ (zombie)\n"), None);
    }

    /// Solto o grupo, nem quem perdeu o pai pode sobrar.
    #[test]
    #[ignore = "sozinho: o grupo conta todo filho novo do processo de teste"]
    fn leva_embora_ate_quem_perdeu_o_pai() {
        // o do meio sai logo, e o `sleep` dele fica sem pai
        let mut comando = Command::new("sh");
        let g = Grupo::abrir(comando.args(["-c", "(sleep 61 &); exec sleep 62"])).unwrap();
        let dorme = |p: &Processo| {
            let linha = do_proc(&pasta_de(p.pid).join("cmdline")).unwrap();
            linha.is_some_and(|l| l.starts_with("sleep\0"))
        };
        let ate = Instant::now() + Duration::from_secs(10);
        let os_dois = loop {
            let vivos: Vec<Processo> = g.meus().unwrap().into_iter().filter(dorme).collect();
            if vivos.len() == 2 || Instant::now() > ate {
                break vivos;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(os_dois.len(), 2);
        assert!(g.consumo().unwrap().memoria > 0);
        drop(g);
        for p in os_dois {
            assert_eq!(processo(p.pid).unwrap(), None);
        }
    }

    #[test]
    #[ignore = "sozinho: o grupo conta todo filho novo do processo de teste"]
    fn o_processador_gasto_aparece() {
        let g = Grupo::abrir(Command::new("sh").args(["-c", "while :; do :; done"])).unwrap();
        std::thread::sleep(Duration::from_millis(500));
        let gasto = g.consumo().unwrap().processador_ms;
        assert!((50..=700).contains(&gasto), "{gasto}");
    }

    #[test]
    fn a_placa_e_a_que_mais_trabalhou() {
        let intel = "drm-driver:\ti915\ndrm-client-id:\t7\ndrm-pdev:\t0000:00:02.0\ndrm-engine-render:\t9000000 ns\n\
                     drm-engine-capacity-video:\t2\n";
        let amd = "drm-driver:\tamdgpu\ndrm-client-id:\t3\ndrm-pdev:\t0000:03:00.0\ndrm-engine-gfx:\t5000000 ns\n\
                   drm-engine-dma:\t1000000 ns\n";
        let com = |textos: &[&str], nvidia: &[&str]| {
            let mut p = Placas {
                nvidia: nvidia.iter().map(|n| (*n).to_owned()).collect(),
                ..Placas::default()
            };
            for t in textos {
                p.juntar(t, Path::new("/dev/dri/renderD129"));
            }
            p.qual().map_err(|e| e.to_string())
        };
        let sozinha = ["0000:01:00.0"];
        let qual = |textos: &[&str], nvidia: bool| com(textos, &sozinha[..usize::from(nvidia)]);
        assert_eq!(qual(&[intel, amd], false).unwrap(), "0000:00:02.0");
        // nas duas, e a da NVIDIA nao diz quanto
        assert!(qual(&[intel], true).is_err());
        // o mesmo cliente em dois arquivos conta uma vez
        assert_eq!(qual(&[amd, amd, intel], false).unwrap(), "0000:00:02.0");
        // aberta, mas sem trabalhar: quem desenhou foi a outra, ou o processador
        let parada = intel.replace("9000000", "0");
        assert_eq!(qual(&[&parada, amd], false).unwrap(), "0000:03:00.0");
        assert_eq!(qual(&[&parada], true).unwrap(), sozinha[0]);
        assert_eq!(qual(&[&parada], false).unwrap(), SEM_PLACA);
        assert_eq!(qual(&[], false).unwrap(), SEM_PLACA);
        // a da AMD parada nao diz nada
        let amd_parada = "drm-driver:\tamdgpu\ndrm-client-id:\t3\ndrm-pdev:\t0000:03:00.0\n";
        assert_eq!(qual(&[amd_parada], true).unwrap(), sozinha[0]);
        assert_eq!(qual(&[amd_parada], false).unwrap(), SEM_PLACA);
        // em ciclos, sozinha, a Intel nova serve; contra outra que conta em tempo, nao se sabe
        let nova = "drm-driver:\txe\ndrm-client-id:\t5\ndrm-pdev:\t0000:00:02.0\ndrm-cycles-rcs:\t90000\n\
                    drm-total-cycles-rcs:\t7655183225\n";
        assert_eq!(qual(&[nova, amd_parada], false).unwrap(), "0000:00:02.0");
        assert!(qual(&[nova, amd], false).is_err());
        // a que nao conta quanto trabalha pode ter sido so' aberta, e a que mal trabalhou tambem
        let calada = "pos:\t0\nflags:\t02100002\n";
        let quase_nada = intel.replace("9000000", "1");
        for duvida in [calada, &quase_nada] {
            assert!(qual(&[duvida], true).is_err());
            assert!(qual(&[duvida], false).is_err());
        }
        assert!(qual(&[calada, amd], false).is_err());
        let uma = "GPU 00000000:01:00.0\n    Processes\n        Process ID                        : 5880\n\
                   \x20           Type                          : G\n        Process ID                        : 12\n";
        let na = |placa: &str, pid| (placa.to_owned(), pid);
        assert_eq!(
            ler_nvidia(uma),
            Some(vec![na("0000:01:00.0", 5880), na("0000:01:00.0", 12)])
        );
        let duas = format!("{uma}{}", uma.replace(":01:", ":0A:"));
        assert_eq!(ler_nvidia(&duas).unwrap()[2], na("0000:0a:00.0", 5880));
        assert!(com(&[], &["0000:01:00.0", "0000:0a:00.0"]).is_err());
        let nenhum = "GPU 00000000:01:00.0\n    Processes                             : None\n";
        assert_eq!(ler_nvidia(nenhum), Some(Vec::new()));
        assert_eq!(ler_nvidia("outra coisa\n"), None);
        assert!(da_nvidia(Path::new("/dev/nvidia0")));
        assert!(!da_nvidia(Path::new("/dev/nvidiactl")));
    }

    #[test]
    fn a_foto_nao_sai_da_tela_nem_pega_a_sombra() {
        let c = Contorno {
            x: -10,
            y: 20,
            largura: 1000,
            altura: 800,
        };
        let sem = c.sem_sombra(&[10, 10, 5, 15]);
        assert_eq!((sem.x, sem.y, sem.largura, sem.altura), (0, 25, 980, 780));
        assert_eq!(c.sem_sombra(&[]), c);
        let d = c.dentro_de(900, 600);
        assert_eq!((d.x, d.y, d.largura, d.altura), (0, 20, 900, 580));
    }

    #[test]
    fn a_placa_da_tela_se_le_ou_da_erro() {
        let pasta = tempfile::tempdir().unwrap();
        let raiz = pasta.path();
        assert_eq!(placa_da_tela(&raiz.join("nao ha'")).unwrap(), SEM_PLACA);
        fs::write(raiz.join("version"), "drm 1.1.0 20060810\n").unwrap();
        fs::create_dir(raiz.join("card1")).unwrap();
        assert_eq!(placa_da_tela(raiz).unwrap(), SEM_PLACA);
        let saida = |nome: &str, ligada: &str| {
            let s = raiz.join(nome);
            fs::create_dir(&s).unwrap();
            fs::write(s.join("status"), format!("{ligada}\n")).unwrap();
            fs::write(s.join("enabled"), "enabled\n").unwrap();
        };
        saida("card1-HDMI-A-1", "disconnected");
        assert_eq!(placa_da_tela(raiz).unwrap(), SEM_PLACA);
        saida("card1-eDP-1", "connected");
        assert_eq!(placa_da_tela(raiz).unwrap(), "card1-eDP-1");
        let fabrica = raiz.join("card1-eDP-1/device/device/vendor");
        fs::create_dir_all(&fabrica).unwrap();
        assert!(placa_da_tela(raiz).is_err());
        fs::remove_dir(&fabrica).unwrap();
        // o que nao se deixa ler nao e' "desligada"
        fs::create_dir_all(raiz.join("card2-DP-1/status")).unwrap();
        assert!(placa_da_tela(raiz).is_err());
    }

    #[test]
    fn le_a_tela_e_o_nome_da_placa() {
        assert_eq!(por_segundo(148_500_000, 2200, 1125), 60);
        assert_eq!(por_segundo(0, 2200, 1125), 0);
        assert_eq!(por_segundo(1, 0, 0), 0);
        let ajustes = "*customization:\t-color\nXft.dpi:\t144\n";
        assert_eq!(ler_escala(ajustes).unwrap(), 150);
        assert_eq!(ler_escala("Xft.dpi:\t144.5\n").unwrap(), 150);
        assert_eq!(ler_escala("Xft.antialias:\t1\n").unwrap(), 100);
        assert!(ler_escala("Xft.dpi:\tgrande\n").is_err());
        assert!(ler_escala("Xft.dpi:\t0\n").is_err());
        let lista = "1002  AMD\n\t46a6  Outra\n8086  Intel Corporation\n# nota\n\t1234  Uma\n\t\t46a6  Parte\n\
                     \t46a6  Iris Xe\n10de  NVIDIA\n";
        assert_eq!(
            na_lista(lista, "8086", "46a6").as_deref(),
            Some("Intel Corporation Iris Xe")
        );
        assert_eq!(na_lista(lista, "8086", "9999"), None);
        assert_eq!(na_lista(lista, "10de", "46a6"), None);
    }
}
