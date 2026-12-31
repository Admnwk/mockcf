// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:material_ui/material_ui.dart';

import 'casca.dart';
import 'estado.dart';
import 'falhas.dart';
import 'pecas/pecas.dart';
import 'ponte/api.dart';
import 'tema.dart';

/// Por onde o programa inteiro mostra um recado curto.
final recados = GlobalKey<ScaffoldMessengerState>();

class Aplicativo extends StatefulWidget {
  const Aplicativo({required this.pasta, this.abrir = Estado.abrir, super.key});

  /// Prepara a biblioteca do núcleo e diz onde os dados moram.
  final Future<String> Function() pasta;

  /// Abre o banco da pasta.
  final Future<Estado> Function(String pasta) abrir;

  @override
  State<Aplicativo> createState() => _AplicativoState();
}

class _AplicativoState extends State<Aplicativo> {
  Estado? _estado;
  ({String codigo, String texto})? _falha;
  String? _pasta;

  /// A cópia que pode tomar o lugar do banco que não abre.
  Copia? _copia;
  bool _voltando = false;

  @override
  void initState() {
    super.initState();
    _abrir();
  }

  @override
  void dispose() {
    _estado?.nucleo.fechar();
    super.dispose();
  }

  Future<void> _abrir() async {
    setState(() => _falha = null);
    try {
      final estado = await widget.abrir(_pasta ??= await widget.pasta());
      if (!mounted) return await estado.nucleo.fechar();
      setState(() => _estado = estado);
    } catch (e) {
      await _naoAbriu(e);
    }
  }

  /// O que houve e o que dá para fazer. No aparelho ninguém alcança a pasta do banco: quem volta uma cópia é o aplicativo.
  Future<void> _naoAbriu(Object erro, {Copia? tentada}) async {
    final codigo = codigoDoErro(erro);
    var texto = textoDoErro(erro);
    Copia? copia;
    final houve = switch (codigo) {
      'banco_estragado' => 'O arquivo do banco está estragado.',
      'banco_sumiu' => 'O arquivo do banco sumiu.',
      _ => null,
    };
    if (houve != null) {
      try {
        copia = await copiaParaVoltar(pasta: _pasta!);
        texto = copia == null
            ? '$houve Não há cópia que sirva. Limpar os dados do aplicativo, nas configurações do aparelho, começa do zero '
                  'e apaga também as cópias.'
            : '$houve A cópia mais nova é de ${_dia(copia)}.';
      } catch (e) {
        texto = '$houve Não consegui usar uma cópia: ${textoDoErro(e)}';
      }
    }
    if (tentada != null) {
      texto = 'Não consegui voltar à cópia de ${_dia(tentada)}. $texto';
    }
    if (!mounted) return;
    setState(() {
      _falha = (codigo: codigo, texto: texto);
      _copia = copia;
    });
  }

  Future<void> _voltarCopia(BuildContext context, Copia copia) async {
    final guarda = _falha?.codigo == 'banco_estragado'
        ? ' O banco estragado fica guardado.'
        : '';
    final sim = await confirmar(
      context,
      titulo: 'Voltar à cópia?',
      mensagem: 'O que foi feito depois de ${_dia(copia)} se perde.$guarda',
      acao: 'Voltar à cópia',
    );
    if (!sim || !mounted || _voltando) return;
    setState(() {
      _falha = null;
      _copia = null;
      _voltando = true;
    });
    final bool voltou;
    try {
      voltou = await voltarCopia(pasta: _pasta!, nome: copia.nome);
    } catch (e) {
      await _naoAbriu(e, tentada: copia);
      return;
    } finally {
      if (mounted) setState(() => _voltando = false);
    }
    if (!mounted) return;
    await _abrir();
    if (_estado == null || !voltou) return;
    // a tela que recebe o recado ainda vai nascer
    WidgetsBinding.instance.addPostFrameCallback(
      (_) => recados.currentState?.showSnackBar(
        SnackBar(content: Text('O banco voltou à cópia de ${_dia(copia)}.')),
      ),
    );
  }

  /// `2026-12-31 14:05` como a pessoa lê.
  static String _dia(Copia c) {
    final [dia, hora] = c.quando.split(' ');
    return '${dia.split('-').reversed.join('/')}, $hora';
  }

  @override
  Widget build(BuildContext context) {
    final estado = _estado;
    if (estado == null) return _moldura(escuro, _abertura(), 'mockcf');
    return EscopoDoEstado(
      estado: estado,
      child: Builder(
        builder: (context) {
          final e = Estado.de(context);
          return _moldura(
            e.temaEscuro ? escuro : claro,
            const Casca(),
            e.empresa,
          );
        },
      ),
    );
  }

  Widget _moldura(Cores cores, Widget inicio, String titulo) => MaterialApp(
    debugShowCheckedModeBanner: false,
    scaffoldMessengerKey: recados,
    title: titulo,
    theme: temaDe(cores),
    // o texto que o Flutter escreve sozinho (copiar, colar, voltar) também em português
    locale: const Locale('pt', 'BR'),
    supportedLocales: const [Locale('pt', 'BR')],
    localizationsDelegates: GlobalMaterialLocalizations.delegates,
    builder: (_, tela) =>
        AnnotatedRegion(value: barrasDoSistema(cores), child: tela!),
    home: inicio,
  );

  Widget _abertura() => Scaffold(
    body: SafeArea(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: switch (_falha) {
          // tentar de novo não muda a versão do banco: só o aplicativo novo abre
          (codigo: 'banco_mais_novo', :final texto) => Aviso(texto),
          (codigo: _, :final texto) => Builder(
            builder: (context) => Aviso(
              texto,
              acao: 'Tentar de novo',
              chave: 'tentar',
              aoTocar: _abrir,
              antes: switch (_copia) {
                final copia? => (
                  acao: 'Voltar à cópia mais nova',
                  chave: 'voltar-copia',
                  aoTocar: () => _voltarCopia(context, copia),
                ),
                null => null,
              },
            ),
          ),
          null => Center(
            child: Text(_voltando ? 'Voltando à cópia…' : 'Abrindo…'),
          ),
        },
      ),
    ),
  );
}
