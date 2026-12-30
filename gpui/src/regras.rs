// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Regras puras da tela: sem janela, sem banco e sem relogio. O que decide se um dado vale mora no nucleo; aqui e' so' como
//! ele se mostra e como se anda pela lista.

use mockcf_core::texto;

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

/// A linha que fica escolhida ao andar `passo` linhas, sem sair da lista. `None`: lista vazia.
pub fn andar(atual: usize, passo: isize, total: usize) -> Option<usize> {
    total
        .checked_sub(1)
        .map(|ultima| atual.saturating_add_signed(passo).min(ultima))
}

/// A primeira linha cujo nome comeca com o que foi digitado, sem ligar para acento.
pub fn linha_que_comeca<'a>(
    mut nomes: impl Iterator<Item = &'a str>,
    digitado: &str,
) -> Option<usize> {
    let alvo = texto::chave_busca(digitado);
    if alvo.is_empty() {
        return None;
    }
    nomes.position(|n| texto::chave_busca(n).starts_with(&alvo))
}

/// O primeiro e o ultimo numero de linha da pagina, contando do comeco da lista.
pub fn faixa(pagina: i64, por_pagina: i64, itens: usize) -> (i64, i64) {
    if itens == 0 {
        return (0, 0);
    }
    let antes = (pagina - 1) * por_pagina;
    (antes + 1, antes + itens as i64)
}

/// A pagina da lista onde fica o registro de numero `posicao`.
pub fn pagina_da_posicao(posicao: i64, por_pagina: i64) -> i64 {
    (posicao - 1).max(0) / por_pagina.max(1) + 1
}

/// O campo que acompanha o id de uma relacao: `categoria_id` vem com `categoria_nome` e `categoria_cor`.
pub fn par_da_relacao(campo: &str, sufixo: &str) -> String {
    format!("{}_{sufixo}", campo.strip_suffix("_id").unwrap_or(campo))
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

    #[test]
    fn andar_nao_sai_da_lista() {
        assert_eq!(andar(0, -1, 3), Some(0));
        assert_eq!(andar(1, 1, 3), Some(2));
        assert_eq!(andar(2, 1, 3), Some(2));
        assert_eq!(andar(0, isize::MAX, 3), Some(2));
        assert_eq!(andar(2, isize::MIN, 3), Some(0));
        assert_eq!(andar(0, 0, 0), None);
    }

    #[test]
    fn a_letra_acha_sem_ligar_para_acento() {
        let nomes = ["Abel", "Ágata", "Úrsula"];
        assert_eq!(linha_que_comeca(nomes.into_iter(), "ag"), Some(1));
        assert_eq!(linha_que_comeca(nomes.into_iter(), "U"), Some(2));
        assert_eq!(linha_que_comeca(nomes.into_iter(), "x"), None);
        assert_eq!(linha_que_comeca(nomes.into_iter(), " "), None);
    }

    #[test]
    fn contas_da_pagina() {
        assert_eq!(faixa(1, 20, 0), (0, 0));
        assert_eq!(faixa(3, 20, 5), (41, 45));
        assert_eq!(pagina_da_posicao(20, 20), 1);
        assert_eq!(pagina_da_posicao(21, 20), 2);
        assert_eq!(pagina_da_posicao(0, 20), 1);
        assert_eq!(par_da_relacao("categoria_id", "nome"), "categoria_nome");
    }
}
