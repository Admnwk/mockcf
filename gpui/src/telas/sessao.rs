// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O Windows encerrando a sessao, por sair da conta, desligar ou atualizar. O GPUI responde "pode" sem perguntar a ninguem, e
//! a ficha por salvar iria junto. Aqui a janela responde primeiro: com algo por salvar ela segura, e o Windows mostra o motivo
//! e deixa a pessoa voltar ou encerrar assim mesmo.
//!
//! E' o unico lugar da janela com `unsafe`: a mensagem so' chega por uma funcao do Windows.
#![allow(unsafe_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    WM_ENDSESSION, WM_NCDESTROY, WM_QUERYENDSESSION,
};
use windows_sys::w;

/// So' distingue esta funcao de outra que a mesma janela venha a ter.
const NOSSA: usize = 1;

/// Enquanto `por_salvar` for verdade, a janela segura o fim da sessao.
pub(super) fn vigiar(window: &Window, por_salvar: Arc<AtomicBool>) {
    let hwnd = match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get() as HWND,
        outro => {
            tracing::warn!("sem aviso ao encerrar a sessao: {outro:?}");
            return;
        }
    };
    if !ligar(hwnd, por_salvar) {
        tracing::warn!("sem aviso ao encerrar a sessao: o Windows recusou");
    }
}

fn ligar(hwnd: HWND, por_salvar: Arc<AtomicBool>) -> bool {
    let dado = Arc::into_raw(por_salvar);
    // SAFETY: o `dado` vale ate' a janela se destruir, quando `responder` o devolve; se o Windows recusa, volta aqui mesmo.
    unsafe {
        let ligou = SetWindowSubclass(hwnd, Some(responder), NOSSA, dado as usize) != 0;
        if !ligou {
            drop(Arc::from_raw(dado));
        }
        ligou
    }
}

unsafe extern "system" fn responder(
    hwnd: HWND,
    mensagem: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    dado: usize,
) -> LRESULT {
    let dado = dado as *const AtomicBool;
    // SAFETY: o Windows chama na thread da janela, com o `dado` de `ligar`, que so' se solta na ultima mensagem dela.
    unsafe {
        match mensagem {
            WM_QUERYENDSESSION if (*dado).load(Ordering::Relaxed) => {
                ShutdownBlockReasonCreate(hwnd, w!("Há uma ficha com alterações por salvar."));
                return 0;
            }
            // a pessoa desistiu de encerrar: o motivo vale so' para aquela vez
            WM_ENDSESSION if wparam == 0 => {
                ShutdownBlockReasonDestroy(hwnd);
            }
            WM_NCDESTROY => {
                RemoveWindowSubclass(hwnd, Some(responder), NOSSA);
                drop(Arc::from_raw(dado));
            }
            _ => {}
        }
        DefSubclassProc(hwnd, mensagem, wparam, lparam)
    }
}

#[cfg(test)]
mod testes {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SendMessageW,
    };

    use super::*;

    #[test]
    fn so_segura_a_sessao_com_algo_por_salvar() {
        let por_salvar = Arc::new(AtomicBool::new(false));
        // SAFETY: uma janela que nunca aparece, criada, usada e destruida nesta thread.
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                w!("STATIC"),
                null(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            );
            assert!(!hwnd.is_null());
            assert!(ligar(hwnd, por_salvar.clone()));
            let pode = || SendMessageW(hwnd, WM_QUERYENDSESSION, 0, 0) != 0;
            assert!(pode());
            por_salvar.store(true, Ordering::Relaxed);
            assert!(!pode());
            SendMessageW(hwnd, WM_ENDSESSION, 0, 0);
            por_salvar.store(false, Ordering::Relaxed);
            assert!(pode());
            assert_eq!(Arc::strong_count(&por_salvar), 2);
            DestroyWindow(hwnd);
        }
        assert_eq!(
            Arc::strong_count(&por_salvar),
            1,
            "a janela saiu e nao soltou"
        );
    }
}
