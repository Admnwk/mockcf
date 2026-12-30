// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que esta pessoa escolheu para a janela dela: o tema e o menu fixo. Mora num arquivo ao lado do banco. Nao e' parametro
//! do sistema: esse vale para todos.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Guardado {
    /// Vazio: ainda nao escolheu, vale o parametro `tema_padrao`.
    tema_escuro: Option<bool>,
    menu_fixo: bool,
}

#[derive(Debug, Clone)]
pub struct Preferencias {
    arquivo: PathBuf,
    guardado: Guardado,
}

impl Preferencias {
    /// Arquivo que falta ou que nao se entende vale como nenhuma escolha: o motivo vai para o registro.
    pub fn ler(pasta: &Path) -> Self {
        let arquivo = pasta.join("janela.json");
        let guardado = match std::fs::read_to_string(&arquivo) {
            Ok(texto) => serde_json::from_str(&texto).unwrap_or_else(|e| {
                tracing::warn!("janela.json ilegivel, volto ao padrao: {e}");
                Guardado::default()
            }),
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    tracing::warn!("nao li o janela.json: {e}");
                }
                Guardado::default()
            }
        };
        Self { arquivo, guardado }
    }

    pub fn tema_escuro(&self) -> Option<bool> {
        self.guardado.tema_escuro
    }

    pub fn menu_fixo(&self) -> bool {
        self.guardado.menu_fixo
    }

    pub fn guardar_tema(&mut self, escuro: bool) -> io::Result<()> {
        self.guardado.tema_escuro = Some(escuro);
        self.gravar()
    }

    pub fn guardar_menu(&mut self, fixo: bool) -> io::Result<()> {
        self.guardado.menu_fixo = fixo;
        self.gravar()
    }

    fn gravar(&self) -> io::Result<()> {
        std::fs::write(&self.arquivo, serde_json::to_string_pretty(&self.guardado)?)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_e_le_de_volta() {
        let pasta = tempfile::tempdir().unwrap();
        let mut p = Preferencias::ler(pasta.path());
        assert_eq!((p.tema_escuro(), p.menu_fixo()), (None, false));
        p.guardar_tema(false).unwrap();
        p.guardar_menu(true).unwrap();
        let p = Preferencias::ler(pasta.path());
        assert_eq!((p.tema_escuro(), p.menu_fixo()), (Some(false), true));
    }

    #[test]
    fn arquivo_estragado_volta_ao_padrao() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::write(pasta.path().join("janela.json"), "{").unwrap();
        assert_eq!(Preferencias::ler(pasta.path()).tema_escuro(), None);
    }
}
