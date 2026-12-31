// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Regras puras de texto: sem banco, sem relogio e sem rede. Os casos ficam em `contrato/regras.json`, para outra
//! implementacao conferir as mesmas entradas e saidas.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::{Erro, Resultado};

const UFS: [&str; 27] = [
    "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE",
    "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
];

/// Caractere que nao aparece: largura zero, direcao do texto, hifen opcional e os "espacos" que o Unicode chama de letra.
/// Com ele, dois nomes iguais na tela seriam diferentes no banco.
fn invisivel(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{180e}' | '\u{200b}' | '\u{200e}' | '\u{200f}'
        | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
        | '\u{feff}' | '\u{ffa0}' | '\u{fff9}'..='\u{fffb}')
}

/// Invisivel sozinho, mas que muda o desenho do vizinho: junta emoji (a familia, o coracao colorido) e separa letras em
/// outras escritas. Fica no texto, colada a uma letra, e some na comparacao.
fn juncao(c: char) -> bool {
    matches!(c, '\u{200c}' | '\u{200d}' | '\u{fe00}'..='\u{fe0f}' | '\u{e0000}'..='\u{e0fff}')
}

/// Tira o que e' invisivel e o espaco das pontas, junta espacos repetidos e troca caractere de controle (quebra de linha,
/// tabulacao) por espaco.
/// A saida fica na forma composta do Unicode, para `é` ser sempre a mesma letra.
pub fn limpar(s: &str) -> String {
    let mut limpo = String::with_capacity(s.len());
    for c in s.chars().filter(|c| !invisivel(*c)).nfc() {
        let c = if c.is_control() { ' ' } else { c };
        // juncao sem letra antes nao junta nada: seria um texto que parece vazio, ou um espaco dobrado
        if !juncao(c) || limpo.ends_with(|antes: char| !antes.is_whitespace()) {
            limpo.push(c);
        }
    }
    um_espaco(&limpo)
}

/// Um espaco so' entre as palavras e nenhum nas pontas.
fn um_espaco(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// O texto usado para procurar, ordenar e comparar: limpo, sem acento e em minusculas.
pub fn chave_busca(s: &str) -> String {
    let letras: String = limpar(s)
        .nfd()
        .filter(|c| !is_combining_mark(*c) && !juncao(*c))
        .flat_map(char::to_lowercase)
        .collect();
    // um acento solto entre dois espacos sai, e os espacos se encontram
    um_espaco(&letras)
}

/// Telefone, CEP e UF, muitas vezes colados de outro lugar: aqui nenhum invisivel tem uso.
fn sem_juncao(s: &str) -> String {
    limpar(s).chars().filter(|c| !juncao(*c)).collect()
}

pub fn so_digitos(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// Tira o 55 do Brasil quando o que sobra e' DDD e numero: e' assim que o celular copia um telefone.
pub(crate) fn sem_pais(digitos: &str) -> &str {
    match digitos.strip_prefix("55") {
        Some(resto) if matches!(resto.len(), 10 | 11) => resto,
        _ => digitos,
    }
}

/// Os digitos da busca quando ela so' tem numero e pontuacao de telefone ou CEP; `None` quando e' texto.
pub fn busca_numerica(s: &str) -> Option<String> {
    let s = sem_juncao(s);
    let so_numero = s
        .chars()
        .all(|c| c.is_ascii_digit() || " ()-.+/".contains(c));
    let d = so_digitos(&s);
    (so_numero && !d.is_empty()).then_some(d)
}

pub fn nome(s: &str, maximo: usize) -> Resultado<String> {
    let s = limpar(s);
    let letras = s.chars().count();
    // acento solto nao conta como letra
    if s.chars()
        .filter(|c| !is_combining_mark(*c) && !juncao(*c))
        .count()
        < 2
    {
        return Err(Erro::invalido(
            "nome",
            "nome_curto",
            "O nome precisa ter pelo menos 2 letras.",
        ));
    }
    if letras > maximo {
        return Err(Erro::invalido(
            "nome",
            "nome_longo",
            format!("O nome pode ter até {maximo} letras."),
        ));
    }
    Ok(s)
}

/// Texto que pode ficar vazio, com tamanho maximo.
pub fn livre(campo: &'static str, s: &str, maximo: usize) -> Resultado<String> {
    let s = limpar(s);
    if s.chars().count() > maximo {
        return Err(Erro::invalido(
            campo,
            "texto_longo",
            format!("Este campo pode ter até {maximo} letras."),
        ));
    }
    Ok(s)
}

/// O telefone e' guardado so' com os digitos (DDD e numero). Quem poe parenteses e hifen e' a tela.
pub fn telefone(s: &str) -> Resultado<String> {
    let s = sem_juncao(s);
    if s.is_empty() {
        return Ok(s);
    }
    let digitos = busca_numerica(&s);
    match digitos.as_deref().map(sem_pais) {
        // o DDD vai de 11 a 99, e nenhum tem zero
        Some(d) if matches!(d.len(), 10 | 11) && !d[..2].contains('0') => Ok(d.to_owned()),
        _ => Err(Erro::invalido(
            "telefone",
            "telefone_invalido",
            "Telefone tem DDD (de 11 a 99, sem zero) e número: 10 ou 11 dígitos.",
        )),
    }
}

pub fn cep(s: &str) -> Resultado<String> {
    let s = sem_juncao(s);
    if s.is_empty() {
        return Ok(s);
    }
    match busca_numerica(&s) {
        Some(d) if d.len() == 8 => Ok(d),
        _ => Err(Erro::invalido(
            "cep",
            "cep_invalido",
            "CEP tem 8 dígitos, como 13015-000.",
        )),
    }
}

pub fn uf(s: &str) -> Resultado<String> {
    let s = sem_juncao(s).to_uppercase();
    if s.is_empty() || UFS.contains(&s.as_str()) {
        Ok(s)
    } else {
        Err(Erro::invalido(
            "uf",
            "uf_invalida",
            "UF é a sigla de um estado, como SP.",
        ))
    }
}

/// O identificador que a tela sorteia para o pedido de criacao nao gravar duas vezes.
pub(crate) fn chave_pedido(s: Option<&str>) -> Resultado<Option<String>> {
    match s {
        None => Ok(None),
        Some(c)
            if (8..=64).contains(&c.len())
                && c.chars().all(|x| x.is_ascii_alphanumeric() || x == '-') =>
        {
            Ok(Some(c.to_owned()))
        }
        Some(_) => Err(Erro::invalido(
            "chave",
            "chave_invalida",
            "Identificador do pedido inválido.",
        )),
    }
}
