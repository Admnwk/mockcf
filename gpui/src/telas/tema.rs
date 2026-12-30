// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As cores, num lugar so'. Sao as mesmas de `web/src/css/temas.css`, e um teste confere. Tres papeis que nao se misturam:
//! `marca` e' quem e' (o selo e a selecao do menu), `acento` e' o que se clica, e `ok`, `alerta` e `ruim` sao estado.

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Global, Hsla, px, rgba};
use mockcf_core::categoria::Cor;

/// Cada cor em `0xRRGGBBAA`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cores {
    fundo: u32,
    fundo_tela: u32,
    superficie: u32,
    superficie_2: u32,
    borda: u32,
    borda_campo: u32,
    texto: u32,
    texto_fraco: u32,
    marca: u32,
    sobre_marca: u32,
    acento: u32,
    sobre_acento: u32,
    acento_texto: u32,
    acento_fundo: u32,
    marca_texto: u32,
    marca_fundo: u32,
    ok: u32,
    ok_texto: u32,
    ok_fundo: u32,
    alerta_texto: u32,
    alerta_fundo: u32,
    ruim: u32,
    ruim_texto: u32,
    ruim_fundo: u32,
}

const ESCURO: Cores = Cores {
    fundo: 0x000000ff,
    fundo_tela: 0x0b0b0dff,
    superficie: 0x101012ff,
    superficie_2: 0x1a1a1eff,
    borda: 0xffffff1a,
    borda_campo: 0xffffff61,
    texto: 0xf5f5f5ff,
    texto_fraco: 0xa3a3a7ff,
    marca: 0xf6821fff,
    sobre_marca: 0x1d1206ff,
    acento: 0x0d6fdcff,
    sobre_acento: 0xffffffff,
    acento_texto: 0x66a9f5ff,
    acento_fundo: 0x0d74e729,
    marca_texto: 0xff9a4dff,
    marca_fundo: 0xf6821f24,
    ok: 0x15803dff,
    ok_texto: 0x4ade80ff,
    ok_fundo: 0x22c55e21,
    alerta_texto: 0xfbbf24ff,
    alerta_fundo: 0xf59e0b21,
    ruim: 0xc62828ff,
    ruim_texto: 0xf87171ff,
    ruim_fundo: 0xef444421,
};

const CLARO: Cores = Cores {
    fundo: 0xffffffff,
    fundo_tela: 0xf7f7f8ff,
    superficie: 0xffffffff,
    superficie_2: 0xefeff1ff,
    borda: 0xe4e4e7ff,
    borda_campo: 0x85858bff,
    texto: 0x1d1d1fff,
    texto_fraco: 0x5f5f64ff,
    acento: 0x0b62c4ff,
    acento_texto: 0x0b62c4ff,
    acento_fundo: 0x0b62c417,
    marca_texto: 0xa84a00ff,
    marca_fundo: 0xf6821f21,
    ok_texto: 0x166534ff,
    ok_fundo: 0x15803d1a,
    alerta_texto: 0x92400eff,
    alerta_fundo: 0xb453091a,
    ruim: 0xb91c1cff,
    ruim_texto: 0xb91c1cff,
    ruim_fundo: 0xb91c1c17,
    ..ESCURO
};

/// As cores em vigor, ja' no formato do desenho.
#[derive(Debug, Clone, Copy)]
pub(super) struct Tema {
    pub(super) escuro: bool,
    pub(super) fundo: Hsla,
    pub(super) fundo_tela: Hsla,
    pub(super) superficie: Hsla,
    pub(super) superficie_2: Hsla,
    pub(super) borda: Hsla,
    pub(super) texto: Hsla,
    pub(super) texto_fraco: Hsla,
    pub(super) marca: Hsla,
    pub(super) sobre_marca: Hsla,
    pub(super) acento: Hsla,
    pub(super) acento_texto: Hsla,
    pub(super) alerta_texto: Hsla,
    pub(super) alerta_fundo: Hsla,
    pub(super) ruim_texto: Hsla,
    cores: Cores,
}

impl Global for Tema {}

fn cor(hexa: u32) -> Hsla {
    rgba(hexa).into()
}

impl Tema {
    fn novo(escuro: bool) -> Self {
        let cores = if escuro { ESCURO } else { CLARO };
        Self {
            escuro,
            fundo: cor(cores.fundo),
            fundo_tela: cor(cores.fundo_tela),
            superficie: cor(cores.superficie),
            superficie_2: cor(cores.superficie_2),
            borda: cor(cores.borda),
            texto: cor(cores.texto),
            texto_fraco: cor(cores.texto_fraco),
            marca: cor(cores.marca),
            sobre_marca: cor(cores.sobre_marca),
            acento: cor(cores.acento),
            acento_texto: cor(cores.acento_texto),
            alerta_texto: cor(cores.alerta_texto),
            alerta_fundo: cor(cores.alerta_fundo),
            ruim_texto: cor(cores.ruim_texto),
            cores,
        }
    }

    /// O texto e o fundo de uma etiqueta.
    pub(super) fn etiqueta(&self, qual: Cor) -> (Hsla, Hsla) {
        let c = &self.cores;
        let (texto, fundo) = match qual {
            Cor::Acento => (c.acento_texto, c.acento_fundo),
            Cor::Marca => (c.marca_texto, c.marca_fundo),
            Cor::Ok => (c.ok_texto, c.ok_fundo),
            Cor::Alerta => (c.alerta_texto, c.alerta_fundo),
            Cor::Ruim => (c.ruim_texto, c.ruim_fundo),
        };
        (cor(texto), cor(fundo))
    }
}

