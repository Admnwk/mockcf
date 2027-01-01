// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As contas de `docs/METODOLOGIA.md`: percentil, rodadas e quando ha' vencedor.

/// Diferenca entre as medianas que ainda e' empate.
pub const EMPATE: f64 = 0.10;

/// O valor que `p` por cento nao passou: o da posicao, sem media entre dois. `None`: nada medido.
#[must_use]
pub fn percentil(valores: &[f64], p: u32) -> Option<f64> {
    let mut v = valores.to_vec();
    v.sort_by(f64::total_cmp);
    let posicao = (v.len() * p as usize).div_ceil(100).max(1);
    v.get(posicao - 1).copied()
}

/// As rodadas de um programa num teste.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Faixa {
    pub menor: f64,
    pub q1: f64,
    pub mediana: f64,
    pub q3: f64,
    pub maior: f64,
}

impl Faixa {
    /// Com numero par de rodadas, a mediana e' a media das duas do meio; os quartos sao valores medidos.
    #[must_use]
    pub fn de(valores: &[f64]) -> Option<Self> {
        let mut v = valores.to_vec();
        v.sort_by(f64::total_cmp);
        let meio = v.len() / 2;
        let mediana = if v.len().is_multiple_of(2) {
            f64::midpoint(*v.get(meio.checked_sub(1)?)?, *v.get(meio)?)
        } else {
            *v.get(meio)?
        };
        Some(Self {
            menor: *v.first()?,
            q1: percentil(&v, 25)?,
            mediana,
            q3: percentil(&v, 75)?,
            maior: *v.last()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Veredito {
    Empate,
    /// Quantas vezes o primeiro e' melhor que o segundo.
    Primeiro(f64),
    Segundo(f64),
}

/// Ha' vencedor quando as duas condicoes valem: mais de 10% entre as medianas, e a metade central de um nao encosta na do
/// outro. `menor_ganha`: tempo e memoria; pedidos por segundo e' o contrario.
#[must_use]
pub fn comparar(a: Faixa, b: Faixa, menor_ganha: bool) -> Veredito {
    let (baixo, alto) = if a.mediana <= b.mediana {
        (a, b)
    } else {
        (b, a)
    };
    let separados = baixo.q3 < alto.q1;
    // contra zero a razao e' infinita, e a tabela diz isso em palavras
    if !separados || alto.mediana <= baixo.mediana * (1.0 + EMPATE) {
        return Veredito::Empate;
    }
    let vezes = alto.mediana / baixo.mediana;
    if (a.mediana < b.mediana) == menor_ganha {
        Veredito::Primeiro(vezes)
    } else {
        Veredito::Segundo(vezes)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod testes {
    use super::*;

    #[test]
    fn percentil_e_o_valor_da_posicao() {
        let v: Vec<f64> = (1..=100).rev().map(f64::from).collect();
        assert_eq!(percentil(&v, 50), Some(50.0));
        assert_eq!(percentil(&v, 95), Some(95.0));
        assert_eq!(percentil(&v, 99), Some(99.0));
        assert_eq!(percentil(&[7.0], 99), Some(7.0));
        assert_eq!(percentil(&[], 50), None);
        assert_eq!(Faixa::de(&[]), None);
        assert_eq!(Faixa::de(&[4.0, 1.0, 3.0, 2.0]).unwrap().mediana, 2.5);
    }

    #[test]
    fn so_ha_vencedor_com_as_duas_condicoes() {
        let f = |v: &[f64]| Faixa::de(v).unwrap();
        let base = f(&[10.0, 10.1, 10.2, 10.3, 10.4]);
        // 5% de diferenca, sem encostar: empate
        assert_eq!(
            comparar(base, f(&[10.7, 10.7, 10.7, 10.8, 10.8]), true),
            Veredito::Empate
        );
        // o dobro na mediana, mas as rodadas se misturam: empate
        assert_eq!(
            comparar(base, f(&[10.0, 10.0, 20.4, 30.0, 30.0]), true),
            Veredito::Empate
        );
        let dobro = f(&[20.4, 20.4, 20.4, 20.4, 20.4]);
        assert_eq!(comparar(base, dobro, true), Veredito::Primeiro(2.0));
        assert_eq!(comparar(dobro, base, true), Veredito::Segundo(2.0));
        // zero contra alguma coisa nao e' empate
        let zero = f(&[0.0; 5]);
        assert_eq!(
            comparar(zero, base, true),
            Veredito::Primeiro(f64::INFINITY)
        );
        assert_eq!(comparar(zero, zero, true), Veredito::Empate);
        // pedidos por segundo: o maior ganha
        assert_eq!(comparar(base, dobro, false), Veredito::Segundo(2.0));
    }
}
