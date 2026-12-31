// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O registro do servidor, em `mockcf.log`, na pasta de dados: e' la' que se acha o numero do erro mostrado na tela, depois
//! que o console ja' se fechou. Cheio, vira `mockcf.1.log`, e comeca outro.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::fmt::writer::MakeWriterExt as _;

const MAXIMO: u64 = 1024 * 1024;

struct Registro {
    arquivo: PathBuf,
    aberto: File,
    tamanho: u64,
    maximo: u64,
}

impl Registro {
    fn abrir(arquivo: PathBuf, maximo: u64) -> io::Result<Self> {
        let aberto = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&arquivo)?;
        Ok(Self {
            tamanho: aberto.metadata()?.len(),
            arquivo,
            aberto,
            maximo,
        })
    }

    /// Outro programa na mesma pasta pode ter virado antes: entao o arquivo de agora e' novo, e virar de novo poria o quase
    /// vazio por cima do que acabou de ser guardado.
    fn virar(&mut self) -> io::Result<()> {
        // um por vez: entre olhar o tamanho e trocar o nome, o outro nao vira
        let vez = File::create(self.arquivo.with_extension("log.trava"))?;
        vez.lock()?;
        let cheio = match fs::metadata(&self.arquivo) {
            Ok(m) => m.len() >= self.maximo,
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(e),
        };
        if cheio {
            fs::rename(&self.arquivo, self.arquivo.with_extension("1.log"))?;
        }
        *self = Self::abrir(self.arquivo.clone(), self.maximo)?;
        Ok(())
    }
}

impl Write for Registro {
    fn write(&mut self, linha: &[u8]) -> io::Result<usize> {
        if self.tamanho >= self.maximo
            && let Err(e) = self.virar()
        {
            // outro programa segura o arquivo: segue no mesmo, e tenta de novo depois de mais um tanto
            eprintln!("mockcf: nao virei o registro: {e}");
            self.tamanho = 0;
        }
        let escritos = self.aberto.write(linha)?;
        self.tamanho += escritos as u64;
        Ok(escritos)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.aberto.flush()
    }
}

/// Liga o registro no console e no arquivo. Sem o arquivo, o programa segue so' com o console, e diz por que.
pub(crate) fn ligar(pasta: &Path) {
    let filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn,mockcf=info".into());
    let base = tracing_subscriber::fmt()
        .with_env_filter(filtro)
        .with_ansi(false)
        // a hora deste computador, com o fuso escrito
        .with_timer(ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f %:z".to_owned()));
    match Registro::abrir(pasta.join("mockcf.log"), MAXIMO) {
        Ok(r) => base.with_writer(io::stderr.and(Mutex::new(r))).init(),
        Err(e) => {
            base.with_writer(io::stderr).init();
            tracing::error!("nao abri o mockcf.log: {e}");
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cheio_ele_vira_e_guarda_so_o_anterior() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("mockcf.log");
        let mut r = Registro::abrir(arquivo.clone(), 10).unwrap();
        for linha in ["primeira 1\n", "segunda 22\n", "terceira 3\n"] {
            r.write_all(linha.as_bytes()).unwrap();
        }
        drop(r);
        assert_eq!(fs::read_to_string(&arquivo).unwrap(), "terceira 3\n");
        assert_eq!(
            fs::read_to_string(pasta.path().join("mockcf.1.log")).unwrap(),
            "segunda 22\n"
        );
        // reaberto, continua de onde estava
        let mut r = Registro::abrir(arquivo.clone(), 1000).unwrap();
        r.write_all(b"quarta\n").unwrap();
        assert_eq!(
            fs::read_to_string(&arquivo).unwrap(),
            "terceira 3\nquarta\n"
        );
    }

    #[test]
    fn dois_programas_viram_uma_vez_so() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("mockcf.log");
        let mut a = Registro::abrir(arquivo.clone(), 20).unwrap();
        let mut b = Registro::abrir(arquivo.clone(), 20).unwrap();
        for linha in ["a 1234567\n", "a 2345678\n"] {
            a.write_all(linha.as_bytes()).unwrap();
            b.write_all(linha.replace('a', "b").as_bytes()).unwrap();
        }
        a.write_all(b"a nova\n").unwrap();
        b.write_all(b"b nova\n").unwrap();
        assert_eq!(
            fs::read_to_string(pasta.path().join("mockcf.1.log")).unwrap(),
            "a 1234567\nb 1234567\na 2345678\nb 2345678\n"
        );
        assert_eq!(fs::read_to_string(&arquivo).unwrap(), "a nova\nb nova\n");
    }
}
