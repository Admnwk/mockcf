// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:material_ui/material_ui.dart';

import '../tema.dart';

/// Uma etiqueta colorida: a categoria de um contato, a cor de uma categoria.
class Etiqueta extends StatelessWidget {
  const Etiqueta(this.texto, {required this.cor, super.key});

  final String texto;
  final String cor;

  @override
  Widget build(BuildContext context) {
    final (letra, fundo) = Cores.de(context).etiqueta(cor);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 2),
      decoration: BoxDecoration(
        color: fundo,
        border: Border.all(color: letra),
        borderRadius: BorderRadius.circular(999),
      ),
      child: Text(
        texto,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(color: letra, fontSize: 12),
      ),
    );
  }
}

/// O recado de falha, com o que dá para fazer a respeito.
class Aviso extends StatelessWidget {
  const Aviso(
    this.texto, {
    this.acao,
    this.aoTocar,
    this.chave,
    this.antes,
    super.key,
  });

  final String texto;
  final String? acao;
  final VoidCallback? aoTocar;

  /// A chave do botão, para achá-lo num teste.
  final String? chave;

  /// Outro botão, na frente do primeiro.
  final ({String acao, String chave, VoidCallback aoTocar})? antes;

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    return Semantics(
      liveRegion: true,
      container: true,
      child: Container(
        width: double.infinity,
        margin: const EdgeInsets.only(bottom: 12),
        padding: const EdgeInsets.fromLTRB(14, 10, 8, 10),
        decoration: BoxDecoration(
          color: c.ruimFundo,
          borderRadius: BorderRadius.circular(8),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(texto, style: TextStyle(color: c.ruimTexto)),
            if (antes case final b?)
              TextButton(
                key: ValueKey(b.chave),
                onPressed: b.aoTocar,
                child: Text(b.acao),
              ),
            if (acao case final acao?)
              TextButton(
                key: ValueKey(chave ?? acao),
                onPressed: aoTocar,
                child: Text(acao),
              ),
          ],
        ),
      ),
    );
  }
}

/// Leva a tela ao topo, onde mora o [Aviso]: com ela rolada, ele nasceria fora da vista e o botão pareceria não ter feito nada.
void mostrarOTopo(ScrollController rolagem) {
  if (rolagem.hasClients) rolagem.jumpTo(0);
}

/// A moldura de um grupo de campos ou de números.
class Cartao extends StatelessWidget {
  const Cartao({
    required this.child,
    this.margem = const EdgeInsets.only(bottom: 12),
    super.key,
  });

  final Widget child;
  final EdgeInsets margem;

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    return Container(
      width: double.infinity,
      margin: margem,
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: c.superficie,
        border: Border.all(color: c.borda),
        borderRadius: BorderRadius.circular(10),
      ),
      // o toque desenha a tinta aqui, e não atrás do fundo
      child: Material(type: MaterialType.transparency, child: child),
    );
  }
}

/// Pergunta antes do que não tem volta. Tocar fora é o mesmo que cancelar.
Future<bool> confirmar(
  BuildContext context, {
  required String titulo,
  required String mensagem,
  required String acao,
}) async {
  final sim = await showDialog<bool>(
    context: context,
    builder: (context) {
      final c = Cores.de(context);
      return AlertDialog(
        title: Text(titulo),
        content: Text(mensagem),
        actions: [
          TextButton(
            key: const ValueKey('cancelar'),
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            key: const ValueKey('confirmar'),
            style: FilledButton.styleFrom(
              backgroundColor: c.ruim,
              foregroundColor: c.sobreAcento,
            ),
            onPressed: () => Navigator.pop(context, true),
            child: Text(acao),
          ),
        ],
      );
    },
  );
  return sim ?? false;
}

Future<bool> confirmarExclusao(BuildContext context, String nome) => confirmar(
  context,
  titulo: 'Excluir',
  mensagem: 'Excluir "$nome"? Não dá para desfazer.',
  acao: 'Excluir',
);

/// Os botões de baixo. Sobem com o teclado, para salvar ficar à mão; na tela deitada, onde os dois não cabem com o campo,
/// voltam quando ele fecha.
class BarraDeBaixo extends StatelessWidget {
  const BarraDeBaixo({
    required this.alinhar,
    required this.children,
    super.key,
  });

  final MainAxisAlignment alinhar;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    final teclado = MediaQuery.viewInsetsOf(context).bottom;
    if (teclado > 0 && MediaQuery.sizeOf(context).height - teclado < 300) {
      return const SizedBox.shrink();
    }
    return Material(
      color: c.fundo,
      shape: Border(top: BorderSide(color: c.borda)),
      child: SafeArea(
        top: false,
        child: Padding(
          padding: EdgeInsets.fromLTRB(10, 6, 10, 6 + teclado),
          child: OverflowBar(
            alignment: alinhar,
            overflowAlignment: OverflowBarAlignment.end,
            spacing: 8,
            children: children,
          ),
        ),
      ),
    );
  }
}

/// O recado curto que some sozinho. O novo toma o lugar do que ainda estiver na tela.
void avisar(BuildContext context, String texto) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(texto)));
}
