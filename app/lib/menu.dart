// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:material_ui/material_ui.dart';

import 'casca.dart';
import 'estado.dart';
import 'falhas.dart';
import 'pecas/pecas.dart';
import 'tema.dart';

typedef _Item = ({String id, String rotulo, Destino para});
typedef _Grupo = ({
  String id,
  String rotulo,
  IconData icone,
  List<_Item> filhos,
});

/// O menu inteiro. Tela nova entra aqui e em `casca.dart`.
final List<_Grupo> _grupos = [
  (
    id: 'grupo-cadastro',
    rotulo: 'Cadastro',
    icone: Icons.contacts,
    filhos: [
      (id: 'menu-contatos', rotulo: 'Contatos', para: destino('contatos')),
      (
        id: 'menu-categorias',
        rotulo: 'Categorias',
        para: destino('categorias'),
      ),
    ],
  ),
  (
    id: 'grupo-sistema',
    rotulo: 'Sistema',
    icone: Icons.settings,
    filhos: [
      (id: 'menu-resumo', rotulo: 'Resumo', para: destino('resumo')),
      (
        id: 'menu-parametros',
        rotulo: 'Parâmetros',
        para: destino('parametros'),
      ),
      (
        id: 'menu-aparencia',
        rotulo: 'Aparência',
        para: destino('parametros', guia: 'Aparência'),
      ),
    ],
  ),
];

/// A gaveta do menu: uma linha liga os itens, e a marca acende onde a pessoa está. Num celular os dois grupos cabem abertos.
class Menu extends StatelessWidget {
  const Menu({required this.onde, required this.ir, super.key});

  final Destino onde;
  final ValueChanged<Destino> ir;

  bool _aqui(_Item i) => i.para.tela == onde.tela && i.para.guia == onde.guia;

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    final estado = Estado.de(context);
    return Drawer(
      child: SafeArea(
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(12, 10, 12, 10),
              child: Row(
                children: [
                  ExcludeSemantics(
                    child: Container(
                      width: 40,
                      height: 32,
                      alignment: Alignment.center,
                      decoration: BoxDecoration(
                        color: c.marca,
                        borderRadius: BorderRadius.circular(6),
                      ),
                      child: Text(
                        'CF',
                        textScaler: TextScaler.noScaling,
                        style: TextStyle(
                          color: c.sobreMarca,
                          fontSize: 12,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Text(
                      estado.empresa,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(fontWeight: FontWeight.w700),
                    ),
                  ),
                ],
              ),
            ),
            const Divider(),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.symmetric(vertical: 8),
                child: Column(
                  children: [for (final g in _grupos) _grupo(g, c)],
                ),
              ),
            ),
            const Divider(),
            ListTile(
              key: const ValueKey('tema'),
              leading: Icon(
                estado.temaEscuro ? Icons.light_mode : Icons.dark_mode,
                color: c.textoFraco,
              ),
              title: Text(estado.temaEscuro ? 'Tema claro' : 'Tema escuro'),
              onTap: () => _trocarTema(context, estado),
            ),
          ],
        ),
      ),
    );
  }

  Widget _grupo(_Grupo g, Cores c) {
    final daqui = g.filhos.any(_aqui);
    return Column(
      key: ValueKey(g.id),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 6),
          child: Row(
            children: [
              Icon(g.icone, size: 20, color: daqui ? c.marca : c.textoFraco),
              const SizedBox(width: 14),
              Expanded(
                child: Semantics(
                  header: true,
                  child: Text(g.rotulo, style: TextStyle(color: c.textoFraco)),
                ),
              ),
            ],
          ),
        ),
        Container(
          margin: const EdgeInsets.only(left: 25, right: 10),
          decoration: BoxDecoration(
            border: Border(left: BorderSide(color: c.borda)),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [for (final i in g.filhos) _item(i, c)],
          ),
        ),
      ],
    );
  }

  Widget _item(_Item i, Cores c) {
    final aqui = _aqui(i);
    return Semantics(
      selected: aqui,
      button: true,
      child: InkWell(
        key: ValueKey(i.id),
        onTap: () => ir(i.para),
        child: Container(
          constraints: const BoxConstraints(minHeight: 48),
          alignment: Alignment.centerLeft,
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
          decoration: BoxDecoration(
            color: aqui ? c.superficie2 : null,
            border: Border(
              left: BorderSide(
                width: 2,
                color: aqui ? c.marca : c.marca.withValues(alpha: 0),
              ),
            ),
          ),
          child: Text(
            i.rotulo,
            style: TextStyle(
              color: aqui ? c.texto : c.textoFraco,
              fontWeight: aqui ? FontWeight.w600 : null,
            ),
          ),
        ),
      ),
    );
  }

  Future<void> _trocarTema(BuildContext context, Estado estado) async {
    try {
      await estado.alternarTema();
    } catch (e) {
      textoDoErro(e);
      if (context.mounted) {
        avisar(context, 'O tema mudou, mas não consegui guardar a escolha.');
      }
    }
  }
}
