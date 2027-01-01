// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A moldura: barra de titulo, menu e a tela da vez. So' ela troca de tela, para a pergunta de sair morar num lugar so'.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use gpui_kit::component::{TitleBar, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FocusHandle, IntoElement, ParentElement as _,
    Render, Styled as _, Subscription, Task, Window, div,
};

use super::ficha::Ficha;
use super::lista::Lista;
use super::pecas::{avisar, avisar_erro, aviso, confirmar, na_tela, texto};
use super::sessao::Pendente;
use super::tema::{aplicar, tema};
use crate::preferencias::Preferencias;
use crate::servicos::{Ajustes, Falha, Filtro, Qual, Servicos};

/// Para onde ir. Leva o filtro junto: da ficha se volta para a mesma lista.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Destino {
    Lista {
        qual: Qual,
        filtro: Filtro,
        pagina: i64,
        escolhido: Option<i64>,
    },
    Ficha {
        qual: Qual,
        id: Option<i64>,
        filtro: Filtro,
    },
}

impl Destino {
    pub(super) fn lista(qual: Qual) -> Self {
        Self::Lista {
            qual,
            filtro: Filtro::default(),
            pagina: 1,
            escolhido: None,
        }
    }
}

/// O que uma tela conta para a moldura.
pub(super) enum Recado {
    Ir(Destino),
    /// Vai sem perguntar: o registro da ficha nao existe mais.
    Sair(Destino),
    Ajustes(Ajustes),
}

/// Sair no meio deixaria a pessoa sem saber como terminou.
fn esperar(fazendo: &str, window: &mut Window, cx: &mut Context<Raiz>) {
    let recado = format!("Ainda {fazendo}. Espere terminar para sair.");
    avisar(recado, window, cx);
}

pub(super) enum Tela {
    Abrindo,
    NaoAbriu(Falha),
    Lista(Entity<Lista>),
    Ficha(Entity<Ficha>),
}

pub struct Raiz {
    servicos: Option<Servicos>,
    qual: Option<Qual>,
    pub(super) tela: Tela,
    pub(super) ajustes: Ajustes,
    pub(super) preferencias: Preferencias,
    pub(super) sobre_menu: bool,
    pub(super) grupo_aberto: bool,
    pub(super) foco_menu: FocusHandle,
    /// Ha' `janela.log` para onde mandar a pessoa.
    com_registro: bool,
    /// O que impede de fechar a janela, e a sessao do Windows, sem perder nada.
    pub(super) pendente: Arc<Pendente>,
    _abertura: Task<()>,
    _tela: Vec<Subscription>,
}

