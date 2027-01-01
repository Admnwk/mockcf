// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As regras puras compiladas para o navegador. Os arquivos sao os do nucleo, e nao copias. O par em Blood e'
//! `blood/medida/navegador.blood`.

use std::sync::{Mutex, MutexGuard, PoisonError};

#[path = "../../../crates/core/src/recorte.rs"]
pub mod recorte;
#[path = "../../../crates/core/src/texto.rs"]
#[allow(dead_code, reason = "so' se medem cinco das regras")]
pub mod texto;

pub type Resultado<T> = Result<T, Erro>;

/// A parte do erro do nucleo que as regras usam; o resto dele e' do banco.
#[derive(Debug)]
pub struct Erro {
    pub campo: &'static str,
    pub codigo: &'static str,
    pub mensagem: String,
}

impl Erro {
    pub(crate) fn invalido(
        campo: &'static str,
        codigo: &'static str,
        mensagem: impl Into<String>,
    ) -> Self {
        Self {
            campo,
            codigo,
            mensagem: mensagem.into(),
        }
    }
}

/// Os casos em UTF-8, separados por um byte 0xff, que texto nenhum tem.
static CASOS: Mutex<Vec<u8>> = Mutex::new(Vec::new());

fn casos() -> MutexGuard<'static, Vec<u8>> {
    CASOS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Onde a pagina escreve os casos.
#[allow(unsafe_code, reason = "so' o nome exportado, sem bloco `unsafe`")]
#[unsafe(no_mangle)]
pub extern "C" fn entrada(bytes: usize) -> *mut u8 {
    let mut casos = casos();
    casos.clear();
    casos.resize(bytes, 0);
    casos.as_mut_ptr()
}

/// A regra `regra` em todos os casos, `voltas` vezes. Devolve a soma do tamanho do que saiu, ou 0 se nao entendeu o pedido.
#[allow(unsafe_code, reason = "so' o nome exportado, sem bloco `unsafe`")]
#[unsafe(no_mangle)]
pub extern "C" fn medir(regra: u32, voltas: u32) -> u64 {
    let casos = casos();
    let textos: Result<Vec<&str>, _> = casos.split(|b| *b == 0xff).map(str::from_utf8).collect();
    // CALADO-OK: 0 nunca e' a soma de uma regra, e a pagina recusa a medida
    let Ok(textos) = textos else { return 0 };
    match regra {
        0 => somar(&textos, voltas, |s| texto::limpar(s).len()),
        1 => somar(&textos, voltas, |s| texto::chave_busca(s).len()),
        2 => somar(&textos, voltas, |s| peso(texto::nome(s, 120))),
        3 => somar(&textos, voltas, |s| peso(texto::telefone(s))),
        4 => somar(&textos, voltas, |s| peso(texto::cep(s))),
        5 => {
            let mut soma = 0;
            for _ in 0..voltas {
                for total in 0..1_000 {
                    soma += recorte::recortar(total, 20, total).pular;
                }
            }
            soma.unsigned_abs()
        }
        _ => 0,
    }
}

fn somar(textos: &[&str], voltas: u32, conta: impl Fn(&str) -> usize) -> u64 {
    let mut soma = 0;
    for _ in 0..voltas {
        for t in textos {
            soma += conta(t) as u64;
        }
    }
    soma
}

/// O tamanho do texto aceito, ou o do codigo da recusa.
fn peso(r: Resultado<String>) -> usize {
    r.map_or_else(|e| e.codigo.len(), |s| s.len())
}
