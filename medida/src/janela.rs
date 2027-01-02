// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! O que se pergunta ao Windows sobre um programa com janela: onde ela esta', como ela aparece e quanto ela gasta.
//! Unico arquivo do medidor com `unsafe`.
#![allow(unsafe_code)]

use std::mem::{size_of, zeroed};
use std::os::windows::io::AsRawHandle;
use std::process::{Child, Command, Stdio};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection, DEVMODEW,
    DIB_RGB_COLORS, DISPLAY_DEVICEW, DeleteDC, DeleteObject, ENUM_CURRENT_SETTINGS,
    EnumDisplayDevicesW, EnumDisplaySettingsW, GdiFlush, GetDC, GetMonitorInfoW,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MONITORINFOEXW, MonitorFromWindow, ReleaseDC, SRCCOPY,
    SelectObject,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectBasicAccountingInformation, JobObjectBasicProcessIdList,
    JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
};
use windows_sys::Win32::System::ProcessStatus::{
    K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX2,
};
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindow,
    IsWindowVisible, PostMessageW, WM_CLOSE,
};
use windows_sys::core::BOOL;

use crate::Falha;
use crate::prazo;
use crate::servidor::Consumo;
use crate::telas::{Foto, Tela};

/// Menor que isto e' dica, sombra ou janela de servico.
const MENOR: (i32, i32) = (300, 200);
/// Processos de um programa so'; o navegador abre perto de dez.
const MAIS_PROCESSOS: usize = 256;

fn sistema(o_que: &str) -> Falha {
    Falha::Servidor(format!("{o_que}: {}", std::io::Error::last_os_error()))
}

fn tamanho<T>() -> u32 {
    // CALADO-OK: nada muda para ninguem; as estruturas do Windows tem poucos bytes
    u32::try_from(size_of::<T>()).unwrap_or(u32::MAX)
}

