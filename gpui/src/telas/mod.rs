// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A janela: desenho e ligacao de eventos. O que decide se um dado vale mora no nucleo.

mod ficha;
mod lista;
mod menu;
mod nova_categoria;
mod pecas;
mod raiz;
mod relacao;
mod sessao;
mod tema;
#[cfg(test)]
mod testes;

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::{TitleBar, set_locale};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Entity, KeyBinding, Task, TitlebarOptions, WindowBounds,
    WindowOptions, actions, px, size,
};

pub use raiz::Raiz;

use crate::servicos::{Falha, Servicos};

actions!(
    mockcf,
    [
        Abaixo,
        Acima,
        Primeira,
        Ultima,
        PaginaSeguinte,
        PaginaAnterior,
        Abrir,
        Excluir,
        Novo,
        Buscar,
        Atualizar,
        Salvar,
        Voltar,
        Seguinte,
        Anterior
    ]
);

/// Os atalhos da tela web. `Grade` e' a lista com o foco nas linhas: letra solta so' e' atalho ali, nunca num campo.
fn registrar_atalhos(cx: &mut App) {
    let grade = Some("Grade");
    let lista = Some("Lista");
    let ficha = Some("Ficha");
    cx.bind_keys([
        KeyBinding::new("down", Abaixo, grade),
        KeyBinding::new("up", Acima, grade),
        KeyBinding::new("home", Primeira, grade),
        KeyBinding::new("end", Ultima, grade),
        KeyBinding::new("pagedown", PaginaSeguinte, grade),
        KeyBinding::new("pageup", PaginaAnterior, grade),
        KeyBinding::new("enter", Abrir, grade),
        KeyBinding::new("delete", Excluir, grade),
        KeyBinding::new("/", Buscar, grade),
        KeyBinding::new("ctrl-f", Buscar, lista),
        KeyBinding::new("insert", Novo, lista),
        KeyBinding::new("f5", Atualizar, lista),
        KeyBinding::new("ctrl-s", Salvar, ficha),
        KeyBinding::new("escape", Voltar, ficha),
        KeyBinding::new("pagedown", Seguinte, ficha),
        KeyBinding::new("pageup", Anterior, ficha),
    ]);
}

/// Os componentes, o idioma, o tema e os atalhos. Uma vez, antes da primeira janela.
fn iniciar(cx: &mut App) {
    gpui_kit::init(cx);
    set_locale("pt-BR");
    tema::aplicar(true, cx);
    registrar_atalhos(cx);
}

fn opcoes(cx: &App) -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("mockcf".into()),
            ..TitleBar::title_bar_options()
        }),
        window_bounds: Some(WindowBounds::centered(None, size(px(1180.), px(780.)), cx)),
        window_min_size: Some(size(px(860.), px(520.))),
        // e' por aqui que a barra de tarefas do Linux sabe de que programa e' a janela
        app_id: Some("mockcf".into()),
        ..TitleBar::window_options()
    }
}

/// Abre a janela. O banco chega depois, por `abertura`: a pessoa ve a janela na hora, e o motivo se ele nao abrir.
fn abrir_janela<F>(
    pasta: PathBuf,
    com_registro: bool,
    abertura: F,
    opcoes: WindowOptions,
    cx: &mut App,
) -> Task<gpui_kit::Result<(AnyWindowHandle, Entity<Raiz>)>>
where
    F: Future<Output = Result<Servicos, Falha>> + 'static,
{
    gpui_kit::open_window(opcoes, cx, move |window, cx| {
        let raiz = cx.new(|cx| Raiz::new(&pasta, com_registro, abertura, window, cx));
        let fraca = raiz.downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            fraca
                .update(cx, |r, cx| r.pode_fechar(window, cx))
                .unwrap_or(true)
        });
        raiz
    })
}

/// Abre a janela e volta quando ela se fecha. `false`: ela nem abriu. `com_registro` diz se ha' `janela.log`.
#[must_use]
pub fn executar<F>(pasta: PathBuf, com_registro: bool, abertura: F) -> bool
where
    F: Future<Output = Result<Servicos, Falha>> + 'static,
{
    let abriu = Rc::new(Cell::new(false));
    let conta = abriu.clone();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            iniciar(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let opcoes = opcoes(cx);
            let janela = abrir_janela(pasta, com_registro, abertura, opcoes, cx);
            cx.spawn(async move |cx| match janela.await {
                Ok((janela, raiz)) => {
                    conta.set(true);
                    pecas::na_tela(cx.update_window(janela, |_, window, cx| {
                        sessao::vigiar(window, raiz.read(cx).pendente.clone());
                    }));
                    cx.update(|cx| cx.activate(true));
                }
                Err(e) => {
                    tracing::error!("a janela nao abriu: {e:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
    abriu.get()
}
