// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:material_ui/material_ui.dart';

import 'menu.dart';
import 'telas/lista.dart';
import 'telas/parametros.dart';
import 'telas/resumo.dart';

/// Uma tela do menu. `soAtivos` e `guia` são como ela abre.
typedef Destino = ({String tela, bool soAtivos, String? guia});

Destino destino(String tela, {bool soAtivos = false, String? guia}) =>
    (tela: tela, soAtivos: soAtivos, guia: guia);

/// Quem troca de tela pelo menu. A ficha abre por cima, com o "voltar" do aparelho.
class Casca extends StatefulWidget {
  const Casca({super.key});

  @override
  State<Casca> createState() => _CascaState();
}

class _CascaState extends State<Casca> {
  static final _inicio = destino('contatos');

  Destino _onde = _inicio;

  /// Uma por tela: a gaveta de uma nunca aparece aberta na outra.
  GlobalKey<ScaffoldState> _moldura = GlobalKey();
  final _parametros = GlobalKey<ParametrosState>();

  Future<void> _ir(Destino para) async {
    _moldura.currentState?.closeDrawer();
    final mesmaTela = para.tela == _onde.tela;
    if (_parametros.currentState case final parametros?) {
      if (mesmaTela) {
        // trocar de guia não sai da tela, e nada do que foi mudado se perde
        parametros.abrirGuia(para.guia);
      } else if (!await parametros.podeSair()) {
        return;
      }
    }
    if (!mounted || para == _onde) return;
    setState(() {
      _onde = para;
      if (!mesmaTela) _moldura = GlobalKey();
    });
  }

  void _voltar() {
    final moldura = _moldura.currentState;
    if (moldura != null && moldura.isDrawerOpen) {
      moldura.closeDrawer();
    } else {
      _ir(_inicio);
    }
  }

  @override
  Widget build(BuildContext context) {
    final menu = Menu(onde: _onde, ir: _ir);
    return PopScope(
      canPop: _onde.tela == _inicio.tela,
      onPopInvokedWithResult: (saiu, _) {
        if (!saiu) _voltar();
      },
      child: switch (_onde.tela) {
        'resumo' => Resumo(moldura: _moldura, menu: menu, ir: _ir),
        'parametros' => Parametros(
          key: _parametros,
          moldura: _moldura,
          menu: menu,
          guia: _onde.guia,
        ),
        final cadastro => Lista(
          key: ValueKey(_onde),
          moldura: _moldura,
          menu: menu,
          cadastro: cadastro,
          soAtivos: _onde.soAtivos,
        ),
      },
    );
  }
}
