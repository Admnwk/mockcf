// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Uma pessoa usando o servidor: uma conexao, um pedido de cada vez. Direto no soquete, para o tempo medido ser o do servidor e
//! nao o de uma biblioteca.

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Error, ErrorKind, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::Falha;

const LIMITE: Duration = Duration::from_secs(30);
/// Nenhuma resposta do cadastro chega perto disto.
const MAIOR_CORPO: usize = 64 * 1024 * 1024;

#[derive(Debug)]
pub struct Cliente {
    servidor: String,
    /// Fica aberta de um pedido para o outro. Depois de qualquer erro, o pedido seguinte abre outra.
    conexao: RefCell<Option<BufReader<TcpStream>>>,
}

#[derive(Debug, Clone)]
pub struct Resposta {
    pub status: u16,
    pub corpo: Vec<u8>,
    /// Do envio do pedido ate' o ultimo byte da resposta.
    pub tempo: Duration,
}

impl Cliente {
    /// `base`: `http://127.0.0.1:PORTA`.
    #[must_use]
    pub fn novo(base: &str) -> Self {
        Self {
            servidor: base.trim_start_matches("http://").to_owned(),
            conexao: RefCell::new(None),
        }
    }

    pub fn ler(&self, rota: &str) -> Result<Resposta, Falha> {
        self.pedir("GET", rota, None)
    }

    pub fn pedir(&self, metodo: &str, rota: &str, corpo: Option<&str>) -> Result<Resposta, Falha> {
        let servidor = &self.servidor;
        let mut pedido =
            format!("{metodo} /api/v1{rota} HTTP/1.1\r\nhost: {servidor}\r\naccept: */*\r\n");
        if let Some(c) = corpo {
            pedido += &format!(
                "content-type: application/json\r\ncontent-length: {}\r\n\r\n{c}",
                c.len()
            );
        } else {
            pedido += "\r\n";
        }
        let inicio = Instant::now();
        self.trocar(pedido.as_bytes())
            .map(|(status, corpo)| Resposta {
                status,
                corpo,
                tempo: inicio.elapsed(),
            })
            .map_err(|e| Falha::Pedido(format!("{metodo} {rota}: {e}")))
    }

    fn trocar(&self, pedido: &[u8]) -> Result<(u16, Vec<u8>), Error> {
        let mut guardada = self.conexao.borrow_mut();
        // sai do lugar, e so' volta se tudo der certo
        let mut conexao = match guardada.take() {
            Some(c) => c,
            None => {
                let c = TcpStream::connect(&self.servidor)?;
                c.set_nodelay(true)?;
                c.set_read_timeout(Some(LIMITE))?;
                c.set_write_timeout(Some(LIMITE))?;
                BufReader::new(c)
            }
        };
        conexao.get_mut().write_all(pedido)?;
        let (status, corpo, fica) = resposta(&mut conexao)?;
        if fica {
            *guardada = Some(conexao);
        }
        Ok((status, corpo))
    }
}

/// O status, o corpo e se a conexao continua aberta.
fn resposta(de: &mut impl BufRead) -> Result<(u16, Vec<u8>, bool), Error> {
    let torta = |o_que: &str| Error::new(ErrorKind::InvalidData, o_que.to_owned());
    let primeira = linha(de)?;
    let status = primeira
        .strip_prefix("HTTP/1.1 ")
        .and_then(|r| r.get(..3))
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| torta("resposta sem status"))?;
    let (mut tamanho, mut fica) = (None, true);
    loop {
        let l = linha(de)?;
        if l.is_empty() {
            break;
        }
        let Some((nome, valor)) = l.split_once(':') else {
            return Err(torta("cabecalho sem dois-pontos"));
        };
        let valor = valor.trim();
        if nome.eq_ignore_ascii_case("content-length") {
            tamanho = valor.parse::<usize>().ok().filter(|t| *t <= MAIOR_CORPO);
        } else if nome.eq_ignore_ascii_case("connection") {
            fica = !valor.eq_ignore_ascii_case("close");
        }
    }
    let tamanho = match (status, tamanho) {
        (204 | 304, _) => 0,
        (_, Some(t)) => t,
        (_, None) => return Err(torta("resposta sem content-length")),
    };
    let mut corpo = vec![0; tamanho];
    de.read_exact(&mut corpo)?;
    Ok((status, corpo, fica))
}

fn linha(de: &mut impl BufRead) -> Result<String, Error> {
    let mut l = String::new();
    if de.read_line(&mut l)? == 0 {
        return Err(Error::new(
            ErrorKind::UnexpectedEof,
            "o servidor fechou a conexao",
        ));
    }
    l.truncate(l.trim_end().len());
    Ok(l)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_tamanho_certo_e_deixa_o_resto_para_o_pedido_seguinte() -> Result<(), Error> {
        let mut dois: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabcHTTP/1.1 204 No Content\r\nconnection: close\r\n\r\n";
        assert_eq!(resposta(&mut dois)?, (200, b"abc".to_vec(), true));
        assert_eq!(resposta(&mut dois)?, (204, Vec::new(), false));
        Ok(())
    }

    #[test]
    fn resposta_cortada_ou_sem_tamanho_e_erro() {
        for torta in [
            "",
            "HTTP/1.1 200 OK\r\ncontent-length: 9\r\n\r\nabc",
            "HTTP/1.1 200 OK\r\n\r\n",
            "oi\r\n\r\n",
        ] {
            assert!(resposta(&mut torta.as_bytes()).is_err(), "{torta}");
        }
    }
}
