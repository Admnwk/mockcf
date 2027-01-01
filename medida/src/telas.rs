// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! As janelas: quanto demoram a mostrar a lista, quanto gastam e como ela rola. So' no Windows, num computador com placa de video.

// fora dele ficam so' as contas, para os testes
#![cfg_attr(not(windows), allow(dead_code))]

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::Falha;
use crate::conta::percentil;

/// Quantos pontos podem mudar sem a foto deixar de ser a mesma: 0,5%.
const FOLGA_DA_FOTO: usize = 200;
/// Diferenca de tom que o olho nao ve.
const MESMO_TOM: u8 = 8;
/// Pontos por segundo que a lista desce.
const VELOCIDADE: f64 = 3_000.0;

/// A tela em que se mediu.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tela {
    pub largura: u32,
    pub altura: u32,
    /// Quantas vezes por segundo ela se renova.
    pub por_segundo: u32,
    /// Em porcento.
    pub escala: u32,
    /// A placa de video em que ela esta' ligada.
    pub placa: String,
    /// Rodadas repetidas porque outra janela passou a' frente.
    pub repetidas: u32,
    /// Milissegundos entre uma foto e a seguinte, na mediana: a folga do tempo ate' a lista aparecer. Com mais de um tamanho de banco, a
    /// maior.
    pub entre_fotos: u32,
    /// Se os programas comparados desenharam na mesma placa. So' na lista do GPUI e do Blood.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesma_placa: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Foto {
    largura: usize,
    tons: Vec<u8>,
}

impl Foto {
    /// Um ponto sim e um nao para cada lado, em tons de cinza.
    pub(crate) fn de(pontos: &[[u8; 4]], largura: usize) -> Self {
        let tons = pontos
            .chunks(largura.max(1))
            .step_by(2)
            .flat_map(|linha| linha.iter().step_by(2))
            .map(|[b, g, r, _]| {
                let soma = u16::from(*b) + 2 * u16::from(*g) + u16::from(*r);
                u8::try_from(soma / 4).unwrap_or(u8::MAX) // CALADO-OK: a media de quatro bytes cabe num byte
            })
            .collect();
        Self { largura, tons }
    }

    pub(crate) fn mesma(&self, outra: &Self) -> bool {
        self.largura == outra.largura
            && self.tons.len() == outra.tons.len()
            && self
                .tons
                .iter()
                .zip(&outra.tons)
                .filter(|(a, b)| a.abs_diff(**b) > MESMO_TOM)
                .count()
                * FOLGA_DA_FOTO
                <= self.tons.len()
    }

    /// Para alguem olhar: formato PGM, que so' tem um cabecalho antes dos pontos.
    fn arquivo(&self) -> Vec<u8> {
        let largura = self.largura.div_ceil(2).max(1);
        let mut v = format!("P5\n{largura} {}\n255\n", self.tons.len() / largura).into_bytes();
        v.extend_from_slice(&self.tons);
        v
    }
}

/// A primeira foto igual a' ultima, desde que nenhuma depois dela seja diferente.
fn quando_ficou(fotos: &[(f64, Foto)]) -> Option<f64> {
    let (_, ultima) = fotos.last()?;
    fotos
        .iter()
        .rev()
        .take_while(|(_, f)| f.mesma(ultima))
        .last()
        .map(|(t, _)| *t)
}

/// O que a lista escreve depois de rolar.
#[derive(Debug, PartialEq)]
struct Rolagem {
    /// Milissegundos entre um quadro e o seguinte.
    quadros: Vec<f64>,
}