/// Sem isto o Windows mentiria as medidas da janela numa tela com escala.
pub(crate) fn em_pontos_de_verdade() {
    // SAFETY: so' recebe uma constante. Falha quando ja' foi dito, e ai' ja' vale
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// Um programa e tudo o que ele abriu. Solto, leva todos embora: nada que a medida abriu fica aberto.
#[derive(Debug)]
pub(crate) struct Grupo {
    trabalho: HANDLE,
    filho: Child,
    pub(crate) inicio: Instant,
}

impl Grupo {
    pub(crate) fn abrir(comando: &mut Command) -> Result<Self, Falha> {
        // SAFETY: os dois ponteiros podem ser nulos: seguranca padrao e sem nome
        let trabalho = unsafe { CreateJobObjectW(null(), null()) };
        if trabalho.is_null() {
            return Err(sistema("nao criei o grupo de processos"));
        }
        // SAFETY: estrutura so' de numeros; zero e' "sem limite"
        let mut limite: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
        limite.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `trabalho` esta' aberto, e o tamanho e' o da estrutura passada
        let limitou = unsafe {
            SetInformationJobObject(
                trabalho,
                JobObjectExtendedLimitInformation,
                (&raw const limite).cast(),
                tamanho::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(),
            )
        };
        let inicio = Instant::now();
        let aberto = comando
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let filho = match aberto {
            Ok(f) => f,
            Err(e) => {
                // SAFETY: aberto acima, e ninguem mais o tem
                unsafe { CloseHandle(trabalho) };
                return Err(Falha::Servidor(format!("{comando:?}: {e}")));
            }
        };
        let mut g = Self {
            trabalho,
            filho,
            inicio,
        };
        // um filho aberto antes desta linha ficaria de fora. So' a janela web abre outros processos, e a janela e' de um deles: fora do
        // grupo, ela nao seria achada, e a medida pararia com erro
        // SAFETY: os dois estao abertos
        let entrou = unsafe { AssignProcessToJobObject(trabalho, g.filho.as_raw_handle()) };
        if limitou == 0 || entrou == 0 {
            let e = sistema("nao juntei os processos do programa");
            drop(g.filho.kill());
            return Err(e);
        }
        Ok(g)
    }

    pub(crate) fn processos(&self) -> Result<Vec<u32>, Falha> {
        #[repr(C)]
        struct Lista {
            todos: u32,
            nesta: u32,
            ids: [usize; MAIS_PROCESSOS],
        }
        let mut l = Lista {
            todos: 0,
            nesta: 0,
            ids: [0; MAIS_PROCESSOS],
        };
        // SAFETY: `Lista` tem o desenho de JOBOBJECT_BASIC_PROCESS_ID_LIST, com mais lugares no fim, e o tamanho e' o dela
        let leu = unsafe {
            QueryInformationJobObject(
                self.trabalho,
                JobObjectBasicProcessIdList,
                (&raw mut l).cast(),
                tamanho::<Lista>(),
                null_mut(),
            )
        };
        if leu == 0 {
            return Err(sistema("nao li os processos do programa"));
        }
        Ok(l.ids
            .iter()
            .take(l.nesta as usize)
            .filter_map(|i| u32::try_from(*i).ok())
            .collect())
    }

    /// O processador conta ate' o de quem ja' saiu; a memoria e' a privada em uso, a do Gerenciador de Tarefas.
    pub(crate) fn consumo(&self) -> Result<Consumo, Falha> {
        // SAFETY: estrutura so' de numeros
        let mut conta: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { zeroed() };
        // SAFETY: o tamanho e' o da estrutura passada
        let leu = unsafe {
            QueryInformationJobObject(
                self.trabalho,
                JobObjectBasicAccountingInformation,
                (&raw mut conta).cast(),
                tamanho::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>(),
                null_mut(),
            )
        };
        if leu == 0 {
            return Err(sistema("nao li o processador do programa"));
        }
        let cem_ns = conta.TotalUserTime + conta.TotalKernelTime;
        let mut soma = 0;
        for pid in self.processos()? {
            match memoria(pid) {
                Ok(m) => soma += m,
                // saiu entre a lista e a pergunta: ja' nao gasta
                Err(_) if !self.processos()?.contains(&pid) => {}
                Err(e) => return Err(e),
            }
        }
        if soma == 0 {
            return Err(Falha::Servidor(
                "o programa saiu antes de se ver a memoria".to_owned(),
            ));
        }
        Ok(Consumo {
            memoria: soma,
            processador_ms: u64::try_from(cem_ns).unwrap_or(0) / 10_000, // CALADO-OK: tempo gasto nao e' negativo
        })
    }

    pub(crate) fn saiu(&mut self) -> Result<Option<String>, Falha> {
        Ok(self.filho.try_wait()?.map(|s| s.to_string()))
    }

    /// A janela de um destes processos que esta' na tela, se ja' ha'.
    pub(crate) fn janela(&self) -> Result<Option<Janela>, Falha> {
        let meus = self.processos()?;
        Ok(todas()
            .into_iter()
            .find(|j| meus.contains(&j.processo()) && j.na_tela()))
    }

    /// A pessoa so' ve o que esta' na frente, e o GPUI desenha menos quando nao esta'.
    pub(crate) fn na_frente(&self) -> Result<bool, Falha> {
        // SAFETY: sem argumento; devolve nulo quando nenhuma janela esta' na frente
        let j = Janela(unsafe { GetForegroundWindow() });
        Ok(self.processos()?.contains(&j.processo()))
    }

    /// Fecha como a pessoa fecharia. `false`: nao saiu no prazo, e vai embora a' forca.
    pub(crate) fn fechar(mut self, janela: Janela, prazo: Duration) -> Result<bool, Falha> {
        // SAFETY: janela que ja' se foi so' faz a mensagem nao chegar
        unsafe { PostMessageW(janela.0, WM_CLOSE, 0, 0) };
        let pedido = Instant::now();
        while pedido.elapsed() < prazo {
            if self.filho.try_wait()?.is_some() && self.processos()?.is_empty() {
                return Ok(true);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(false)
    }

    /// A placa de video em que cada processo destes mais desenhou no ultimo segundo, pelo numero que o Windows da' a ela.
    pub(crate) fn placa(&self) -> Result<String, Falha> {
        let ids: Vec<String> = self.processos()?.iter().map(ToString::to_string).collect();
        let pergunta = format!(
            "(Get-Counter '\\GPU Engine(*engtype_3D)\\Utilization Percentage').CounterSamples | \
             Where-Object {{ $_.InstanceName -match '^pid_({})_' }} | Sort-Object CookedValue -Descending | \
             Select-Object -First 1 | ForEach-Object {{ if ($_.CookedValue -gt 0) {{ $_.InstanceName -replace '^.*(luid_0x\\w+_0x\\w+?)_phys.*$', '$1' }} }}",
            ids.join("|")
        );
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", &pergunta]);
        let saida = prazo::rodar(&mut c, Duration::from_secs(20))?;
        let nome = String::from_utf8_lossy(&saida.stdout).trim().to_owned();
        if nome.starts_with("luid_") {
            Ok(nome)
        } else {
            Err(Falha::Servidor(format!(
                "nao sei em que placa de video a lista desenha: {nome}{}",
                String::from_utf8_lossy(&saida.stderr)
            )))
        }
    }
}

impl Drop for Grupo {
    fn drop(&mut self) {
        // SAFETY: aberto em `abrir`, e so' aqui se fecha; o limite posto la' encerra quem sobrou
        unsafe { CloseHandle(self.trabalho) };
        drop(self.filho.wait());
    }
}

fn ate_o_zero(letras: &[u16]) -> String {
    let uteis: Vec<u16> = letras.iter().copied().take_while(|c| *c != 0).collect();
    String::from_utf16_lossy(&uteis)
}

/// O titulo da janela da frente, para dizer a quem mede o que atrapalhou. Nao vai para o arquivo.
pub(crate) fn quem_esta_na_frente() -> String {
    let mut letras = [0_u16; 128];
    // SAFETY: o tamanho passado e' o do vetor
    unsafe { GetWindowTextW(GetForegroundWindow(), letras.as_mut_ptr(), 128) };
    ate_o_zero(&letras)
}

fn memoria(pid: u32) -> Result<u64, Falha> {
    // SAFETY: devolve nulo se o processo nao existe mais
    let p = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if p.is_null() {
        return Err(sistema("nao abri um processo do programa"));
    }
    // SAFETY: estrutura so' de numeros
    let mut m: PROCESS_MEMORY_COUNTERS_EX2 = unsafe { zeroed() };
    m.cb = tamanho::<PROCESS_MEMORY_COUNTERS_EX2>();
    // SAFETY: o processo esta' aberto, e `cb` diz qual das estruturas e'
    let leu = unsafe { K32GetProcessMemoryInfo(p, (&raw mut m).cast(), m.cb) };
    let lida = if leu == 0 {
        Err(sistema("nao li a memoria de um processo do programa"))
    } else {
        Ok(m.PrivateWorkingSetSize as u64)
    };
    // SAFETY: aberto acima
    unsafe { CloseHandle(p) };
    lida
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Janela(HWND);

fn todas() -> Vec<Janela> {
    unsafe extern "system" fn cada(janela: HWND, lista: LPARAM) -> BOOL {
        // SAFETY: `lista` e' o endereco do Vec que `todas` passou, e ela espera esta volta acabar
        unsafe { (*(lista as *mut Vec<Janela>)).push(Janela(janela)) };
        1
    }
    let mut lista: Vec<Janela> = Vec::new();
    // SAFETY: `cada` so' roda durante a chamada, com a lista viva
    unsafe { EnumWindows(Some(cada), (&raw mut lista) as LPARAM) };
    lista
}

impl Janela {
    fn processo(self) -> u32 {
        let mut pid = 0;
        // SAFETY: janela que ja' se foi deixa o zero
        unsafe { GetWindowThreadProcessId(self.0, &raw mut pid) };
        pid
    }

    fn atributo<T: Copy>(self, qual: i32, padrao: T) -> T {
        let mut valor = padrao;
        // SAFETY: cada `qual` usado aqui escreve um valor do tipo e do tamanho pedidos, ou nada
        unsafe {
            DwmGetWindowAttribute(
                self.0,
                qual.cast_unsigned(),
                (&raw mut valor).cast(),
                tamanho::<T>(),
            )
        };
        valor
    }

    /// O contorno que se ve, sem a sombra.
    fn contorno(self) -> RECT {
        self.atributo(DWMWA_EXTENDED_FRAME_BOUNDS, RECT::default())
    }

    /// Minimizada ou coberta ainda existe; fechada, nao.
    pub(crate) fn existe(self) -> bool {
        // SAFETY: so' pergunta
        unsafe { IsWindow(self.0) != 0 }
    }

    fn na_tela(self) -> bool {
        let r = self.contorno();
        // SAFETY: so' pergunta
        let visivel = unsafe { IsWindowVisible(self.0) } != 0;
        visivel
            && self.atributo(DWMWA_CLOAKED, 0_u32) == 0
            && r.right - r.left >= MENOR.0
            && r.bottom - r.top >= MENOR.1
    }

    /// O que a tela mostra no lugar da janela, em tons de cinza, um ponto sim e um nao para cada lado.
    pub(crate) fn fotografar(self) -> Result<Foto, Falha> {
        let r = self.contorno();
        let (largura, altura) = (r.right - r.left, r.bottom - r.top);
        if largura < 2 || altura < 2 {
            return Err(Falha::Servidor("a janela sumiu".to_owned()));
        }
        // SAFETY: estrutura so' de numeros
        let mut desenho: BITMAPINFO = unsafe { zeroed() };
        desenho.bmiHeader = BITMAPINFOHEADER {
            biSize: tamanho::<BITMAPINFOHEADER>(),
            biWidth: largura,
            // negativo: a primeira linha e' a de cima
            biHeight: -altura,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..desenho.bmiHeader
        };
        let mut pontos = null_mut();
        // SAFETY: tudo o que se abre se fecha no fim; `pontos` vale enquanto `mapa` existir, com largura x altura x 4 bytes
        unsafe {
            let tela = GetDC(null_mut());
            let memoria = CreateCompatibleDC(tela);
            let mapa = CreateDIBSection(
                memoria,
                &raw const desenho,
                DIB_RGB_COLORS,
                &raw mut pontos,
                null_mut(),
                0,
            );
            let mut foto = None;
            if !mapa.is_null() && !pontos.is_null() {
                let antes = SelectObject(memoria, mapa);
                let copiou = BitBlt(memoria, 0, 0, largura, altura, tela, r.left, r.top, SRCCOPY);
                GdiFlush();
                if copiou != 0 {
                    let (l, a) = (
                        largura.unsigned_abs() as usize,
                        altura.unsigned_abs() as usize,
                    );
                    let tudo = std::slice::from_raw_parts(pontos.cast::<[u8; 4]>(), l * a);
                    foto = Some(Foto::de(tudo, l));
                }
                SelectObject(memoria, antes);
            }
            if !mapa.is_null() {
                DeleteObject(mapa);
            }
            DeleteDC(memoria);
            ReleaseDC(null_mut(), tela);
            foto.ok_or_else(|| sistema("nao fotografei a janela"))
        }
    }

    /// A tela em que a janela esta'.
    pub(crate) fn tela(self) -> Result<Tela, Falha> {
        // SAFETY: estruturas so' de numeros, com o tamanho dito em cada uma, e chamadas que so' perguntam
        unsafe {
            let monitor = MonitorFromWindow(self.0, MONITOR_DEFAULTTONEAREST);
            let mut info: MONITORINFOEXW = zeroed();
            info.monitorInfo.cbSize = tamanho::<MONITORINFOEXW>();
            let mut modo: DEVMODEW = zeroed();
            modo.dmSize = u16::try_from(size_of::<DEVMODEW>()).unwrap_or(0); // CALADO-OK: tem 220 bytes
            if GetMonitorInfoW(monitor, (&raw mut info).cast::<MONITORINFO>()) == 0
                || EnumDisplaySettingsW(
                    info.szDevice.as_ptr(),
                    ENUM_CURRENT_SETTINGS,
                    &raw mut modo,
                ) == 0
            {
                return Err(sistema("nao sei em que tela a janela esta'"));
            }
            let mut placa: DISPLAY_DEVICEW = zeroed();
            placa.cb = tamanho::<DISPLAY_DEVICEW>();
            let mut nome = String::new();
            for i in 0.. {
                if EnumDisplayDevicesW(null(), i, &raw mut placa, 0) == 0 {
                    break;
                }
                if placa.DeviceName == info.szDevice {
                    nome = ate_o_zero(&placa.DeviceString);
                    break;
                }
            }
            let escala = GetDpiForWindow(self.0) * 100 / 96;
            if nome.is_empty() || escala == 0 {
                return Err(Falha::Servidor(format!(
                    "nao sei a placa de video ou a escala da tela: \"{nome}\", {escala}%"
                )));
            }
            Ok(Tela {
                largura: modo.dmPelsWidth,
                altura: modo.dmPelsHeight,
                por_segundo: modo.dmDisplayFrequency,
                escala,
                placa: nome,
                ..Tela::default()
            })
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn memoria_que_nao_se_le_e_erro_e_nao_zero() {
        assert!(memoria(std::process::id()).unwrap() > 0);
        // numero de processo no Windows e' multiplo de quatro: este nao existe
        assert!(memoria(u32::MAX).is_err());
        let mut g = Grupo::abrir(Command::new("cmd").args(["/c", "exit"])).unwrap();
        while g.saiu().unwrap().is_none() || !g.processos().unwrap().is_empty() {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(g.consumo().is_err());
    }

    #[test]
    fn quem_nao_fecha_no_prazo_e_dito() {
        // nao tem janela que receba o pedido
        let g = Grupo::abrir(Command::new("ping").args(["-n", "30", "127.0.0.1"])).unwrap();
        let fechou = g.fechar(Janela(null_mut()), Duration::from_millis(200));
        assert!(!fechou.unwrap());
    }
}
