// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Regras puras da tela: sem janela, sem banco e sem relogio. O que decide se um dado vale mora no nucleo; aqui e' so' como
//! ele se mostra e como se anda pela lista.

pub use mockcf_core::dicionario::par_da_relacao;
pub use mockcf_core::mascara::{cep_inteiro, formatar_cep, formatar_telefone, telefone_inteiro};
pub use mockcf_core::pagina::{da_posicao as pagina_da_posicao, faixa};
use mockcf_core::texto;

/// A linha que fica escolhida ao andar `passo` linhas, sem sair da lista. Na lista vazia, 0: nenhuma linha tem esse
/// lugar, e nada fica escolhido.
pub fn andar(atual: usize, passo: isize, total: usize) -> usize {
    atual
        .saturating_add_signed(passo)
        .min(total.saturating_sub(1))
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn andar_nao_sai_da_lista() {
        assert_eq!(andar(0, -1, 3), 0);
        assert_eq!(andar(1, 1, 3), 2);
        assert_eq!(andar(2, 1, 3), 2);
        assert_eq!(andar(0, isize::MAX, 3), 2);
        assert_eq!(andar(2, isize::MIN, 3), 0);
        assert_eq!(andar(4, 1, 0), 0);
    }

    #[test]
    fn a_letra_acha_sem_ligar_para_acento() {
        let nomes = ["Abel", "Ágata", "Úrsula"];
        assert_eq!(linha_que_comeca(nomes.into_iter(), "ag"), Some(1));
        assert_eq!(linha_que_comeca(nomes.into_iter(), "U"), Some(2));
        assert_eq!(linha_que_comeca(nomes.into_iter(), "x"), None);
        assert_eq!(linha_que_comeca(nomes.into_iter(), " "), None);
    }
}
