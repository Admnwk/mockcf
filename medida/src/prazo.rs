// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Roda outro programa com prazo: quem nao responde e' fechado, e nao pendura a medida.

use std::io::{Error, ErrorKind, Read};
use std::process::{Command, Output, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub fn rodar(comando: &mut Command, prazo: Duration) -> Result<Output, Error> {
    let mut filho = comando
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // lidos em paralelo: um cano cheio pararia o programa
    let (saida, erros) = (ler(filho.stdout.take()), ler(filho.stderr.take()));
    let inicio = Instant::now();
    let status = loop {
        if let Some(s) = filho.try_wait()? {
            break s;
        }
        if inicio.elapsed() > prazo {
            filho.kill()?;
            filho.wait()?;
            return Err(Error::new(
                ErrorKind::TimedOut,
                format!(
                    "{} passou de {} s",
                    comando.get_program().display(),
                    prazo.as_secs()
                ),
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    Ok(Output {
        status,
        stdout: juntar(saida)?,
        stderr: juntar(erros)?,
    })
}

type Leitura = JoinHandle<Result<Vec<u8>, Error>>;

fn ler(cano: Option<impl Read + Send + 'static>) -> Leitura {
    std::thread::spawn(move || {
        let mut v = Vec::new();
        if let Some(mut c) = cano {
            c.read_to_end(&mut v)?;
        }
        Ok(v)
    })
}

fn juntar(l: Leitura) -> Result<Vec<u8>, Error> {
    l.join()
        .unwrap_or_else(|_| Err(Error::other("a leitura da saida caiu")))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn quem_nao_termina_sai_com_erro_no_prazo() {
        let mut lento = if cfg!(windows) {
            let mut c = Command::new("ping");
            c.args(["-n", "30", "127.0.0.1"]);
            c
        } else {
            let mut c = Command::new("sleep");
            c.arg("30");
            c
        };
        let inicio = Instant::now();
        let r = rodar(&mut lento, Duration::from_millis(200));
        assert!(r.is_err_and(|e| e.kind() == ErrorKind::TimedOut));
        assert!(inicio.elapsed() < Duration::from_secs(10));
    }
}
