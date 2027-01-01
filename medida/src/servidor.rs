// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Abre, mede e fecha um servidor. So' fecha o que abriu.

use std::fs::File;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::pedido::Cliente;
use crate::{Falha, prazo};

const ESPERA_ABRIR: Duration = Duration::from_secs(120);
/// No Windows, conectar numa porta que ainda nao abriu so' tenta de novo meio segundo depois. Desistir logo e tentar outra vez e'
/// o que mostra o instante em que ela abre.
const TENTATIVA: Duration = Duration::from_millis(5);
const PRAZO_PRENDER: Duration = Duration::from_secs(60);
const ENTRE_OLHADAS: Duration = Duration::from_millis(50);

/// Uma implementacao a medir.
#[derive(Debug, Clone)]
pub struct Programa {
    pub nome: String,
    pub exe: PathBuf,
    /// Alem de `--porta` e `--dados`.
    pub argumentos: Vec<String>,
    /// O nome do arquivo do banco na pasta de dados.
    pub banco: String,
}

#[derive(Debug)]
pub struct Servidor {
    filho: Child,
    pub base: String,
    /// Entre pedir ao sistema para abrir o programa e a primeira resposta certa.
    pub partida: Duration,
}

impl Servidor {
    pub fn abrir(programa: &Programa, dados: &Path, um_nucleo: bool) -> Result<Self, Falha> {
        let endereco = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
        let porta = endereco.port();
        let recados = dados.with_extension("saida.txt");
        let inicio = Instant::now();
        let filho = Command::new(&programa.exe)
            .args(&programa.argumentos)
            .arg("--porta")
            .arg(porta.to_string())
            .arg("--dados")
            .arg(dados)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(File::create(&recados)?)
            .spawn()
            .map_err(|e| Falha::Servidor(format!("{}: {e}", programa.exe.display())))?;
        let mut s = Self {
            filho,
            base: format!("http://127.0.0.1:{porta}"),
            partida: Duration::ZERO,
        };
        let cliente = Cliente::novo(&s.base);
        loop {
            if TcpStream::connect_timeout(&endereco, TENTATIVA).is_ok()
                && cliente.ler("/saude").is_ok_and(|r| r.status == 200)
            {
                break;
            }
            let saiu = s.filho.try_wait()?;
            if saiu.is_some() || inicio.elapsed() > ESPERA_ABRIR {
                let recado = std::fs::read_to_string(&recados).unwrap_or_default(); // CALADO-OK: o erro abaixo ja' diz que nao abriu
                return Err(Falha::Servidor(format!(
                    "{} nao abriu ({saiu:?}): {recado}",
                    programa.nome
                )));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        s.partida = inicio.elapsed();
        if um_nucleo {
            prender(s.pid())?;
        }
        Ok(s)
    }

    #[must_use]
    pub fn pid(&self) -> u32 {
        self.filho.id()
    }
}

impl Drop for Servidor {
    fn drop(&mut self) {
        // ja' ter saido nao e' problema: o que importa e' nao sobrar aberto
        drop(self.filho.kill());
        drop(self.filho.wait());
    }
}

/// Deixa o servidor inteiro num nucleo so'. O sistema faz isso de fora, igual para qualquer linguagem.
fn prender(pid: u32) -> Result<(), Falha> {
    let mut comando = if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command"]);
        c.arg(format!(
            "$p = Get-Process -Id {pid} -ErrorAction Stop; $p.ProcessorAffinity = 1; if ((Get-Process -Id {pid}).ProcessorAffinity -ne 1) {{ exit 1 }}"
        ));
        c
    } else {
        let mut c = Command::new("taskset");
        c.args(["-a", "-c", "-p", "0", &pid.to_string()]);
        c
    };
    let saida = prazo::rodar(&mut comando, PRAZO_PRENDER)?;
    if saida.status.success() {
        Ok(())
    } else {
        Err(Falha::Servidor(format!(
            "nao consegui limitar a um nucleo: {}",
            String::from_utf8_lossy(&saida.stderr)
        )))
    }
}

/// O que o processo usava num instante.
#[derive(Debug, Clone, Copy, Default)]
pub struct Consumo {
    pub memoria: u64,
    pub processador_ms: u64,
}

pub fn consumo(pid: u32) -> Result<Consumo, Falha> {
    olhar(&mut System::new()?, pid)
        .ok_or_else(|| Falha::Servidor("o servidor fechou no meio da medida".to_owned()))
}

fn olhar(sistema: &mut System, pid: u32) -> Option<Consumo> {
    let pid = Pid::from_u32(pid);
    sistema.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );
    sistema.process(pid).map(|p| Consumo {
        memoria: p.memory(),
        processador_ms: p.accumulated_cpu_time(),
    })
}

/// Olha a memoria de 50 em 50 ms, em outra linha de execucao, e guarda a maior.
#[derive(Debug)]
pub struct Vigia {
    parar: Arc<AtomicBool>,
    pico: Arc<AtomicU64>,
    linha: Option<JoinHandle<()>>,
}

impl Vigia {
    pub fn de(pid: u32) -> Result<Self, Falha> {
        let mut sistema = System::new()?;
        let parar = Arc::new(AtomicBool::new(false));
        let pico = Arc::new(AtomicU64::new(0));
        let linha = std::thread::spawn({
            let (parar, pico) = (Arc::clone(&parar), Arc::clone(&pico));
            move || {
                while !parar.load(Ordering::Relaxed) {
                    if let Some(c) = olhar(&mut sistema, pid) {
                        pico.fetch_max(c.memoria, Ordering::Relaxed);
                    }
                    std::thread::sleep(ENTRE_OLHADAS);
                }
            }
        });
        Ok(Self {
            parar,
            pico,
            linha: Some(linha),
        })
    }

    /// A maior memoria vista ate' agora, em bytes.
    #[must_use]
    pub fn pico(&self) -> u64 {
        self.pico.load(Ordering::Relaxed)
    }
}

impl Drop for Vigia {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        if let Some(l) = self.linha.take() {
            drop(l.join());
        }
    }
}
