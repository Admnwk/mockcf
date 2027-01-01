// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O medidor contra um servidor de mentira que demora o que se manda: se ele errar aqui, nenhum numero dele vale.

#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use mockcf_medida::conta::percentil;
use mockcf_medida::pedido::Cliente;

/// Responde `{}` depois de `demora`, na mesma conexao, ate' o cliente fechar.
fn servidor_lento(demora: Duration) -> String {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", ouvinte.local_addr().unwrap());
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming() {
            let mut saida = conexao.unwrap();
            saida.set_nodelay(true).unwrap();
            std::thread::spawn(move || {
                let mut entrada = BufReader::new(saida.try_clone().unwrap());
                loop {
                    let mut linha = String::new();
                    while entrada.read_line(&mut linha).is_ok_and(|n| n > 0)
                        && !linha.ends_with("\r\n\r\n")
                    {}
                    if linha.is_empty() {
                        return;
                    }
                    // sem `sleep`: o do Windows erra ate' 15 ms
                    let inicio = Instant::now();
                    while inicio.elapsed() < demora {
                        std::hint::spin_loop();
                    }
                    saida
                        .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\n{}")
                        .unwrap();
                }
            });
        }
    });
    base
}

fn mediana(demora: Duration) -> f64 {
    let cliente = Cliente::novo(&servidor_lento(demora));
    let tempos: Vec<f64> = (0..40)
        .map(|_| {
            let r = cliente.ler("/saude").unwrap();
            assert_eq!((r.status, r.corpo.as_slice()), (200, b"{}".as_slice()));
            r.tempo.as_secs_f64() * 1000.0
        })
        .collect();
    percentil(&tempos, 50).unwrap()
}

#[test]
fn enxerga_um_atraso_de_20_ms() {
    let (sem, com) = (mediana(Duration::ZERO), mediana(Duration::from_millis(20)));
    assert!((20.0..22.0).contains(&com), "20 ms viraram {com:.2}");
    assert!(sem < 2.0, "sem atraso nenhum, {sem:.2} ms");
}
