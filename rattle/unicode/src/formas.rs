// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::tabelas::{CLASSE, JUNTA, MARCA, SEPARA};

/// A linha de `t` (3 numeros, ordenada) cuja faixa `[0]..=[1]` tem `c`. Sem ela, 0.
fn na_faixa(t: &[u32], c: u32) -> u32 {
    let mut de = 0;
    let mut ate = t.len() / 3;
    while de < ate {
        let meio = (de + ate) / 2;
        if c < t[meio * 3] {
            ate = meio;
        } else if c > t[meio * 3 + 1] {
            de = meio + 1;
        } else {
            return t[meio * 3 + 2];
        }
    }
    0
}

pub fn e_marca(c: u32) -> bool {
    na_faixa(&MARCA, c) != 0
}

/// Separa `c` ate' o fim: `ế` vira `e`, circunflexo e agudo.
fn separar(c: u32, saida: &mut Vec<u32>) {
    if c < 0xc0 {
        saida.push(c);
        return;
    }
    // silaba coreana: a conta e' do proprio padrao
    if (0xac00..=0xd7a3).contains(&c) {
        let s = c - 0xac00;
        saida.push(0x1100 + s / 588);
        saida.push(0x1161 + s % 588 / 28);
        if s % 28 != 0 {
            saida.push(0x11a7 + s % 28);
        }
        return;
    }
    let mut de = 0;
    let mut ate = SEPARA.len() / 3;
    while de < ate {
        let meio = (de + ate) / 2;
        let x = SEPARA[meio * 3];
        if c < x {
            ate = meio;
        } else if c > x {
            de = meio + 1;
        } else {
            separar(SEPARA[meio * 3 + 1], saida);
            let resto = SEPARA[meio * 3 + 2];
            if resto != 0 {
                separar(resto, saida);
            }
            return;
        }
    }
    saida.push(c);
}

/// Passa os acentos do grupo para a saida, na ordem.
fn soltar(grupo: &mut Vec<(u32, usize, u32)>, saida: &mut Vec<u32>) {
    grupo.sort();
    for i in 0..grupo.len() {
        saida.push(grupo[i].2);
    }
    grupo.clear();
}

/// NFD: tudo separado, com os acentos de cada letra na ordem do padrao.
pub fn nfd(texto: &[u32]) -> Vec<u32> {
    let mut separadas = Vec::new();
    for &c in texto {
        separar(c, &mut separadas);
    }
    // ordena so' dentro de cada grupo de acentos; a posicao na chave mantem a ordem de quem empata
    let mut saida = Vec::new();
    let mut grupo = Vec::new();
    for i in 0..separadas.len() {
        let c = separadas[i];
        let classe = na_faixa(&CLASSE, c);
        if classe == 0 {
            soltar(&mut grupo, &mut saida);
            saida.push(c);
        } else {
            grupo.push((classe, i, c));
        }
    }
    soltar(&mut grupo, &mut saida);
    saida
}

/// O caractere que junta `a` e `b`, ou 0.
fn junto(a: u32, b: u32) -> u32 {
    if (0x1100..=0x1112).contains(&a) && (0x1161..=0x1175).contains(&b) {
        return 0xac00 + ((a - 0x1100) * 21 + (b - 0x1161)) * 28;
    }
    if (0xac00..=0xd7a3).contains(&a) && (a - 0xac00) % 28 == 0 && (0x11a8..=0x11c2).contains(&b) {
        return a + (b - 0x11a7);
    }
    let mut de = 0;
    let mut ate = JUNTA.len() / 3;
    while de < ate {
        let meio = (de + ate) / 2;
        let x = JUNTA[meio * 3];
        let y = JUNTA[meio * 3 + 1];
        if a < x || (a == x && b < y) {
            ate = meio;
        } else if a > x || b > y {
            de = meio + 1;
        } else {
            return JUNTA[meio * 3 + 2];
        }
    }
    0
}

/// NFC: a forma composta, para `é` ser sempre o mesmo caractere.
pub fn nfc(texto: &[u32]) -> Vec<u32> {
    let separadas = nfd(texto);
    let mut saida: Vec<u32> = Vec::new();
    // onde esta' a ultima letra, e a classe do ultimo acento que ficou solto depois dela
    let mut letra: Option<usize> = None;
    let mut solta = 0;
    for i in 0..separadas.len() {
        let c = separadas[i];
        let classe = na_faixa(&CLASSE, c);
        if let Some(onde) = letra {
            let livre = onde + 1 == saida.len() || (solta != 0 && solta < classe);
            let novo = if livre { junto(saida[onde], c) } else { 0 };
            if novo != 0 {
                saida[onde] = novo;
                continue;
            }
        }
        if classe == 0 {
            letra = Some(saida.len());
        }
        solta = classe;
        saida.push(c);
    }
    saida
}
