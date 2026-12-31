// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:material_ui/material_ui.dart';

import 'casca.dart';
import 'estado.dart';
import 'falhas.dart';
import 'pecas/pecas.dart';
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
      if (mounted) setState(() => _estado = estado);
    } catch (e) {
      final falha = (codigo: codigoDoErro(e), texto: textoDoErro(e));
      if (mounted) setState(() => _falha = falha);
    }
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
          (codigo: _, :final texto) => Aviso(
            texto,
            acao: 'Tentar de novo',
            chave: 'tentar',
            aoTocar: _abrir,
          ),
          null => const Center(child: Text('Abrindo…')),
        },
      ),
    ),
  );
}