impl Rolagem {
    /// A primeira linha traz quanto desceu, em pontos, e em quantos milissegundos; as outras, os quadros em microssegundos.
    fn ler(texto: &str) -> Result<Self, Falha> {
        let ruim = || Falha::Resposta("a lista nao escreveu os quadros como se espera".to_owned());
        let mut linhas = texto.lines();
        let (desceu, passou) = linhas
            .next()
            .and_then(|l| l.split_once(' '))
            .ok_or_else(ruim)?;
        let desceu: f64 = desceu.parse().map_err(|_| ruim())?;
        let passou: f64 = passou.parse().map_err(|_| ruim())?;
        let devia = VELOCIDADE * passou / 1_000.0;
        // quem nao anda o que devia desenhou outra coisa, ou contou quadro que nao mostrou
        if devia <= 0.0 || (desceu - devia).abs() > devia * 0.02 {
            return Err(Falha::Resposta(format!(
                "a lista desceu {desceu} pontos, e devia descer {devia:.0}"
            )));
        }
        let quadros: Vec<f64> = linhas
            .map(|l| l.parse::<f64>().map(|us| us / 1_000.0))
            .collect::<Result<_, _>>()
            .map_err(|_| ruim())?;
        if quadros.len() < 20 {
            return Err(Falha::Resposta(format!(
                "so' {} quadros: pouco para medir",
                quadros.len()
            )));
        }
        Ok(Self { quadros })
    }

    #[allow(clippy::cast_precision_loss)]
    fn medidas(&self, da_tela: u32) -> Vec<(&'static str, f64)> {
        let n = self.quadros.len() as f64;
        let no_ritmo = 1.5 * 1_000.0 / f64::from(da_tela.max(1));
        let bons = self.quadros.iter().filter(|q| **q <= no_ritmo).count() as f64;
        let mut m = vec![
            (QUADROS, n * 1_000.0 / self.quadros.iter().sum::<f64>()),
            (NO_RITMO, 100.0 * bons / n),
        ];
        for (nome, parte) in [
            ("entre quadros, p50 (ms)", 50),
            ("entre quadros, p95 (ms)", 95),
            ("entre quadros, p99 (ms)", 99),
        ] {
            m.extend(percentil(&self.quadros, parte).map(|v| (nome, v)));
        }
        m
    }
}

/// Nestas duas o maior ganha.
pub const QUADROS: &str = "quadros por segundo";
pub const NO_RITMO: &str = "quadros no ritmo da tela (%)";

/// Ao trocar a janela da frente, o Windows fica um instante sem nenhuma.
const TROCA: Duration = Duration::from_millis(300);
/// O prazo para a janela que acabou de aparecer passar a' frente.
const CHEGAR: Duration = Duration::from_secs(1);

/// Se a janela ficou na frente do comeco ao fim, olhada de instante em instante.
#[derive(Debug, Default)]
struct Frente {
    /// A ultima vez em que estava na frente; antes da primeira, quando se comecou a olhar.
    desde: Option<Instant>,
    chegou: bool,
    perdeu: bool,
}

impl Frente {
    fn olhar(&mut self, na_frente: bool, agora: Instant) {
        let folga = if self.chegou { TROCA } else { CHEGAR };
        let desde = *self.desde.get_or_insert(agora);
        if na_frente {
            self.chegou = true;
            self.desde = Some(agora);
        } else if agora - desde > folga {
            self.perdeu = true;
        }
    }

    fn valeu(&self) -> bool {
        self.chegou && !self.perdeu
    }
}

#[cfg(windows)]
pub use no_windows::{abertura, grafico};

#[cfg(windows)]
mod no_windows {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use super::{Foto, Frente, Rolagem, Tela, quando_ficou};
    use crate::conta::percentil;
    use crate::janela::{Grupo, Janela, em_pontos_de_verdade, quem_esta_na_frente};
    use crate::servidor::{Consumo, Programa};
    use crate::testes::Medidor;
    use crate::{Falha, massa, prazo};

