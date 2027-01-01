// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:convert';

import 'ponte/api.dart';

/// Um registro de qualquer cadastro, no formato da API. Os campos vêm descritos no dicionário. Sem `id`, `rev` ou `nome` ele
/// nem se forma: um zero no lugar alteraria ou excluiria a coisa errada.
class Registro {
  Registro._(this.id, this.rev, this.nome, this._campos);

  factory Registro.de(String json) {
    if (jsonDecode(json)
        case {
              'id': final int id,
              'rev': final int rev,
              'nome': final String nome,
            } &&
            final Map<String, Object?> campos) {
      return Registro._(id, rev, nome, campos);
    }
    throw const FormatException('registro sem id, rev ou nome');
  }

  final int id;
  final int rev;
  final String nome;
  final Map<String, Object?> _campos;

  Object? operator [](String campo) => _campos[campo];
}

/// Um registro de outro cadastro, escolhido num campo ou num filtro.
typedef Escolha = ({int id, String nome, String? cor});

Escolha escolhaDe(Registro r) =>
    (id: r.id, nome: r.nome, cor: r['cor'] as String?);

/// O recado de quem passou do limite do campo. Cortar calado o que foi colado perderia o fim sem ninguém ver.
String? passou(String s, int? maximo) {
  final letras = limpar(texto: s).runes.length;
  return maximo != null && letras > maximo
      ? 'Este campo pode ter até $maximo letras, e aqui há $letras.'
      : null;
}

/// As cores que uma etiqueta pode ter, com o nome que a pessoa lê, na ordem de mostrar. Vêm do dicionário.
final cores = {
  for (final cadastro in cadastros())
    for (final c in cadastro.campos)
      if (c.tipo == TipoCampo.cor)
        for (final o in c.opcoes) o.valor: o.rotulo,
};

/// O valor como a pessoa lê. O que não tem texto vira vazio.
String emTexto(Campo c, Registro r, {required bool mascara}) {
  final v = c.tipo == TipoCampo.relacao
      ? r[parDaRelacao(campo: c.nome, sufixo: 'nome')]
      : r[c.nome];
  if (v == null) return '';
  final s = '$v';
  return switch (c.tipo) {
    TipoCampo.telefone => mascara ? formatarTelefone(digitos: s) : s,
    TipoCampo.cep => formatarCep(digitos: s),
    TipoCampo.cor => cores[s] ?? s,
    _ => s,
  };
}

/// A cor da etiqueta, quando o valor se mostra como uma.
String? corDaEtiqueta(Campo c, Registro r) {
  final v = switch (c.tipo) {
    TipoCampo.relacao => r[parDaRelacao(campo: c.nome, sufixo: 'cor')],
    TipoCampo.cor => r[c.nome],
    _ => null,
  };
  return cores.containsKey(v) ? v! as String : null;
}
