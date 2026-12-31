// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:async';
import 'dart:convert';

import 'package:material_ui/material_ui.dart';

import '../chave.dart';
import '../estado.dart';
import '../falhas.dart';
import '../ponte/api.dart';
import '../registro.dart';
import '../tema.dart';
import 'cor.dart';
import 'pecas.dart';

/// Quantas opções aparecem de uma vez. As outras se acham digitando.
const _maximo = 50;

/// Abre a folha para achar um registro de outro cadastro. Vazio: a pessoa desistiu. Na ficha ([criar]) só entram os ativos; no
/// filtro, todos: os registros de uma categoria desativada continuam lá.
Future<Escolha?> escolherRelacao(
  BuildContext context, {
  required Campo campo,
  bool criar = false,
}) => showModalBottomSheet<Escolha>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  showDragHandle: true,
  barrierLabel: 'Fechar',
  builder: (_) => _Folha(campo: campo, criar: criar),
);

typedef _Opcao = ({Escolha escolha, bool desativada});

class _Folha extends StatefulWidget {
  const _Folha({required this.campo, required this.criar});

  final Campo campo;
  final bool criar;

  @override
  State<_Folha> createState() => _FolhaState();
}

class _FolhaState extends State<_Folha> {
  final _texto = TextEditingController();
  List<_Opcao>? _opcoes;
  int _total = 0;
  String? _falha;
  Timer? _espera;
  int _vez = 0;

  @override
  void initState() {
    super.initState();
    _procurar();
  }

  @override
  void dispose() {
    _espera?.cancel();
    _texto.dispose();
    super.dispose();
  }

  Future<void> _procurar() async {
    final vez = ++_vez;
    try {
      final l = await EscopoDoEstado.sem(context).nucleo.listar(
        cadastro: widget.campo.relacao!,
        filtro: Filtro(q: _texto.text, soAtivos: widget.criar),
        porPagina: _maximo,
        pagina: 1,
      );
      final opcoes = [
        for (final r in l.itens.map(Registro.de))
          (escolha: escolhaDe(r), desativada: r['ativa'] == false),
      ];
      if (!mounted || vez != _vez) return;
      setState(() {
        _opcoes = opcoes;
        _total = l.total;
        _falha = null;
      });
    } catch (e) {
      final texto = textoDoErro(e);
      if (!mounted || vez != _vez) return;
      setState(() {
        _opcoes = null;
        _falha = texto;
      });
    }
  }

  Future<void> _criar() async {
    final nova = await showDialog<Escolha>(
      context: context,
      barrierDismissible: false,
      builder: (_) => _NovaCategoria(nome: _texto.text.trim()),
    );
    if (nova != null && mounted) Navigator.pop(context, nova);
  }

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    final opcoes = _opcoes;
    final digitado = _texto.text.trim();
    return Padding(
      // o teclado empurra a folha, em vez de cobrir as opções
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: TextField(
              key: const ValueKey('procurar-relacao'),
              controller: _texto,
              autocorrect: false,
              textInputAction: TextInputAction.search,
              decoration: InputDecoration(
                labelText: widget.campo.rotulo,
                prefixIcon: const Icon(Icons.search),
              ),
              onChanged: (_) {
                setState(() {});
                _espera?.cancel();
                _espera = Timer(const Duration(milliseconds: 150), _procurar);
              },
            ),
          ),
          const SizedBox(height: 8),
          Flexible(
            child: ListView(
              shrinkWrap: true,
              padding: const EdgeInsets.only(bottom: 16),
              children: [
                // em cima: com muitas opções, no fim ninguém acharia
                if (widget.criar)
                  ListTile(
                    key: const ValueKey('criar-relacao'),
                    leading: Icon(Icons.add, color: c.acentoTexto),
                    title: Text(
                      digitado.isEmpty ? 'Criar nova' : 'Criar "$digitado"',
                      style: TextStyle(color: c.acentoTexto),
                    ),
                    onTap: _criar,
                  ),
                if (_falha case final falha?)
                  Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 16),
                    child: Aviso(
                      falha,
                      acao: 'Tentar de novo',
                      aoTocar: _procurar,
                    ),
                  ),
                if (opcoes != null && opcoes.isEmpty)
                  ListTile(
                    title: Text(
                      'Nada com esse nome.',
                      style: TextStyle(color: c.textoFraco),
                    ),
                  ),
                for (final (escolha: o, :desativada)
                    in opcoes ?? const <_Opcao>[])
                  ListTile(
                    key: ValueKey('opcao-${o.id}'),
                    title: Align(
                      alignment: Alignment.centerLeft,
                      child: o.cor == null
                          ? Text(o.nome)
                          : Etiqueta(o.nome, cor: o.cor!),
                    ),
                    trailing: desativada
                        ? Text(
                            'desativada',
                            style: TextStyle(color: c.textoFraco),
                          )
                        : null,
                    onTap: () => Navigator.pop(context, o),
                  ),
                if (opcoes != null && _total > opcoes.length)
                  ListTile(
                    title: Text(
                      'Mostrando ${opcoes.length} de $_total. Digite para achar as outras.',
                      style: TextStyle(color: c.textoFraco),
                    ),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Cria a categoria sem sair da ficha.
class _NovaCategoria extends StatefulWidget {
  const _NovaCategoria({required this.nome});

  final String nome;

  @override
  State<_NovaCategoria> createState() => _NovaCategoriaState();
}

class _NovaCategoriaState extends State<_NovaCategoria> {
  late final _nome = TextEditingController(text: widget.nome);
  String _cor = cores.keys.first;
  String? _erro;
  bool _gravando = false;
  String _chave = novaChave();

  @override
  void dispose() {
    _nome.dispose();
    super.dispose();
  }

  Future<void> _salvar() async {
    if (_gravando) return;
    setState(() {
      _gravando = true;
      _erro = null;
    });
    try {
      final json = await EscopoDoEstado.sem(context).nucleo.salvar(
        cadastro: 'categorias',
        corpo: jsonEncode({
          'nome': _nome.text,
          'cor': _cor,
          'ativa': true,
          'chave': _chave,
        }),
      );
      final nova = escolhaDe(Registro.de(json));
      if (mounted) Navigator.pop(context, nova);
    } catch (e) {
      // já avisada, a pessoa pode salvar de novo: vale como outro cadastro
      if (chaveGasta(codigoDoErro(e))) _chave = novaChave();
      final texto = textoDoErro(e);
      if (!mounted) return;
      setState(() {
        _erro = texto;
        _gravando = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !_gravando,
    child: AlertDialog(
      title: const Text('Nova categoria'),
      scrollable: true,
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          TextField(
            key: const ValueKey('nova-nome'),
            controller: _nome,
            autofocus: true,
            readOnly: _gravando,
            textCapitalization: TextCapitalization.sentences,
            decoration: InputDecoration(labelText: 'Nome', errorText: _erro),
            onSubmitted: (_) => _salvar(),
          ),
          const SizedBox(height: 16),
          EscolhaDeCor(
            rotulo: 'Cor da etiqueta',
            valor: _cor,
            aoMudar: _gravando ? null : (v) => setState(() => _cor = v),
          ),
        ],
      ),
      actions: [
        TextButton(
          onPressed: _gravando ? null : () => Navigator.pop(context),
          child: const Text('Cancelar'),
        ),
        FilledButton(
          key: const ValueKey('nova-criar'),
          onPressed: _gravando ? null : _salvar,
          child: const Text('Criar'),
        ),
      ],
    ),
  );
}