    const MEGA: f64 = 1024.0 * 1024.0;
    const ESPERA: Duration = Duration::from_secs(30);
    /// Quantas vezes uma rodada se repete por outra janela ter passado a' frente.
    const TENTATIVAS: u32 = 5;
    const CONTATOS_DA_LISTA: u32 = 50_000;
    /// Na abertura que da' a referencia. O navegador com perfil novo pode ficar segundos em branco antes da lista.
    const PARAR_NA_REFERENCIA: Duration = Duration::from_secs(6);
    /// De quanto em quanto se olha quem esta' na frente.
    const OLHAR: Duration = Duration::from_millis(50);
    /// O atraso plantado em cada quadro, na prova.
    const PLANTADO_MS: u32 = 50;

    #[derive(Clone, Copy)]
    struct Tempos {
        /// Sem mudar por isto, a janela acabou de desenhar.
        parar: Duration,
        /// Depois de a lista aparecer, ate' olhar o que se gastou.
        assentar: Duration,
        parada: Duration,
        /// Quanto a lista rola, em segundos, com um de aquecimento.
        rolar: u32,
    }

    impl Tempos {
        fn de(ensaio: bool) -> Self {
            let s = Duration::from_secs;
            if ensaio {
                Self {
                    parar: s(3),
                    assentar: s(1),
                    parada: s(1),
                    rolar: 3,
                }
            } else {
                Self {
                    parar: s(3),
                    assentar: s(5),
                    parada: s(5),
                    rolar: 8,
                }
            }
        }
    }

    enum Rodada<T> {
        Valeu(T),
        /// Outra janela passou a' frente.
        Atras,
    }

    struct Abertura {
        janela_ms: f64,
        lista_ms: f64,
        gasto: Consumo,
        parada: Option<Consumo>,
        foto: Foto,
        tela: Tela,
        entre_fotos: Option<f64>,
        /// `false`: nao saiu no prazo, e foi encerrada a' forca.
        fechou: bool,
    }

    fn ms(d: Duration) -> f64 {
        d.as_secs_f64() * 1_000.0
    }

    #[allow(clippy::cast_precision_loss)]
    fn mb(bytes: u64) -> f64 {
        bytes as f64 / MEGA
    }

    /// Espera a janela aparecer; o tempo e' o do pedido de abrir ate' ve-la.
    fn esperar_janela(grupo: &mut Grupo) -> Result<(Janela, f64), Falha> {
        loop {
            if let Some(j) = grupo.janela()? {
                return Ok((j, ms(grupo.inicio.elapsed())));
            }
            if let Some(saiu) = grupo.saiu()? {
                return Err(Falha::Servidor(format!("saiu sem abrir janela ({saiu})")));
            }
            if grupo.inicio.elapsed() > ESPERA {
                return Err(Falha::Servidor("nao abriu janela nenhuma".to_owned()));
            }
            sleep(Duration::from_millis(1));
        }
    }

    /// Espera, sem deixar de olhar quem esta' na frente.
    fn vigiar(grupo: &Grupo, frente: &mut Frente, tempo: Duration) -> Result<(), Falha> {
        let inicio = Instant::now();
        loop {
            frente.olhar(grupo.na_frente()?, Instant::now());
            let falta = tempo.saturating_sub(inicio.elapsed());
            if falta.is_zero() {
                return Ok(());
            }
            sleep(falta.min(OLHAR));
        }
    }

