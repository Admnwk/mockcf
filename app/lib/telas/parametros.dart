// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../estado.dart';
import '../falhas.dart';
import '../menu.dart';
import '../pecas/pecas.dart';
import '../ponte/api.dart';
import '../tema.dart';

/// Os parâmetros do sistema, agrupados por guia. Gravam juntos ou não gravam.
class Parametros extends StatefulWidget {
  const Parametros({
    required this.moldura,
    required this.menu,
    required this.guia,
    super.key,
  });

  final GlobalKey<ScaffoldState> moldura;
  final Menu menu;

  /// A guia pedida pelo menu. Vazio: a primeira.
  final String? guia;

  @override
  State<Parametros> createState() => ParametrosState();
}

class ParametrosState extends State<Parametros> {
  final _busca = TextEditingController();
  final _textos = <String, TextEditingController>{};
  final _valores = <String, String>{};
  late String _guia = widget.guia ?? _lista.first.guia;
  ({String texto, bool antiga})? _falha;
  bool _gravando = false;

  List<Parametro> get _lista => EscopoDoEstado.sem(context).parametros;

  @override
  void initState() {
    super.initState();
    _encher();
  }

  @override
  void didUpdateWidget(Parametros oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.guia != widget.guia) {
      _guia = widget.guia ?? _lista.first.guia;
      _busca.clear();
    }
  }

  @override
  void dispose() {
    _busca.dispose();
    for (final t in _textos.values) {
      t.dispose();
    }
    super.dispose();
  }

  void _encher() {
    for (final p in _lista) {
      _valores[p.chave] = p.valor;
      if (p.tipo == TipoParametro.texto) {
        (_textos[p.chave] ??= TextEditingController()).text = p.valor;
      }
    }
  }

  List<Mudanca> get _mudancas => [
    for (final p in _lista)
      if (_valores[p.chave] != p.valor)
        Mudanca(chave: p.chave, valor: _valores[p.chave]!, rev: p.rev),
  ];

  List<Parametro> get _visiveis {
    final q = chaveBusca(texto: _busca.text);
    return [
      for (final p in _lista)
        if (q.isEmpty
            ? p.guia == _guia
            : chaveBusca(texto: '${p.titulo} ${p.chave} ${p.explicacao}')
                  .contains(q))
          p,
    ];
  }

  Future<bool> podeSair() async {
    if (_gravando) {
      avisar(context, 'Ainda salvando. Espere terminar para sair.');
      return false;
    }
    if (_mudancas.isEmpty) return true;
    return confirmar(
      context,
      titulo: 'Descartar as mudanças?',
      mensagem: 'Há parâmetros alterados que ainda não foram salvos.',
      acao: 'Descartar',
    );
  }

  Future<void> _salvar() async {
    final mudancas = _mudancas;
    if (_gravando || mudancas.isEmpty) return;
    FocusScope.of(context).unfocus();
    final estado = EscopoDoEstado.sem(context);
    setState(() {
      _gravando = true;
      _falha = null;
    });
    try {
      final lista = await estado.nucleo.gravarParametros(mudancas: mudancas);
      estado.parametros = lista;
      if (!mounted) return;
      setState(_encher);
      avisar(context, 'Salvo.');
    } catch (e) {
      final antiga = codigoDoErro(e) == 'rev_antiga';
      final texto = textoDoErro(e);
      if (!mounted) return;
      setState(
        () => _falha = (
          antiga: antiga,
          texto: antiga
              ? 'Alguém mudou os parâmetros antes de você. Leia de novo e refaça.'
              : texto,
        ),
      );
    } finally {
      if (mounted) setState(() => _gravando = false);
    }
  }

  Future<void> _reler() async {
    if (_mudancas.isNotEmpty &&
        !await confirmar(
          context,
          titulo: 'Descartar as mudanças?',
          mensagem: 'O que você mudou some, e os parâmetros voltam como estão gravados agora.',
          acao: 'Descartar',
        )) {
      return;
    }
    if (!mounted) return;
    final estado = EscopoDoEstado.sem(context);
    try {
      estado.parametros = await estado.nucleo.parametros();
      if (!mounted) return;
      setState(() {
        _encher();
        _falha = null;
      });
    } catch (e) {
      final texto = textoDoErro(e);
      if (mounted) setState(() => _falha = (texto: texto, antiga: true));
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    final estado = Estado.de(context);
    final guias = {for (final p in estado.parametros) p.guia};
    final visiveis = _visiveis;
    final mudancas = _mudancas.length;
    return Scaffold(
      key: widget.moldura,
      drawer: widget.menu,
      appBar: AppBar(
        titleSpacing: 0,
        title: Padding(
          padding: const EdgeInsets.only(right: 12),
          child: TextField(
            key: const ValueKey('achar'),
            controller: _busca,
            autocorrect: false,
            decoration: const InputDecoration(
              isDense: true,
              hintText: 'Achar uma opção',
              prefixIcon: Icon(Icons.search),
            ),
            onChanged: (_) => setState(() {}),
          ),
        ),
      ),
      bottomNavigationBar: Material(
        color: c.fundo,
        shape: Border(top: BorderSide(color: c.borda)),
        child: SafeArea(
          top: false,
          child: Padding(
            padding: EdgeInsets.fromLTRB(
              10,
              6,
              10,
              6 + MediaQuery.viewInsetsOf(context).bottom,
            ),
            child: OverflowBar(
              alignment: MainAxisAlignment.end,
              spacing: 8,
              children: [
                if (mudancas > 0)
                  TextButton(
                    key: const ValueKey('desfazer'),
                    onPressed: _gravando ? null : () => setState(_encher),
                    child: const Text('Desfazer'),
                  ),
                FilledButton(
                  key: const ValueKey('salvar'),
                  onPressed: mudancas == 0 || _gravando ? null : _salvar,
                  child: Text(
                    mudancas > 1 ? 'Salvar $mudancas mudanças' : 'Salvar',
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
      body: ListView(
        padding: const EdgeInsets.all(10),
        children: [
          Wrap(
            spacing: 8,
            children: [
              for (final g in guias)
                ChoiceChip(
                  key: ValueKey('guia-$g'),
                  label: Text(g),
                  showCheckmark: false,
                  selected: g == _guia && _busca.text.trim().isEmpty,
                  onSelected: (_) => setState(() {
                    _guia = g;
                    _busca.clear();
                  }),
                ),
            ],
          ),
          const SizedBox(height: 8),
          if (_falha case final falha?)
            Aviso(
              falha.texto,
              acao: falha.antiga ? 'Ler de novo' : null,
              chave: 'reler',
              aoTocar: _reler,
            ),
          if (visiveis.isEmpty)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 48),
              child: Center(
                child: Text(
                  'Nenhuma opção com esse nome.',
                  style: TextStyle(color: c.textoFraco),
                ),
              ),
            )
          else
            Cartao(
              child: Column(
                children: [
                  for (final (i, p) in visiveis.indexed) ...[
                    if (i > 0) const Divider(),
                    _parametro(p, c),
                  ],
                ],
              ),
            ),
        ],
      ),
    );
  }

  void _mudar(Parametro p, String valor) =>
      setState(() => _valores[p.chave] = valor);

  Widget _parametro(Parametro p, Cores c) {
    final explicacao = Text(
      p.explicacao,
      style: TextStyle(color: c.textoFraco),
    );
    if (p.tipo == TipoParametro.liga) {
      return SwitchListTile(
        key: ValueKey(p.chave),
        title: Text(p.titulo),
        subtitle: explicacao,
        value: _valores[p.chave] == 'sim',
        onChanged: _gravando ? null : (v) => _mudar(p, v ? 'sim' : 'nao'),
      );
    }
    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(p.titulo, style: const TextStyle(fontSize: 16)),
          explicacao,
          const SizedBox(height: 10),
          if (p.tipo == TipoParametro.texto)
            TextField(
              key: ValueKey(p.chave),
              controller: _textos[p.chave],
              readOnly: _gravando,
              inputFormatters: [LengthLimitingTextInputFormatter(60)],
              decoration: InputDecoration(hintText: p.padrao),
              onChanged: (v) => _mudar(p, v),
            )
          else
            Wrap(
              spacing: 8,
              children: [
                for (final o in p.opcoes)
                  ChoiceChip(
                    key: ValueKey('${p.chave}-${o.valor}'),
                    label: Text(o.rotulo),
                    showCheckmark: false,
                    selected: _valores[p.chave] == o.valor,
                    onSelected: _gravando ? null : (_) => _mudar(p, o.valor),
                  ),
              ],
            ),
        ],
      ),
    );
  }
}