impl Raiz {
    pub(super) fn new<F>(
        pasta: &Path,
        com_registro: bool,
        abertura: F,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        F: Future<Output = Result<Servicos, Falha>> + 'static,
    {
        let preferencias = Preferencias::ler(pasta);
        aplicar(preferencias.tema_escuro().unwrap_or(true), cx);
        let abertura = cx.spawn_in(window, async move |this, cx| {
            let pronto = async {
                let servicos = abertura.await?;
                let ajustes = servicos.ajustes().await?;
                Ok((servicos, ajustes))
            }
            .await;
            na_tela(this.update_in(cx, |this, window, cx| match pronto {
                Ok((servicos, ajustes)) => {
                    this.servicos = Some(servicos);
                    this.ajustar(ajustes, window, cx);
                    this.mostrar(Destino::lista(Qual::Contatos), window, cx);
                }
                Err(falha) => {
                    this.tela = Tela::NaoAbriu(falha);
                    cx.notify();
                }
            }));
        });
        Self {
            servicos: None,
            qual: None,
            tela: Tela::Abrindo,
            ajustes: Ajustes::default(),
            preferencias,
            sobre_menu: false,
            grupo_aberto: true,
            foco_menu: cx.focus_handle(),
            com_registro,
            pendente: Arc::default(),
            _abertura: abertura,
            _tela: Vec::new(),
        }
    }

    /// O cadastro que esta' na tela: acende o item do menu.
    pub(super) fn qual(&self) -> Option<Qual> {
        self.qual
    }

    fn ajustar(&mut self, ajustes: Ajustes, window: &mut Window, cx: &mut Context<Self>) {
        if self.ajustes == ajustes {
            return;
        }
        window.set_window_title(&ajustes.empresa);
        if self.preferencias.tema_escuro().is_none() && ajustes.tema_escuro != tema(cx).escuro {
            aplicar(ajustes.tema_escuro, cx);
        }
        self.ajustes = ajustes;
        cx.notify();
    }

    /// Troca de tela, com a pergunta se a ficha tem alteracao por salvar.
    pub(super) fn ir(&mut self, destino: Destino, window: &mut Window, cx: &mut Context<Self>) {
        let Tela::Ficha(ficha) = &self.tela else {
            self.mostrar(destino, window, cx);
            return;
        };
        let (fazendo, sujo) = {
            let f = ficha.read(cx);
            (f.fazendo(), f.sujo(cx))
        };
        if let Some(fazendo) = fazendo {
            esperar(fazendo, window, cx);
        } else if sujo {
            let raiz = cx.weak_entity();
            confirmar(
                "Descartar as alterações?",
                "O que você mudou nesta ficha ainda não foi salvo.",
                "Descartar",
                window,
                cx,
                move |window, cx| {
                    let destino = destino.clone();
                    na_tela(raiz.update(cx, |r, cx| r.mostrar(destino, window, cx)));
                },
            );
        } else {
            self.mostrar(destino, window, cx);
        }
    }

    fn mostrar(&mut self, destino: Destino, window: &mut Window, cx: &mut Context<Self>) {
        let Some(servicos) = self.servicos.clone() else {
            return;
        };
        let ajustes = self.ajustes.clone();
        match destino {
            Destino::Lista {
                qual,
                filtro,
                pagina,
                escolhido,
            } => {
                let Some(cadastro) = qual.descricao() else {
                    return;
                };
                let lista = cx.new(|cx| {
                    Lista::new(
                        servicos,
                        qual,
                        cadastro,
                        ajustes,
                        filtro,
                        pagina,
                        escolhido,
                        self.pendente.clone(),
                        window,
                        cx,
                    )
                });
                self._tela = vec![cx.subscribe_in(&lista, window, Self::ouvir)];
                self.tela = Tela::Lista(lista);
                self.qual = Some(qual);
            }
            Destino::Ficha { qual, id, filtro } => {
                let Some(cadastro) = qual.descricao() else {
                    return;
                };
                let ficha = cx.new(|cx| {
                    Ficha::new(servicos, qual, cadastro, ajustes, id, filtro, window, cx)
                });
                self._tela = vec![
                    cx.subscribe_in(&ficha, window, Self::ouvir),
                    cx.observe(&ficha, |this, _, cx| this.conferir_por_salvar(cx)),
                ];
                self.tela = Tela::Ficha(ficha);
                self.qual = Some(qual);
            }
        }
        self.conferir_por_salvar(cx);
        cx.notify();
    }

    fn conferir_por_salvar(&self, cx: &Context<Self>) {
        let sim = match &self.tela {
            Tela::Ficha(f) => {
                let f = f.read(cx);
                f.fazendo().is_some() || f.sujo(cx)
            }
            _ => false,
        };
        self.pendente.por_salvar.store(sim, Ordering::Relaxed);
    }

    fn ouvir<T>(
        &mut self,
        _: &Entity<T>,
        recado: &Recado,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match recado {
            Recado::Ir(d) => self.ir(d.clone(), window, cx),
            Recado::Sair(d) => self.mostrar(d.clone(), window, cx),
            Recado::Ajustes(a) => self.ajustar(a.clone(), window, cx),
        }
    }

    /// A janela pode se fechar agora? Se nao, a pergunta ja' fica na tela.
    pub(super) fn pode_fechar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.pendente.excluindo() {
            // se ela falhar, e' nesta janela que a pessoa fica sabendo
            esperar("excluindo", window, cx);
            return false;
        }
        let Tela::Ficha(ficha) = &self.tela else {
            return true;
        };
        let (fazendo, sujo) = {
            let f = ficha.read(cx);
            (f.fazendo(), f.sujo(cx))
        };
        if let Some(fazendo) = fazendo {
            esperar(fazendo, window, cx);
        } else if sujo && !window.has_active_dialog(cx) {
            // com uma pergunta ja' na tela, e' ela que se responde primeiro
            confirmar(
                "Fechar sem salvar?",
                "O que você mudou nesta ficha ainda não foi salvo.",
                "Fechar",
                window,
                cx,
                |window, _| window.remove_window(),
            );
        }
        fazendo.is_none() && !sujo
    }

    pub(super) fn trocar_tema(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let escuro = !tema(cx).escuro;
        aplicar(escuro, cx);
        let guardou = self.preferencias.guardar_tema(escuro);
        Self::conferir_guardou(guardou, window, cx);
    }

    pub(super) fn trocar_pino(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let fixo = !self.preferencias.menu_fixo();
        let guardou = self.preferencias.guardar_menu(fixo);
        Self::conferir_guardou(guardou, window, cx);
        cx.notify();
    }

    /// A escolha ja' vale nesta janela; se nao deu para guardar, a pessoa sabe que ela some ao fechar.
    fn conferir_guardou(r: std::io::Result<()>, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = r {
            tracing::error!("nao gravei o janela.json: {e}");
            avisar_erro(
                "Não deu para guardar esta escolha. Ela vale até fechar a janela.",
                window,
                cx,
            );
        }
    }

    fn conteudo(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = tema(cx);
        match &self.tela {
            Tela::Abrindo => texto("Abrindo…", t.texto_fraco).p_8().into_any_element(),
            Tela::NaoAbriu(falha) => v_flex()
                .p_8()
                .gap_2()
                .child(aviso(falha, None, cx))
                .when(falha.codigo == "erro_interno", |d| {
                    d.child(texto(
                        if self.com_registro {
                            "O motivo está no arquivo janela.log, na pasta de dados do programa."
                        } else {
                            "O motivo não pôde ser anotado: confira se dá para gravar na pasta de dados do programa."
                        },
                        t.texto_fraco,
                    ))
                })
                .into_any_element(),
            Tela::Lista(l) => l.clone().into_any_element(),
            Tela::Ficha(f) => f.clone().into_any_element(),
        }
    }
}

impl Render for Raiz {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tema(cx);
        let com_menu = matches!(self.tela, Tela::Lista(_) | Tela::Ficha(_));
        v_flex()
            .size_full()
            .text_sm()
            .bg(t.fundo_tela)
            .text_color(t.texto)
            .child(
                TitleBar::new()
                    // no Linux o X pode ser desenhado aqui, e sem isto ele fecha sem perguntar
                    .on_close_window(cx.listener(|this, _, window, cx| {
                        if this.pode_fechar(window, cx) {
                            window.remove_window();
                        }
                    }))
                    .child(texto(self.ajustes.empresa.clone(), t.texto_fraco).text_xs()),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .when(com_menu, |d| d.child(self.menu(window, cx)))
                    .child(div().flex_1().min_w_0().h_full().child(self.conteudo(cx))),
            )
    }
}