    fn abrir(
        comando: &mut Command,
        tempos: Tempos,
        com_parada: bool,
    ) -> Result<Rodada<Abertura>, Falha> {
        let mut grupo = Grupo::abrir(comando)?;
        let (janela, janela_ms) = esperar_janela(&mut grupo)?;
        // so' se guarda a foto que mudou; o tempo e' o de depois de tira-la, com a janela ja' daquele jeito
        let mut fotos: Vec<(f64, Foto)> = Vec::new();
        let mut entre = Vec::new();
        let mut antes = Instant::now();
        let mut mudou = Instant::now();
        let mut frente = Frente::default();
        loop {
            // quem passou a' frente pode estar por cima: a foto ja' nao e' desta janela
            frente.olhar(grupo.na_frente()?, Instant::now());
            if frente.perdeu {
                return Ok(Rodada::Atras);
            }
            let foto = janela.fotografar()?;
            let agora = Instant::now();
            entre.push(ms(agora - antes));
            antes = agora;
            if fotos.last().is_none_or(|(_, f)| *f != foto) {
                if fotos.last().is_none_or(|(_, f)| !f.mesma(&foto)) {
                    mudou = agora;
                }
                fotos.push((ms(agora - grupo.inicio), foto));
            }
            if mudou.elapsed() >= tempos.parar {
                break;
            }
            if grupo.inicio.elapsed() > ESPERA {
                return Err(Falha::Servidor("a janela nao para de mudar".to_owned()));
            }
        }
        let Some(lista_ms) = quando_ficou(&fotos) else {
            return Err(Falha::Servidor("nao fotografei a janela".to_owned()));
        };
        let falta = (Duration::from_secs_f64(lista_ms / 1_000.0) + tempos.assentar)
            .saturating_sub(grupo.inicio.elapsed());
        vigiar(&grupo, &mut frente, falta)?;
        let gasto = grupo.consumo()?;
        let parada = if com_parada {
            Some(entre_dois(&grupo, &mut frente, tempos.parada)?)
        } else {
            None
        };
        let tela = janela.tela()?;
        let foto = fotos.pop().map(|(_, f)| f).unwrap_or(janela.fotografar()?);
        let fechou = grupo.fechar(janela, ESPERA)?;
        if !frente.valeu() {
            return Ok(Rodada::Atras);
        }
        Ok(Rodada::Valeu(Abertura {
            janela_ms,
            lista_ms,
            gasto,
            parada,
            foto,
            tela,
            entre_fotos: percentil(&entre, 50),
            fechou,
        }))
    }

    /// O que se gastou em `tempo`: o processador so' dele, e a memoria no fim.
    fn entre_dois(grupo: &Grupo, frente: &mut Frente, tempo: Duration) -> Result<Consumo, Falha> {
        let antes = grupo.consumo()?;
        vigiar(grupo, frente, tempo)?;
        let depois = grupo.consumo()?;
        Ok(Consumo {
            memoria: depois.memoria,
            processador_ms: depois.processador_ms - antes.processador_ms,
        })
    }

    #[allow(clippy::cast_precision_loss)]
    fn por_segundo(c: Consumo, tempo: Duration) -> f64 {
        c.processador_ms as f64 / tempo.as_secs_f64()
    }

    /// Repete ate' a janela ficar na frente do comeco ao fim. A rodada lenta nao se repete.
    fn valendo<T>(
        repetidas: &mut u32,
        mut rodar: impl FnMut() -> Result<Rodada<T>, Falha>,
    ) -> Result<T, Falha> {
        for _ in 0..TENTATIVAS {
            match rodar()? {
                Rodada::Valeu(v) => return Ok(v),
                Rodada::Atras => {
                    eprintln!("repete: na frente esta' \"{}\"", quem_esta_na_frente());
                    *repetidas += 1;
                }
            }
            sleep(Duration::from_secs(1));
        }
        Err(Falha::Servidor(format!(
            "outra janela passou a' frente em {TENTATIVAS} tentativas seguidas; deixe o computador quieto"
        )))
    }

    const PARADA: &str = "lista parada";

