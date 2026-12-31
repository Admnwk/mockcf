// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Responde aos casos de `contrato/regras.json`. Cada linha da entrada e' o nome da regra e os numeros dela (os codigos dos
//! caracteres do texto, ou os numeros da conta); cada linha da saida e' a resposta. Quem le' o JSON e' `conferir.py`.

use texto::Tamanho;

fn e_curto(t: &Tamanho) -> bool {
    matches!(t, Tamanho::Curto)
}

fn e_longo(t: &Tamanho) -> bool {
    matches!(t, Tamanho::Longo)
}

fn lista(v: &[u32]) -> String {
    let mut s = String::from("texto");
    for n in v {
        s.push(' ');
        s.push_str(&n.to_string());
    }
    s
}

fn ou(v: Option<Vec<u32>>, senao: &str) -> String {
    match v {
        Some(v) => lista(&v),
        None => senao.to_string(),
    }
}

/// O texto usado para procurar, ordenar e comparar: limpo, sem acento e em minusculas.
fn chave_busca(entrada: &[u32]) -> Vec<u32> {
    let mut saida = Vec::new();
    for c in unicode::nfd(&texto::limpar(entrada)) {
        if unicode::e_marca(c) || texto::e_juncao(c) {
            continue;
        }
        match char::from_u32(c) {
            Some(letra) => {
                for minuscula in letra.to_lowercase() {
                    saida.push(minuscula as u32);
                }
            }
            None => saida.push(c),
        }
    }
    // um acento solto entre dois espacos sai, e os espacos se encontram
    texto::arrumar(&saida)
}

fn nome(entrada: &[u32], maximo: usize) -> String {
    let limpo = texto::limpar(entrada);
    let mut visiveis = 0;
    for &c in &limpo {
        if !unicode::e_marca(c) && !texto::e_juncao(c) {
            visiveis += 1;
        }
    }
    let t = texto::tamanho_do_nome(&limpo, visiveis, maximo);
    if e_curto(&t) {
        "erro nome_curto".to_string()
    } else if e_longo(&t) {
        "erro nome_longo".to_string()
    } else {
        lista(&limpo)
    }
}

fn recortar(total: u64, por_pagina: u64, pedida: u64) -> String {
    // a regra exige pagina com ao menos um registro, e a prova cobra isso de quem chama
    if por_pagina == 0 {
        return "erro por_pagina_invalido".to_string();
    }
    let r = pagina::recortar(total, por_pagina, pedida);
    format!("pagina {} {} {}", r.pagina, r.paginas, r.pular)
}

fn responder(regra: &str, n: &[u32]) -> String {
    let colado = || texto::sem_juncoes(&texto::limpar(n));
    match regra {
        "limpar" => lista(&texto::limpar(n)),
        "chave_busca" => lista(&chave_busca(n)),
        "busca_numerica" => ou(texto::busca_numerica(&colado()), "nada"),
        "telefone" => ou(texto::telefone(&colado()), "erro telefone_invalido"),
        "cep" => ou(texto::cep(&colado()), "erro cep_invalido"),
        "uf" => ou(texto::uf(&colado()), "erro uf_invalida"),
        "nome" => nome(n, 120),
        "recortar" if n.len() == 3 => recortar(n[0] as u64, n[1] as u64, n[2] as u64),
        _ => format!("regra desconhecida: {regra}"),
    }
}

fn main() {
    let mut linha = String::new();
    loop {
        linha.clear();
        let lidos = std::io::stdin().read_line(&mut linha).expect("entrada");
        if lidos == 0 {
            return;
        }
        let mut partes = linha.split_whitespace();
        let Some(regra) = partes.next() else { continue };
        let numeros: Vec<u32> = partes.map(|p| p.parse().expect("numero")).collect();
        println!("{}", responder(regra, &numeros));
    }
}