pub(super) fn tema(cx: &App) -> Tema {
    *cx.global::<Tema>()
}

/// Troca o tema de todas as janelas. Os componentes prontos recebem as mesmas cores das pecas desenhadas aqui.
pub(super) fn aplicar(escuro: bool, cx: &mut App) {
    let novo = Tema::novo(escuro);
    cx.set_global(novo);
    let modo = if escuro {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(modo, None, cx);
    let c = novo.cores;
    Theme::update(cx, |t| {
        t.radius = px(6.);
        t.background = cor(c.superficie);
        t.foreground = cor(c.texto);
        t.muted = cor(c.superficie_2);
        t.muted_foreground = cor(c.texto_fraco);
        t.border = cor(c.borda);
        t.input = cor(c.borda_campo);
        t.ring = cor(c.acento);
        t.caret = cor(c.texto);
        t.popover = cor(c.superficie);
        t.popover_foreground = cor(c.texto);
        t.accent = cor(c.superficie_2);
        t.accent_foreground = cor(c.texto);
        t.list_active = cor(c.superficie_2);
        t.list_hover = cor(c.superficie_2);
        t.title_bar = cor(c.fundo);
        t.title_bar_border = cor(c.borda);
        let acento = cor(c.acento);
        t.primary = acento;
        t.primary_hover = acento.opacity(0.9);
        t.primary_active = acento.opacity(0.8);
        t.primary_foreground = cor(c.sobre_acento);
        t.button_primary = acento;
        t.button_primary_hover = acento.opacity(0.9);
        t.button_primary_active = acento.opacity(0.8);
        t.button_primary_foreground = cor(c.sobre_acento);
        let ruim = cor(c.ruim);
        t.danger = cor(c.ruim_texto);
        t.button_danger = ruim;
        t.button_danger_hover = ruim.opacity(0.9);
        t.button_danger_active = ruim.opacity(0.8);
        t.button_danger_foreground = cor(c.sobre_acento);
        t.success = cor(c.ok);
        t.switch = cor(c.borda_campo);
        t.switch_thumb = cor(c.sobre_acento);
    });
}

#[cfg(test)]
mod testes {
    use std::collections::BTreeMap;

    use super::*;

    fn em_mapa(c: &Cores) -> BTreeMap<String, u32> {
        // o `Debug` do struct traz nome e valor de cada campo: cor nova entra na conferencia sozinha
        format!("{c:?}")
            .trim_start_matches("Cores { ")
            .trim_end_matches(" }")
            .split(", ")
            .map(|par| {
                let (nome, valor) = par.split_once(": ").unwrap();
                (nome.replace('_', "-"), valor.parse().unwrap())
            })
            .collect()
    }

    /// `#rrggbb` ou `rgb(r g b / p%)`.
    fn ler_cor(s: &str) -> Option<u32> {
        if let Some(h) = s.strip_prefix('#') {
            return Some(u32::from_str_radix(h, 16).ok()? << 8 | 0xff);
        }
        let dentro = s.strip_prefix("rgb(")?.strip_suffix("%)")?;
        let (rgb, p) = dentro.split_once(" / ")?;
        let mut v = 0;
        for n in rgb.split(' ') {
            v = v << 8 | n.parse::<u32>().ok()?;
        }
        Some(v << 8 | (p.parse::<f64>().ok()? * 2.55).round() as u32)
    }

    fn do_css(bloco: &str) -> BTreeMap<String, u32> {
        let css = include_str!("../../../web/src/css/temas.css");
        let depois = css.split_once(bloco).unwrap().1;
        depois
            .split_once('}')
            .unwrap()
            .0
            .lines()
            .filter_map(|l| {
                let (nome, valor) = l.trim().strip_prefix("--")?.split_once(": ")?;
                let cor = ler_cor(valor.trim_end_matches(';'));
                Some((
                    nome.to_owned(),
                    cor.unwrap_or_else(|| panic!("cor que nao entendo: {l}")),
                ))
            })
            .collect()
    }

    #[test]
    fn as_cores_sao_as_mesmas_da_tela_web() {
        let escuro = do_css("html[data-tema=\"escuro\"] {");
        assert_eq!(em_mapa(&ESCURO), escuro);
        let mut claro = escuro;
        claro.extend(do_css("html[data-tema=\"claro\"] {"));
        assert_eq!(em_mapa(&CLARO), claro);
    }

    #[test]
    fn cor_so_se_escreve_aqui() {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/telas");
        for item in std::fs::read_dir(pasta).unwrap() {
            let caminho = item.unwrap().path();
            if caminho.ends_with("tema.rs") {
                continue;
            }
            let texto = std::fs::read_to_string(&caminho).unwrap();
            for proibido in [
                "rgb(",
                "rgba(",
                "hsl(",
                "hsla(",
                "Hsla {",
                "Hsla::",
                "Rgba",
                "black(",
                "white(",
                "red(",
                "green(",
                "blue(",
                "yellow(",
                "opaque_grey(",
                "gradient(",
                "colors::",
            ] {
                // so' a palavra inteira: `centered(` nao e' `red(`, e `transparent_black()` nao e' cor
                let usa = texto
                    .match_indices(proibido)
                    .any(|(i, _)| !texto[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_'));
                assert!(!usa, "{proibido} em {}", caminho.display());
            }
        }
    }
}
