// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:material_ui/material_ui.dart';

import '../casca.dart';
import '../estado.dart';
import '../falhas.dart';
import '../menu.dart';
import '../pecas/pecas.dart';
import '../ponte/api.dart' as nucleo;
import '../tema.dart';

/// Quantos há de cada coisa. Tocar no número abre a lista.
class Resumo extends StatefulWidget {
  const Resumo({
    required this.moldura,
    required this.menu,
    required this.ir,
    super.key,
  });

  final GlobalKey<ScaffoldState> moldura;
  final Menu menu;
  final ValueChanged<Destino> ir;

  @override
  State<Resumo> createState() => _ResumoState();
}

class _ResumoState extends State<Resumo> {
  nucleo.Resumo? _resumo;
  String? _falha;

  @override
  void initState() {
    super.initState();
    _ler();
  }

  Future<void> _ler() async {
    try {
      final r = await EscopoDoEstado.sem(context).nucleo.resumo();
      if (!mounted) return;
      setState(() {
        _resumo = r;
        _falha = null;
      });
    } catch (e) {
      final texto = textoDoErro(e);
      if (mounted) setState(() => _falha = texto);
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    final r = _resumo;
    return Scaffold(
      key: widget.moldura,
      drawer: widget.menu,
      appBar: AppBar(titleSpacing: 0, title: Text(Estado.de(context).empresa)),
      body: SafeArea(
        top: false,
        child: RefreshIndicator(
          onRefresh: _ler,
          child: ListView(
            physics: const AlwaysScrollableScrollPhysics(),
            padding: const EdgeInsets.all(10),
            children: [
              if (_falha case final falha?)
                Aviso(
                  falha,
                  acao: 'Tentar de novo',
                  chave: 'tentar',
                  aoTocar: _ler,
                ),
              if (r != null)
                for (final (rotulo, valor, para) in [
                  ('Contatos', r.contatos, destino('contatos')),
                  (
                    'Contatos ativos',
                    r.ativos,
                    destino('contatos', soAtivos: true),
                  ),
                  ('Categorias', r.categorias, destino('categorias')),
                ])
                  Cartao(
                    child: ListTile(
                      key: ValueKey('resumo-$rotulo'),
                      title: Text(rotulo),
                      trailing: Text(
                        '$valor',
                        style: TextStyle(
                          color: c.texto,
                          fontSize: 22,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                      onTap: () => widget.ir(para),
                    ),
                  ),
              if (r != null)
                Cartao(
                  child: ListTile(
                    key: const ValueKey('resumo-copia'),
                    title: const Text('Última cópia do banco'),
                    trailing: Text(
                      r.ultimaCopia?.split('-').reversed.join('/') ?? 'Nenhuma',
                    ),
                    onTap: () => widget.ir(destino('parametros')),
                  ),
                ),
              Padding(
                padding: const EdgeInsets.all(8),
                child: Text(
                  'mockcf ${nucleo.versao()} · o banco fica neste aparelho, e o aplicativo não usa a rede.',
                  style: TextStyle(color: c.textoFraco),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