    struct Aberturas<'a> {
        teste: &'a str,
        com_parada: bool,
        /// Onde ficam as fotos de referencia.
        fotos: &'a Path,
    }

    /// Cada programa abre uma vez sem contar, e a foto dela e' a referencia; depois, as rodadas intercaladas.
    fn rodadas_de_abrir(
        m: &mut Medidor<'_>,
        a: &Aberturas<'_>,
        comando: impl Fn(&Programa) -> Command,
        tela: &mut Tela,
    ) -> Result<(), Falha> {
        let tempos = Tempos::de(m.medidas().ensaio);
        let com_calma = Tempos {
            parar: PARAR_NA_REFERENCIA,
            ..tempos
        };
        let mut referencias = Vec::new();
        for p in m.ordem(1) {
            let r = valendo(&mut tela.repetidas, || {
                abrir(&mut comando(p), com_calma, false)
            })?;
            let arquivo = format!("{} {}.pgm", a.teste, p.nome)
                .replace(['[', ']', ','], "")
                .replace(' ', "-");
            std::fs::write(a.fotos.join(arquivo), r.foto.arquivo())?;
            *tela = Tela {
                repetidas: tela.repetidas,
                entre_fotos: tela.entre_fotos,
                ..r.tela
            };
            referencias.push((p.nome.clone(), r.foto));
        }
        let mut entre = Vec::new();
        for rodada in 1..=m.medidas().rodadas {
            for p in m.ordem(rodada) {
                let r = valendo(&mut tela.repetidas, || {
                    abrir(&mut comando(p), tempos, a.com_parada)
                })?;
                entre.extend(r.entre_fotos);
                let igual = referencias
                    .iter()
                    .any(|(n, f)| *n == p.nome && f.mesma(&r.foto));
                for (ruim, motivo) in [
                    (!igual, "a janela terminou diferente da referencia"),
                    (!r.fechou, "a janela nao fechou quando se pediu"),
                ] {
                    if ruim {
                        let motivo = format!("{}: {motivo}", p.nome);
                        m.anular(a.teste, &motivo);
                        if a.com_parada {
                            m.anular(PARADA, &motivo);
                        }
                    }
                }
                for (medida, valor) in [
                    ("janela na tela (ms)", r.janela_ms),
                    ("lista na tela (ms)", r.lista_ms),
                    (
                        "processador ao abrir (ms)",
                        ms(Duration::from_millis(r.gasto.processador_ms)),
                    ),
                    ("memória (MB)", mb(r.gasto.memoria)),
                ] {
                    m.anotar(a.teste, medida, &p.nome, rodada, valor, 0);
                }
                if let Some(c) = r.parada {
                    let cada = por_segundo(c, tempos.parada);
                    m.anotar(
                        PARADA,
                        "processador (ms por segundo)",
                        &p.nome,
                        rodada,
                        cada,
                        0,
                    );
                    m.anotar(PARADA, "memória (MB)", &p.nome, rodada, mb(c.memoria), 0);
                }
            }
            eprintln!("{}: rodada {rodada} de {}", a.teste, m.medidas().rodadas);
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        if let Some(v) = percentil(&entre, 50) {
            tela.entre_fotos = tela.entre_fotos.max(v.round() as u32);
        }
        Ok(())
    }

    /// As duas janelas do cadastro. `servidor` cria os bancos; o da janela web e o da nativa sao o mesmo arquivo copiado.
    pub fn abertura(
        m: &mut Medidor<'_>,
        servidor: &Programa,
        contatos: &[u32],
        fotos: &Path,
    ) -> Result<Tela, Falha> {
        em_pontos_de_verdade();
        let mut tela = Tela::default();
        for n in contatos {
            let mut pastas = Vec::new();
            for p in m.ordem(1) {
                let pasta = m.copia_do_banco(servidor, *n, &format!("janela-{}-{n}", p.nome))?;
                pastas.push((p.nome.clone(), pasta));
            }
            let comando = |p: &Programa| {
                let mut c = Command::new(&p.exe);
                c.args(&p.argumentos);
                if let Some((_, pasta)) = pastas.iter().find(|(n, _)| *n == p.nome) {
                    c.arg("--dados").arg(pasta);
                }
                c
            };
            let a = Aberturas {
                teste: &format!("abrir a janela [{n}]"),
                com_parada: false,
                fotos,
            };
            rodadas_de_abrir(m, &a, comando, &mut tela)?;
        }
        Ok(tela)
    }

    struct Lista<'a> {
        contatos: &'a Path,
        saida: PathBuf,
    }

    impl Lista<'_> {
        fn comando(&self, p: &Programa) -> Command {
            let mut c = Command::new(&p.exe);
            c.arg("--contatos").arg(self.contatos);
            c
        }

        fn rolando(&self, p: &Programa, segundos: u32, atraso: Option<u32>) -> Command {
            let mut c = self.comando(p);
            c.args(["--rolar", &segundos.to_string()])
                .arg("--saida")
                .arg(&self.saida);
            if let Some(a) = atraso {
                c.args(["--atraso", &a.to_string()]);
            }
            c
        }

        /// Uma rolagem inteira. `durante` recebe a janela um segundo depois de ela aparecer.
        fn rolar<T>(
            &self,
            comando: &mut Command,
            durante: impl FnOnce(&Grupo, &mut Frente, Janela) -> Result<T, Falha>,
        ) -> Result<Rodada<(Rolagem, T)>, Falha> {
            if self.saida.exists() {
                std::fs::remove_file(&self.saida)?;
            }
            let mut grupo = Grupo::abrir(comando)?;
            let (janela, _) = esperar_janela(&mut grupo)?;
            let mut frente = Frente::default();
            vigiar(&grupo, &mut frente, Duration::from_secs(1))?;
            let visto = durante(&grupo, &mut frente, janela)?;
            while grupo.saiu()?.is_none() {
                // a janela some um pouco antes de o programa sair, e ai' ja' nao ha' quadro
                let na_frente = grupo.na_frente()?;
                if janela.existe() {
                    frente.olhar(na_frente, Instant::now());
                }
                if grupo.inicio.elapsed() > ESPERA {
                    return Err(Falha::Servidor("a lista nao parou de rolar".to_owned()));
                }
                sleep(Duration::from_millis(20));
            }
            if !frente.valeu() {
                return Ok(Rodada::Atras);
            }
            let rolagem = Rolagem::ler(&std::fs::read_to_string(&self.saida)?)?;
            Ok(Rodada::Valeu((rolagem, visto)))
        }
    }

    /// A placa de video em que cada processo destes mais desenhou no ultimo segundo, pelo numero que o Windows da' a ela.
    fn placa(grupo: &Grupo) -> Result<String, Falha> {
        let ids: Vec<String> = grupo.processos()?.iter().map(ToString::to_string).collect();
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

    /// Antes de valer: um atraso plantado aparece na conta dos quadros, a janela muda enquanto rola, e todos desenham na mesma placa.
    fn provar(
        m: &Medidor<'_>,
        lista: &Lista<'_>,
        placas_diferentes: bool,
        repetidas: &mut u32,
    ) -> Result<bool, Falha> {
        let mut placas = Vec::new();
        for p in m.ordem(1) {
            let lento = valendo(repetidas, || {
                lista.rolar(
                    &mut lista.rolando(p, 3, Some(PLANTADO_MS)),
                    |_, _, _| Ok(()),
                )
            })?;
            let meio = percentil(&lento.0.quadros, 50).unwrap_or(0.0); // CALADO-OK: sem quadro, a linha seguinte recusa
            if meio < f64::from(PLANTADO_MS) {
                return Err(Falha::Servidor(format!(
                    "{}: com {PLANTADO_MS} ms plantados em cada quadro, a conta diz {meio:.1}",
                    p.nome
                )));
            }
            let (rolagem, (diferentes, qual)) = valendo(repetidas, || {
                lista.rolar(&mut lista.rolando(p, 7, None), |grupo, frente, janela| {
                    let inicio = Instant::now();
                    let mut vistas: Vec<Foto> = Vec::new();
                    while inicio.elapsed() < Duration::from_secs(1) {
                        frente.olhar(grupo.na_frente()?, Instant::now());
                        let f = janela.fotografar()?;
                        if vistas.last().is_none_or(|v| *v != f) {
                            vistas.push(f);
                        }
                    }
                    Ok((vistas.len(), placa(grupo)?))
                })
            })?;
            eprintln!(
                "prova, {}: plantado {meio:.1} ms; {diferentes} fotos diferentes num segundo; {} quadros; {qual}",
                p.nome,
                rolagem.quadros.len()
            );
            if diferentes < 10 {
                return Err(Falha::Servidor(format!(
                    "{}: a janela quase nao muda enquanto rola",
                    p.nome
                )));
            }
            placas.push(qual);
        }
        let distintas: BTreeSet<&String> = placas.iter().collect();
        if distintas.len() > 1 {
            let recado = format!("os programas desenham em placas de video diferentes: {placas:?}");
            if !placas_diferentes {
                return Err(Falha::Servidor(recado));
            }
            eprintln!("AVISO: {recado}");
        }
        Ok(distintas.len() <= 1)
    }

    /// A mesma lista nos dois lados: abrir, parada e rolando.
    pub fn grafico(
        m: &mut Medidor<'_>,
        placas_diferentes: bool,
        fotos: &Path,
    ) -> Result<Tela, Falha> {
        em_pontos_de_verdade();
        let tempos = Tempos::de(m.medidas().ensaio);
        let contatos = m.pasta().join("contatos.txt");
        std::fs::write(&contatos, massa::em_texto(CONTATOS_DA_LISTA))?;
        let lista = Lista {
            contatos: &contatos,
            saida: m.pasta().join("quadros.txt"),
        };
        let mut tela = Tela::default();
        let mesma_placa = provar(m, &lista, placas_diferentes, &mut tela.repetidas)?;
        let a = Aberturas {
            teste: "abrir a lista",
            com_parada: true,
            fotos,
        };
        rodadas_de_abrir(m, &a, |p| lista.comando(p), &mut tela)?;
        let teste = "rolar a lista";
        let medido = Duration::from_secs(u64::from(tempos.rolar).saturating_sub(3).max(1));
        for rodada in 1..=m.medidas().rodadas {
            for p in m.ordem(rodada) {
                let (rolagem, gasto) = valendo(&mut tela.repetidas, || {
                    lista.rolar(
                        &mut lista.rolando(p, tempos.rolar, None),
                        |grupo, frente, _| entre_dois(grupo, frente, medido),
                    )
                })?;
                for (medida, valor) in rolagem.medidas(tela.por_segundo) {
                    m.anotar(teste, medida, &p.nome, rodada, valor, rolagem.quadros.len());
                }
                let cada = por_segundo(gasto, medido);
                m.anotar(
                    teste,
                    "processador (ms por segundo)",
                    &p.nome,
                    rodada,
                    cada,
                    0,
                );
                m.anotar(teste, "memória (MB)", &p.nome, rodada, mb(gasto.memoria), 0);
            }
            eprintln!("{teste}: rodada {rodada} de {}", m.medidas().rodadas);
        }
        tela.mesma_placa = Some(mesma_placa);
        Ok(tela)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn foto(tom: u8, mudados: usize) -> Foto {
        let mut tons = vec![tom; 1_000];
        tons.iter_mut().take(mudados).for_each(|t| *t = 200);
        Foto { largura: 100, tons }
    }

    #[test]
    fn a_foto_guarda_um_ponto_de_cada_quatro() {
        let mut pontos = vec![[0, 0, 0, 255]; 6 * 4];
        pontos[2 * 6 + 4] = [255, 255, 255, 255];
        let f = Foto::de(&pontos, 6);
        assert_eq!(f.tons, [0, 0, 0, 0, 0, 255]);
        assert!(f.arquivo().starts_with(b"P5\n3 2\n255\n"));
    }

    #[test]
    fn meio_por_cento_ainda_e_a_mesma_foto() {
        assert!(foto(0, 0).mesma(&foto(0, 5)));
        assert!(!foto(0, 0).mesma(&foto(0, 6)));
        // tom que o olho nao separa
        assert!(foto(0, 0).mesma(&foto(8, 0)));
        assert!(!foto(0, 0).mesma(&foto(9, 0)));
        let outra = Foto {
            largura: 50,
            ..foto(0, 0)
        };
        assert!(!foto(0, 0).mesma(&outra));
    }

    #[test]
    fn a_lista_apareceu_quando_parou_de_mudar() {
        let (vazia, cheia) = (foto(0, 0), foto(0, 300));
        let f = |t: f64, f: &Foto| (t, f.clone());
        assert_eq!(quando_ficou(&[]), None);
        assert_eq!(
            quando_ficou(&[f(1.0, &vazia), f(2.0, &cheia), f(3.0, &cheia)]),
            Some(2.0)
        );
        // apareceu, sumiu e voltou: vale a volta
        let pisca = [f(1.0, &cheia), f(2.0, &vazia), f(3.0, &cheia)];
        assert_eq!(quando_ficou(&pisca), Some(3.0));
    }

    #[test]
    fn coberta_por_um_instante_vale_e_por_mais_repete() {
        let t = Instant::now();
        let depois = |ms: u64| t + Duration::from_millis(ms);
        let olhada = |vezes: &[(bool, u64)]| {
            let mut f = Frente::default();
            vezes.iter().for_each(|(na, ms)| f.olhar(*na, depois(*ms)));
            f.valeu()
        };
        assert!(olhada(&[
            (false, 0),
            (true, 900),
            (false, 950),
            (true, 1_000)
        ]));
        // passou a' frente no meio, e ja' tinha saido no fim
        assert!(!olhada(&[
            (true, 0),
            (false, 50),
            (false, 350),
            (true, 400)
        ]));
        assert!(!olhada(&[(true, 0), (false, 400)]));
        assert!(!olhada(&[(false, 0), (false, 50)]));
        // rodou atras de outra, e so' apareceu no fim
        assert!(!olhada(&[(false, 0), (false, 6_000), (true, 6_020)]));
    }

    fn escrita(primeira: &str, quadros: &[u32]) -> String {
        let quadros: Vec<String> = quadros.iter().map(ToString::to_string).collect();
        format!("{primeira}\n{}\n", quadros.join("\n"))
    }

    #[test]
    fn os_quadros_viram_medidas() {
        let mut quadros = vec![16_000; 90];
        quadros.extend([48_000; 10]);
        let r = Rolagem::ler(&escrita("9000 3000", &quadros)).unwrap();
        let m = r.medidas(60);
        let valor = |nome: &str| m.iter().find(|(n, _)| *n == nome).unwrap().1;
        assert!((valor(QUADROS) - 52.08).abs() < 0.01);
        assert!((valor(NO_RITMO) - 90.0).abs() < 0.01);
        assert!((valor("entre quadros, p50 (ms)") - 16.0).abs() < 0.01);
        assert!((valor("entre quadros, p95 (ms)") - 48.0).abs() < 0.01);
        // numa tela mais rapida, os mesmos 16 ms ja' sao atraso
        assert_eq!(r.medidas(165)[1], (NO_RITMO, 0.0));
    }

    #[test]
    fn quem_nao_andou_o_que_devia_nao_vale() {
        let quadros = [16_000; 100];
        assert!(Rolagem::ler(&escrita("9170 3000", &quadros)).is_ok());
        for ruim in [
            escrita("8000 3000", &quadros),
            escrita("0 0", &quadros),
            escrita("9000", &quadros),
            escrita("9000 3000", &quadros[..19]),
            escrita("9000 3000", &quadros) + "x\n",
            String::new(),
        ] {
            assert!(Rolagem::ler(&ruim).is_err(), "{ruim}");
        }
    }
}
