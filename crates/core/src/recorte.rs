// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Que pedaco da lista vai para a tela. Sem banco do lado: o benchmark compila este mesmo arquivo para o navegador.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recorte {
    pub pagina: i64,
    pub paginas: i64,
    pub pular: i64,
}

/// Pagina depois do fim vira a ultima (a lista encolheu enquanto a pessoa olhava); lista vazia tem uma pagina.
pub fn recortar(total: i64, por_pagina: i64, pedida: i64) -> Recorte {
    let paginas = ((total + por_pagina - 1) / por_pagina).max(1);
    let pagina = pedida.clamp(1, paginas);
    Recorte {
        pagina,
        paginas,
        pular: (pagina - 1) * por_pagina,
    }
}
