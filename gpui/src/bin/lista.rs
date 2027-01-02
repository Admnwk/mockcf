// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! So' para o benchmark (`docs/METODOLOGIA.md`): a lista de contatos desenhada pelo GPUI, sem banco. O par dela em Blood e'
//! `blood/lista`, com as mesmas medidas, cores e letra.
//!
//! `mockcf-lista --contatos ARQUIVO [--rolar SEGUNDOS --saida ARQUIVO [--atraso MS]]`

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(any(windows, target_os = "linux"))]
fn main() -> ExitCode {
    match programa::rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mockcf-lista: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() -> ExitCode {
    eprintln!("mockcf-lista: esta janela so' existe para Windows e Linux.");
    ExitCode::FAILURE
}

#[cfg(any(windows, target_os = "linux"))]
mod programa {
    use std::cell::RefCell;
    use std::ffi::OsString;
    use std::fmt::Write as _;
    use std::ops::Range;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use gpui_kit::{
        App, AppContext as _, Context, Div, FontWeight, InteractiveElement as _, IntoElement,
        ParentElement as _, Render, SharedString, Styled as _, UniformListScrollHandle, Window,
        WindowBounds, WindowOptions, div, point, px, relative, rgb, size, uniform_list,
    };

    const AQUECER: Duration = Duration::from_secs(1);
    /// Pontos por segundo.
    const VELOCIDADE: f32 = 3_000.;
    const COLUNAS: [(&str, f32); 5] = [
        ("Nome", 3.),
        ("Telefone", 1.7),
        ("Categoria", 1.7),
        ("Cidade", 1.7),
        ("UF", 0.8),
    ];

    /// A letra, que cada sistema ja' traz, e a altura natural dela, que e' a que o outro lado usa.
    const LETRA: (&str, f32) = if cfg!(windows) {
        ("Segoe UI", 1.33)
    } else {
        ("DejaVu Sans", 1.164)
    };

    /// A soma dos pesos: cada coluna leva a sua parte da largura.
    const PESOS: f32 = 8.9;

    struct Contato {
        nome: SharedString,
        telefone: SharedString,
        categoria: SharedString,
        cor: u32,
        cidade: SharedString,
        uf: SharedString,
    }

    /// Um contato por linha: nome, telefone, categoria, cor em hexadecimal, cidade e UF, separados por tabulacao.
    fn ler(arquivo: &Path) -> Result<Vec<Contato>, String> {
        let tudo = std::fs::read_to_string(arquivo).map_err(|e| e.to_string())?;
        let contatos: Option<Vec<Contato>> = tudo
            .lines()
            .map(|linha| {
                let mut c = linha.split('\t');
                let mut texto = || c.next().map(|t| SharedString::from(t.to_owned()));
                Some(Contato {
                    nome: texto()?,
                    telefone: texto()?,
                    categoria: texto()?,
                    cor: u32::from_str_radix(&texto()?, 16).ok()?,
                    cidade: texto()?,
                    uf: texto()?,
                })
            })
            .collect();
        contatos
            .filter(|c| !c.is_empty())
            .ok_or_else(|| format!("{} nao tem contatos", arquivo.display()))
    }

    #[derive(Default)]
    struct Pedido {
        contatos: PathBuf,
        rolar: Option<Duration>,
        saida: PathBuf,
        /// Parado a cada quadro, de proposito: e' a prova de que a conta dos quadros enxerga um atraso.
        atraso: Duration,
    }

    fn pedido(args: impl Iterator<Item = OsString>) -> Result<Pedido, String> {
        let mut p = Pedido::default();
        let mut args = args;
        while let Some(nome) = args.next() {
            let valor = args.next().ok_or("falta o valor da ultima opcao")?;
            let numero = || {
                valor
                    .to_str()
                    .and_then(|v| v.parse::<u32>().ok())
                    .ok_or_else(|| format!("{} nao e' numero", valor.display()))
            };
            match nome.to_str() {
                Some("--contatos") => p.contatos = valor.into(),
                Some("--rolar") => p.rolar = Some(Duration::from_secs(numero()?.into())),
                Some("--saida") => p.saida = valor.into(),
                Some("--atraso") => p.atraso = Duration::from_millis(numero()?.into()),
                _ => return Err(format!("nao conheco {}", nome.display())),
            }
        }
        if p.rolar.is_some() && p.saida.as_os_str().is_empty() {
            return Err("--rolar pede --saida".to_owned());
        }
        Ok(p)
    }

    struct Lista {
        contatos: Rc<Vec<Contato>>,
        rolagem: UniformListScrollHandle,
        pedido: Pedido,
        inicio: Option<Instant>,
        anterior: Option<Instant>,
        quadros: Vec<Duration>,
        /// A hora da posicao que o ultimo quadro desenhou.
        posta: Duration,
        falha: Rc<RefCell<Option<String>>>,
    }

    impl Lista {
        /// Roda uma vez por quadro, antes de desenhar o seguinte.
        fn quadro(&mut self, dura: Duration, window: &mut Window, cx: &mut Context<Self>) {
            if !self.pedido.atraso.is_zero() {
                std::thread::sleep(self.pedido.atraso);
            }
            let agora = Instant::now();
            let inicio = *self.inicio.get_or_insert(agora);
            let passou = agora - inicio;
            if passou >= AQUECER {
                if let Some(a) = self.anterior {
                    self.quadros.push(agora - a);
                }
                self.anterior = Some(agora);
            }
            if passou >= dura {
                *self.falha.borrow_mut() = self.guardar().err();
                cx.quit();
                return;
            }
            let desceu = VELOCIDADE * passou.as_secs_f32();
            self.posta = passou;
            self.rolagem
                .0
                .borrow()
                .base_handle
                .set_offset(point(px(0.), px(-desceu)));
            cx.notify();
            self.pedir(dura, window, cx);
        }

        fn pedir(&self, dura: Duration, window: &Window, cx: &mut Context<Self>) {
            let eu = cx.entity();
            window.on_next_frame(move |window, cx| {
                eu.update(cx, |l, cx| l.quadro(dura, window, cx));
            });
        }

        /// A primeira linha diz quanto desceu, em pontos, e em quantos milissegundos; as outras, o tempo de cada quadro em
        /// microssegundos.
        fn guardar(&self) -> Result<(), String> {
            let real = -f32::from(self.rolagem.0.borrow().base_handle.offset().y);
            let mut s = format!("{real:.0} {}\n", self.posta.as_millis());
            for q in &self.quadros {
                writeln!(s, "{}", q.as_micros()).map_err(|e| e.to_string())?;
            }
            std::fs::write(&self.pedido.saida, s).map_err(|e| e.to_string())
        }
    }

    fn celula(peso: f32) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .w(relative(peso / PESOS))
            .px(px(12.))
    }

    fn linha(c: &Contato) -> Div {
        let [nome, telefone, categoria, cidade, uf] = COLUNAS.map(|(_, peso)| celula(peso));
        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(42.))
            .border_b_1()
            .border_color(rgb(0x28282a))
            .child(
                nome.text_color(rgb(0x66a9f5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(c.nome.clone()),
            )
            .child(telefone.child(c.telefone.clone()))
            .child(
                categoria.child(
                    div()
                        .px(px(8.))
                        .py(px(2.))
                        .rounded(px(6.))
                        .bg(rgb(0x1a1a1e))
                        .text_color(rgb(c.cor))
                        .child(c.categoria.clone()),
                ),
            )
            .child(cidade.child(c.cidade.clone()))
            .child(uf.child(c.uf.clone()))
    }

    impl Render for Lista {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let contatos = self.contatos.clone();
            let titulos = COLUNAS.map(|(nome, peso)| celula(peso).child(nome));
            div()
                .id("janela")
                .flex()
                .flex_col()
                .size_full()
                .bg(rgb(0x101012))
                .font_family(LETRA.0)
                .text_size(px(14.))
                .line_height(relative(LETRA.1))
                .text_color(rgb(0xf5f5f5))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .h(px(34.))
                        .border_b_1()
                        .border_color(rgb(0x28282a))
                        .text_size(px(12.))
                        .text_color(rgb(0xa3a3a7))
                        .children(titulos),
                )
                .child(
                    uniform_list(
                        "linhas",
                        contatos.len(),
                        move |quais: Range<usize>, _, _| {
                            contatos[quais].iter().map(linha).collect()
                        },
                    )
                    .track_scroll(&self.rolagem)
                    .flex_1()
                    .min_h_0(),
                )
        }
    }

    pub(super) fn rodar() -> Result<(), String> {
        let pedido = pedido(std::env::args_os().skip(1))?;
        let contatos = Rc::new(ler(&pedido.contatos)?);
        let falha = Rc::new(RefCell::new(None));
        let dita = falha.clone();
        gpui_kit::application().run(move |cx: &mut App| {
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let opcoes = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1180.), px(780.)), cx)),
                ..WindowOptions::default()
            };
            let nao_abriu = falha.clone();
            let aberta = cx.open_window(opcoes, |window, cx| {
                window.set_window_title("mockcf lista");
                cx.new(|cx| {
                    let l = Lista {
                        contatos,
                        rolagem: UniformListScrollHandle::new(),
                        pedido,
                        inicio: None,
                        anterior: None,
                        quadros: Vec::with_capacity(4_096),
                        posta: Duration::ZERO,
                        falha,
                    };
                    if let Some(dura) = l.pedido.rolar {
                        l.pedir(dura, window, cx);
                    }
                    l
                })
            });
            cx.spawn(async move |cx| {
                let r = aberta.await;
                cx.update(|cx| match r {
                    Ok(_) => cx.activate(true),
                    Err(e) => {
                        *nao_abriu.borrow_mut() = Some(format!("a janela nao abriu: {e:#}"));
                        cx.quit();
                    }
                });
            })
            .detach();
        });
        dita.take().map_or(Ok(()), Err)
    }

    #[cfg(test)]
    #[allow(clippy::unwrap_used)]
    mod testes {
        use super::*;

        #[test]
        fn le_os_contatos_e_recusa_linha_incompleta() {
            let pasta = tempfile::tempdir().unwrap();
            let arquivo = pasta.path().join("c.txt");
            std::fs::write(&arquivo, "Íris Ipê\t(11) 9\tCliente\t4ade80\tBelém\tPA\n").unwrap();
            let c = ler(&arquivo).unwrap();
            assert_eq!(
                (c[0].nome.as_ref(), c[0].cor, c[0].uf.as_ref()),
                ("Íris Ipê", 0x4a_de80, "PA")
            );
            std::fs::write(&arquivo, "Íris Ipê\t(11) 9\n").unwrap();
            assert!(ler(&arquivo).is_err());
            std::fs::write(&arquivo, "").unwrap();
            assert!(ler(&arquivo).is_err());
        }

        #[test]
        fn rolar_sem_saida_nao_comeca() {
            let com = |a: &[&str]| pedido(a.iter().map(OsString::from));
            assert!(com(&["--contatos", "x", "--rolar", "3"]).is_err());
            assert!(com(&["--contatos", "x", "--xyz", "3"]).is_err());
            let p = com(&["--contatos", "x", "--rolar", "3", "--saida", "y"]).unwrap();
            assert_eq!(p.rolar, Some(Duration::from_secs(3)));
        }
    }
}
