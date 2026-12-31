// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:math';

final _sorte = Random.secure();

/// O identificador de um pedido de criação: repetir o mesmo pedido não grava duas vezes.
String novaChave() => [
  for (var i = 0; i < 16; i++)
    _sorte.nextInt(256).toRadixString(16).padLeft(2, '0'),
].join();
