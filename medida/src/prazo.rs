// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Roda outro programa com prazo: quem nao responde e' fechado, e nao pendura a medida.

use std::io::{Error, ErrorKind, Read};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{Receiver, channel};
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
            return Err(passou(comando, prazo));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    Ok(Output {
        status,
        stdout: juntar(&saida, prazo.saturating_sub(inicio.elapsed()))
            .ok_or_else(|| passou(comando, prazo))??,
        stderr: juntar(&erros, prazo.saturating_sub(inicio.elapsed()))
            .ok_or_else(|| passou(comando, prazo))??,
    })
}

fn passou(comando: &Command, prazo: Duration) -> Error {
    let programa = comando.get_program().display();
    Error::new(
        ErrorKind::TimedOut,
        format!("{programa} passou de {} s", prazo.as_secs()),
    )
}

type Leitura = Receiver<Result<Vec<u8>, Error>>;

fn ler(cano: Option<impl Read + Send + 'static>) -> Leitura {
    let (manda, recebe) = channel();
    std::thread::spawn(move || {
        let mut v = Vec::new();
        let lido = cano.map_or(Ok(0), |mut c| c.read_to_end(&mut v));
        // quem esperava ja' desistiu: nao ha' a quem entregar
        drop(manda.send(lido.map(|_| v)));
    });
    recebe
}

/// `None`: o cano continua aberto depois do prazo, na mao de um processo que o programa deixou para tras.
fn juntar(l: &Leitura, resto: Duration) -> Option<Result<Vec<u8>, Error>> {
    l.recv_timeout(resto.max(Duration::from_millis(100))).ok()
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

    #[test]
    fn quem_deixa_um_filho_com_a_saida_aberta_nao_pendura() {
        let mut comando = if cfg!(windows) {
            let mut c = Command::new("cmd");
            c.args(["/c", "start", "/b", "ping", "-n", "12", "127.0.0.1"]);
            c
        } else {
            let mut c = Command::new("sh");
            c.args(["-c", "sleep 12 &"]);
            c
        };
        let inicio = Instant::now();
        let r = rodar(&mut comando, Duration::from_millis(500));
        assert!(r.is_err_and(|e| e.kind() == ErrorKind::TimedOut));
        assert!(inicio.elapsed() < Duration::from_secs(8));
    }
}
