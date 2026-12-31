// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Como o telefone e o CEP se mostram, igual em toda tela que usa o nucleo direto. O banco guarda so' os digitos.

use crate::texto;

pub fn formatar_telefone(digitos: &str) -> String {
    let d = texto::so_digitos(digitos);
    match d.len() {
        n @ (10 | 11) => format!("({}) {}-{}", &d[..2], &d[2..n - 4], &d[n - 4..]),
        _ => digitos.to_owned(),
    }
}

pub fn formatar_cep(digitos: &str) -> String {
    let d = texto::so_digitos(digitos);
    if d.len() == 8 {
        format!("{}-{}", &d[..5], &d[5..])
    } else {
        digitos.to_owned()
    }
}

/// Os digitos, se o texto ja' e' um telefone inteiro. Pela metade ou com outra coisa junto, `None`: nao adivinha.
pub fn telefone_inteiro(s: &str) -> Option<String> {
    texto::telefone(s).ok().filter(|d| !d.is_empty())
}

/// Os 8 digitos, se o texto e' um CEP inteiro e nada mais.
pub fn cep_inteiro(s: &str) -> Option<String> {
    texto::cep(s).ok().filter(|d| !d.is_empty())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mascaras() {
        assert_eq!(formatar_telefone("11900000001"), "(11) 90000-0001");
        assert_eq!(formatar_telefone("1132510001"), "(11) 3251-0001");
        assert_eq!(formatar_telefone("123"), "123");
        assert_eq!(formatar_cep("13015000"), "13015-000");
        assert_eq!(formatar_cep("1301"), "1301");
    }

    #[test]
    fn so_o_inteiro_ganha_mascara() {
        assert_eq!(
            telefone_inteiro("(11) 90000-0001").as_deref(),
            Some("11900000001")
        );
        assert_eq!(telefone_inteiro("11900000001 ramal 2"), None);
        assert_eq!(telefone_inteiro(""), None);
        assert_eq!(cep_inteiro("13015-000").as_deref(), Some("13015000"));
        assert_eq!(cep_inteiro("13015-00"), None);
        assert_eq!(cep_inteiro("CEP 13015000"), None);
    }
}
