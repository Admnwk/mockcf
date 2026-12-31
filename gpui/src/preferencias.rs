// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que esta pessoa escolheu para a janela dela: o tema e o menu fixo. Mora num arquivo ao lado do banco. Nao e' parametro
//! do sistema: esse vale para todos.

use std::fs::File;
use std::io::{self, Write as _};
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

/// As escolhas guardadas, ou `reserva` se o arquivo falta ou nao se entende. O motivo vai para o registro.
fn ler_arquivo(arquivo: &Path, reserva: Guardado) -> Guardado {
    let texto = match std::fs::read_to_string(arquivo) {
        Ok(t) => t,
        Err(e) => {
            if e.kind() != io::ErrorKind::NotFound {
                tracing::warn!("nao li o janela.json: {e}");
            }
            return reserva;
        }
    };
    match serde_json::from_str(&texto) {
        Ok(g) => g,
        Err(e) => {
            tracing::warn!("janela.json ilegivel: {e}");
            reserva
        }
    }
}

impl Preferencias {
    /// Arquivo que falta ou que nao se entende vale como nenhuma escolha.
    pub fn ler(pasta: &Path) -> Self {
        let arquivo = pasta.join("janela.json");
        let guardado = ler_arquivo(&arquivo, Guardado::default());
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
        self.gravar(|g| g.tema_escuro = Some(escuro))
    }

    pub fn guardar_menu(&mut self, fixo: bool) -> io::Result<()> {
        self.guardado.menu_fixo = fixo;
        self.gravar(|g| g.menu_fixo = fixo)
    }

    /// Muda so' a escolha de agora: outra janela aberta pode ter gravado a outra. O arquivo novo so' toma o lugar do velho
    /// depois de inteiro: disco cheio ou queda no meio nao apagam as escolhas.
    fn gravar(&self, mudar: impl FnOnce(&mut Guardado)) -> io::Result<()> {
        let mut g = ler_arquivo(&self.arquivo, self.guardado.clone());
        mudar(&mut g);
        let parte = self
            .arquivo
            .with_extension(format!("{}.parte", std::process::id()));
        let gravou = File::create(&parte)
            .and_then(|mut f| {
                f.write_all(serde_json::to_string_pretty(&g)?.as_bytes())?;
                f.sync_all()
            })
            .and_then(|()| std::fs::rename(&parte, &self.arquivo));
        if gravou.is_err()
            && let Err(e) = std::fs::remove_file(&parte)
            && e.kind() != io::ErrorKind::NotFound
        {
            tracing::warn!("nao apaguei o pedaco do janela.json: {e}");
        }
        gravou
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
    fn duas_janelas_nao_apagam_a_escolha_uma_da_outra() {
        let pasta = tempfile::tempdir().unwrap();
        let mut uma = Preferencias::ler(pasta.path());
        let mut outra = Preferencias::ler(pasta.path());
        uma.guardar_tema(false).unwrap();
        outra.guardar_menu(true).unwrap();
        let p = Preferencias::ler(pasta.path());
        assert_eq!((p.tema_escuro(), p.menu_fixo()), (Some(false), true));
    }

    /// Quem grava por cima do proprio arquivo o deixa vazio se cair no meio. Aqui o velho nao muda: um segundo nome para ele
    /// continua com a escolha de antes.
    #[test]
    fn o_arquivo_novo_entra_inteiro_no_lugar_do_velho() {
        let pasta = tempfile::tempdir().unwrap();
        let mut p = Preferencias::ler(pasta.path());
        p.guardar_tema(false).unwrap();
        let velho = pasta.path().join("velho.json");
        std::fs::hard_link(pasta.path().join("janela.json"), &velho).unwrap();
        p.guardar_tema(true).unwrap();
        assert!(std::fs::read_to_string(&velho).unwrap().contains("false"));
        assert_eq!(Preferencias::ler(pasta.path()).tema_escuro(), Some(true));
        // trocado de lugar, e nao copiado por cima: do pedaco nao sobra nada
        assert_eq!(std::fs::read_dir(pasta.path()).unwrap().count(), 2);
        std::fs::remove_file(velho).unwrap();
        // e, sem poder trocar, nao sobra pedaco
        std::fs::remove_file(pasta.path().join("janela.json")).unwrap();
        std::fs::create_dir(pasta.path().join("janela.json")).unwrap();
        p.guardar_tema(false).unwrap_err();
        assert_eq!(std::fs::read_dir(pasta.path()).unwrap().count(), 1);
    }

    #[test]
    fn arquivo_estragado_volta_ao_padrao() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::write(pasta.path().join("janela.json"), "{").unwrap();
        assert_eq!(Preferencias::ler(pasta.path()).tema_escuro(), None);
    }
}
