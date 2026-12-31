// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'package:material_ui/material_ui.dart';

import '../registro.dart';
import '../tema.dart';

/// A cor da etiqueta, à vista e num toque só.
class EscolhaDeCor extends StatelessWidget {
  const EscolhaDeCor({
    required this.rotulo,
    required this.valor,
    required this.aoMudar,
    super.key,
  });

  final String rotulo;
  final Object? valor;

  /// Vazio: travada.
  final ValueChanged<String>? aoMudar;

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(rotulo, style: TextStyle(color: c.textoFraco, fontSize: 12)),
        const SizedBox(height: 4),
        Wrap(
          spacing: 8,
          children: [
            for (final MapEntry(key: cor, value: nome) in cores.entries)
              ChoiceChip(
                key: ValueKey('cor-$cor'),
                avatar: CircleAvatar(backgroundColor: c.etiqueta(cor).$1),
                showCheckmark: false,
                label: Text(nome),
                selected: cor == valor,
                onSelected: aoMudar == null ? null : (_) => aoMudar!(cor),
              ),
          ],
        ),
      ],
    );
  }
}
