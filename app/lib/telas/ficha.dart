// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

import '../chave.dart';
import '../estado.dart';
import '../falhas.dart';
import '../pecas/cor.dart';
import '../pecas/pecas.dart';
import '../pecas/relacao.dart';
import '../ponte/api.dart';
import '../registro.dart';
import '../tema.dart';

/// O último registro que a ficha mostrou e o lugar dele na lista. A lista lê ao voltar, seja pela seta, seja pelo gesto.
class Rastro {
  int? id;
  int? posicao;

  /// O lugar de um registro que acabou de ser salvo, ainda por chegar.
  Future<void>? aCaminho;
}

/// A ficha de um registro, montada pelo dicionário.
class Ficha extends StatefulWidget {
  const Ficha({
    required this.cadastro,
    required this.id,
    required this.filtro,
    required this.rastro,
    super.key,
  });

  final Cadastro cadastro;

  /// Vazio: ficha nova.
  final int? id;
  final Filtro filtro;
  final Rastro rastro;

  @override
  State<Ficha> createState() => _FichaState();
}

class _FichaState extends State<Ficha> {
  late final List<Campo> _campos = [
    for (final c in widget.cadastro.campos)
      if (c.naFicha) c,
  ];

  /// O que se digita. Liga, cor e relação moram em [_valores].
  final _textos = <String, TextEditingController>{};
  final _focos = <String, FocusNode>{};
  final _lugares = <String, GlobalKey>{};
  final _valores = <String, Object?>{};

  /// O nome e a cor da relação escolhida em cada campo.
  final _escolhas = <String, Escolha?>{};
  Map<String, Object?> _original = const {};

  late int? _id = widget.id;
  Registro? _registro;
  Vizinhos? _vizinhos;
  var _erros = <String, String>{};
  ({String codigo, String texto})? _falha;
  bool _pronta = false;
  bool _gravando = false;
  bool _excluindo = false;
  String _chave = novaChave();

  String? _avisoCep;

  /// O CEP já procurado: mexer na pontuação dele não procura de novo.
  String? _cepVisto;

  /// Só a busca mais nova vale.
  int _vezDoCep = 0;

  /// O que o último CEP escreveu em cada campo.
  var _postoPeloCep = <String, String>{};

  /// O endereço achado que não entrou por cima do digitado: a pessoa é que decide.
  Cep? _enderecoDoCep;

  /// A busca do endereço em andamento. Diz se ele veio.
  Future<bool>? _buscaCep;

  final _rolagem = ScrollController();

  /// Só a leitura mais nova vale: a resposta atrasada de um registro nunca cai na ficha de outro.
  int _vez = 0;

  Estado get _estado => EscopoDoEstado.sem(context);
  Nucleo get _nucleo => _estado.nucleo;
  String get _cadastro => widget.cadastro.nome;
  bool get _nova => _id == null;
  bool get _suja => _pronta && !mapEquals(_agora(), _original);

  @override
  void initState() {
    super.initState();
    for (final c in _campos) {
      _lugares[c.nome] = GlobalKey();
      if (!_deTexto(c)) continue;
      _textos[c.nome] = TextEditingController();
      _focos[c.nome] = FocusNode()..addListener(() => _arrumar(c));
    }
    if (_nova) {
      _encher(null);
      _pronta = true;
    } else {
      _ler(_id!);
    }
  }

  @override
  void dispose() {
    for (final t in _textos.values) {
      t.dispose();
    }
    for (final f in _focos.values) {
      f.dispose();
    }
    _rolagem.dispose();
    super.dispose();
  }

  static bool _deTexto(Campo c) => switch (c.tipo) {
    TipoCampo.liga || TipoCampo.cor || TipoCampo.relacao => false,
    _ => true,
  };

  Map<String, Object?> _agora() => {
    for (final c in _campos)
      c.nome: _deTexto(c) ? _textos[c.nome]!.text : _valores[c.nome],
  };

  /// Põe o registro nos campos. Valor que a ficha não sabe mostrar é falha: um de reserva pareceria certo, e o próximo
  /// "Salvar" o gravaria.
  void _encher(Registro? r) {
    final textos = <String, String>{};
    final valores = <String, Object?>{};
    final escolhas = <String, Escolha?>{};
    for (final c in _campos) {
      final v = r?[c.nome];
      switch (c.tipo) {
        case TipoCampo.liga:
          valores[c.nome] = r == null ? true : v as bool;
        case TipoCampo.cor:
          if (r != null && !cores.containsKey(v)) {
            throw FormatException('cor que a ficha não conhece: $v');
          }
          valores[c.nome] = r == null ? cores.keys.first : v;
        case TipoCampo.relacao:
          final id = v as int?;
          valores[c.nome] = id;
          escolhas[c.nome] = id == null
              ? null
              : (
                  id: id,
                  nome: emTexto(c, r!, mascara: true),
                  cor: corDaEtiqueta(c, r),
                );
        default:
          if (r != null) v as String;
          textos[c.nome] = r == null
              ? ''
              : emTexto(c, r, mascara: _estado.mascara);
      }
    }
    // tudo entendido: só agora a ficha muda
    textos.forEach((nome, texto) => _textos[nome]!.text = texto);
    _valores.addAll(valores);
    _escolhas.addAll(escolhas);
    _registro = r;
    _original = _agora();
    _erros = {};
    _avisoCep = null;
    _buscaCep = null;
    _enderecoDoCep = null;
    _postoPeloCep = {};
    _vezDoCep++;
    _cepVisto = null;
    for (final c in _campos) {
      if (c.tipo == TipoCampo.cep) {
        _cepVisto = cepInteiro(texto: _textos[c.nome]!.text);
      }
    }
  }

  void _deixarRastro() {
    widget.rastro
      ..id = _id
      ..posicao = _vizinhos?.posicao;
  }

  Future<Vizinhos> _lerVizinhos(int id) =>
      _nucleo.vizinhos(cadastro: _cadastro, id: id, filtro: widget.filtro);

  /// Lê outro registro, ou o mesmo de novo. O de antes fica na tela até este chegar inteiro.
  Future<void> _ler(int id) async {
    final vez = ++_vez;
    final antes = _pronta ? _agora() : null;
    // o que se digitou depois do pedido vale mais que ele: trocar os campos agora o apagaria sem aviso
    bool digitou() {
      if (antes == null || mapEquals(_agora(), antes)) return false;
      avisar(context, 'Fiquei neste registro: você mudou um campo.');
      return true;
    }

    try {
      final (json, vizinhos) = await (
        _nucleo.registro(cadastro: _cadastro, id: id),
        _lerVizinhos(id),
      ).wait;
      if (!mounted || vez != _vez || digitou()) return;
      setState(() {
        _encher(Registro.de(json));
        _id = id;
        _vizinhos = vizinhos;
        _falha = null;
        _pronta = true;
        _deixarRastro();
      });
    } catch (e) {
      final falha = _falhaDe(e);
      if (!mounted || vez != _vez || digitou()) return;
      setState(() {
        // nunca deixa na tela os dados de um registro com o endereço de outro
        _id = id;
        _pronta = false;
        _registro = null;
        _vizinhos = null;
        _falha = falha;
      });
    }
  }

  static ({String codigo, String texto}) _falhaDe(Object e) {
    // dois pedidos juntos que falham chegam embrulhados
    final causa = e is ParallelWaitError ? _primeiroErro(e.errors) ?? e : e;
    return (codigo: codigoDoErro(causa), texto: textoDoErro(causa));
  }

  static Object? _primeiroErro(Object? erros) => switch (erros) {
    (final AsyncError? a, final AsyncError? b) => (a ?? b)?.error,
    _ => null,
  };

  /// O nome pode ter mudado de lugar na ordem. Quem já voltou para a lista também precisa saber para onde.
  Future<void> _atualizarLugar(int id) async {
    final vez = ++_vez;
    final rastro = widget.rastro
      ..id = id
      ..posicao = null;
    try {
      final v = await _lerVizinhos(id);
      if (vez != _vez) return;
      rastro.posicao = v.posicao;
      if (mounted) setState(() => _vizinhos = v);
    } catch (e) {
      final texto = _falhaDe(e).texto;
      if (mounted && vez == _vez) {
        avisar(context, 'Salvo, mas não li o lugar na lista: $texto');
      }
    }
  }

  // ---------------------------------------------------------------- gravar

  Future<void> _salvar() async {
    if (_gravando || !_pronta || (!_suja && !_nova)) return;
    // pelo campo, e não pelo escopo da tela: ele lembraria o campo, e fechar um diálogo rolaria de volta até lá
    FocusManager.instance.primaryFocus?.unfocus();
    // a leitura que ainda vem trocaria os campos no meio
    _vez++;
    setState(() {
      _gravando = true;
      _falha = null;
      _erros = {};
    });
    try {
      if (_buscaCep case final busca?) {
        final veio = await busca;
        if (!mounted) return;
        if (!veio || _enderecoDoCep != null) {
          final motivo = veio
              ? 'o endereço do CEP é outro'
              : 'o endereço não veio pelo CEP';
          avisar(
            context,
            'Ainda não salvei: $motivo. Confira e salve de novo.',
          );
          return;
        }
      }
      final corpo = {
        ..._agora(),
        if (_nova) 'chave': _chave else 'rev': _registro!.rev,
      };
      final json = await _nucleo.salvar(
        cadastro: _cadastro,
        id: _id,
        corpo: jsonEncode(corpo),
      );
      if (!mounted) return;
      final salvo = Registro.de(json);
      setState(() {
        _encher(salvo);
        _id = salvo.id;
      });
      avisar(context, 'Salvo.');
      // sem esperar: já está salvo, e a pessoa pode sair ou salvar de novo
      widget.rastro.aCaminho = _atualizarLugar(salvo.id);
    } catch (e) {
      final campo = e is Falha ? e.campo : null;
      final falha = _falhaDe(e);
      if (!mounted) return;
      if (_lugares.containsKey(campo)) {
        setState(() => _erros = {campo!: falha.texto});
        _levarAo(campo!);
      } else {
        setState(() => _falha = falha);
        mostrarOTopo(_rolagem);
      }
    } finally {
      if (mounted) setState(() => _gravando = false);
    }
  }

  /// Põe a pessoa no campo recusado.
  void _levarAo(String campo) {
    _focos[campo]?.requestFocus();
    if (_lugares[campo]!.currentContext case final lugar?) {
      Scrollable.ensureVisible(lugar, alignment: 0.3);
    }
  }

  /// A resposta do primeiro envio se perdeu e a pessoa mudou os dados: só ela sabe se quer mesmo dois cadastros.
  void _salvarComoOutro() {
    _chave = novaChave();
    _salvar();
  }

  /// Outra pessoa excluiu este registro: a ficha passa a ser a de um novo, com o que está digitado.
  void _salvarComoNovo() {
    setState(() {
      _id = null;
      _registro = null;
      _vizinhos = null;
    });
    _salvarComoOutro();
  }

  Future<void> _excluir() async {
    final r = _registro;
    if (r == null || _gravando) return;
    if (!await confirmarExclusao(context, r.nome) || !mounted) return;
    _vez++;
    setState(() {
      _gravando = true;
      _excluindo = true;
      _falha = null;
    });
    try {
      final recado = await excluirRegistro(_nucleo, _cadastro, r);
      if (!mounted) return;
      widget.rastro.id = null;
      avisar(context, recado);
      Navigator.pop(context);
    } catch (e) {
      final falha = _falhaDe(e);
      if (!mounted) return;
      setState(() {
        _gravando = false;
        _excluindo = false;
        _falha = falha;
      });
      mostrarOTopo(_rolagem);
    }
  }

  // ---------------------------------------------------------------- andar e sair

  Future<bool> _podeLargar(String mensagem) async {
    if (_gravando) {
      final fazendo = _excluindo ? 'excluindo' : 'salvando';
      avisar(context, 'Ainda $fazendo. Espere terminar para sair.');
      return false;
    }
    if (!_suja) return true;
    return confirmar(
      context,
      titulo: 'Descartar as alterações?',
      mensagem: mensagem,
      acao: 'Descartar',
    );
  }

  static const _naoSalvo = 'O que você mudou nesta ficha ainda não foi salvo.';

  Future<void> _sair() async {
    if (await _podeLargar(_naoSalvo) && mounted) Navigator.pop(context);
  }

  Future<void> _irPara(int id) async {
    if (await _podeLargar(_naoSalvo) && mounted) await _ler(id);
  }

  Future<void> _verAtual() async {
    const mensagem =
        'O que você digitou some, e a ficha volta como está gravada agora.';
    if (await _podeLargar(mensagem) && mounted) await _ler(_id!);
  }

  // ---------------------------------------------------------------- campos

  void _aoDigitar(Campo c, String texto) {
    setState(() => _erros.remove(c.nome));
    if (c.tipo == TipoCampo.cep) _aoDigitarCep(texto);
  }

  void _aoDigitarCep(String texto) {
    final digitos = cepInteiro(texto: texto);
    if (digitos == _cepVisto) return;
    _cepVisto = digitos;
    _vezDoCep++;
    _avisoCep = null;
    _enderecoDoCep = null;
    _buscaCep = digitos == null ? null : _buscarCep(digitos);
  }

  Future<bool> _buscarCep(String digitos) async {
    // a pessoa pode ter mudado o CEP, ou de registro, enquanto a resposta vinha
    final vez = _vezDoCep;
    bool aindaVale() => mounted && vez == _vezDoCep;
    try {
      final achado = await _nucleo.cep(cep: digitos);
      if (!aindaVale()) return true;
      setState(() => _encaixarEndereco(achado));
      return true;
    } catch (e) {
      final texto = textoDoErro(e);
      if (aindaVale()) setState(() => _avisoCep = texto);
      return false;
    } finally {
      if (aindaVale()) _buscaCep = null;
    }
  }

  Map<String, String> _partesDoEndereco(Cep achado) => {
    'logradouro': achado.logradouro,
    'bairro': achado.bairro,
    'cidade': achado.cidade,
    'uf': achado.uf,
  }..removeWhere((nome, _) => !_textos.containsKey(nome));

  /// O CEP só escreve no campo vazio, ou no que ainda tem o que o CEP anterior pôs. O que a pessoa digitou fica, e ela decide
  /// se troca.
  void _encaixarEndereco(Cep achado) {
    final muda = <String, String>{};
    var ficou = false;
    _partesDoEndereco(achado).forEach((nome, valor) {
      final atual = _textos[nome]!.text;
      if (atual.trim().isEmpty || atual == _postoPeloCep[nome]) {
        muda[nome] = valor;
      } else if (valor.isNotEmpty && valor != atual) {
        ficou = true;
      }
    });
    _preencher(muda);
    if (ficou) {
      _avisoCep = 'Mantive o endereço que já estava na ficha.';
      _enderecoDoCep = achado;
    }
  }

  void _usarEnderecoDoCep() => setState(() {
    // o que a tabela não sabe não apaga o digitado
    _preencher(
      _partesDoEndereco(_enderecoDoCep!)
        ..removeWhere((_, valor) => valor.isEmpty),
    );
    _enderecoDoCep = null;
  });

  void _preencher(Map<String, String> partes) {
    partes.forEach((nome, valor) {
      _textos[nome]!.text = valor;
      _erros.remove(nome);
    });
    _postoPeloCep = partes;
    _avisoCep = 'Endereço preenchido pela tabela de exemplo.';
  }

  /// Ao sair do campo, tira o espaço que veio na colagem e põe a máscara, se o que foi digitado está completo.
  void _arrumar(Campo c) {
    if (_focos[c.nome]!.hasFocus) return;
    final campo = _textos[c.nome]!;
    final pronto = switch (c.tipo) {
      TipoCampo.telefone when _estado.mascara => switch (telefoneInteiro(
        texto: campo.text,
      )) {
        final d? => formatarTelefone(digitos: d),
        null => null,
      },
      TipoCampo.telefone => telefoneInteiro(texto: campo.text),
      TipoCampo.cep => switch (cepInteiro(texto: campo.text)) {
        final d? => formatarCep(digitos: d),
        null => null,
      },
      _ => limpar(texto: campo.text),
    };
    if (pronto != null && pronto != campo.text) {
      setState(() => campo.text = pronto);
    }
  }

  Future<void> _escolherRelacao(Campo c) async {
    final escolha = await escolherRelacao(context, campo: c, criar: true);
    if (escolha != null && mounted) _porRelacao(c, escolha);
  }

  void _porRelacao(Campo c, Escolha? escolha) => setState(() {
    _valores[c.nome] = escolha?.id;
    _escolhas[c.nome] = escolha;
    _erros.remove(c.nome);
  });

  // ---------------------------------------------------------------- a tela

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !_suja && !_gravando,
    onPopInvokedWithResult: (saiu, _) {
      if (!saiu) _sair();
    },
    child: Scaffold(
      appBar: _topo(),
      bottomNavigationBar: _pronta ? _botoes() : null,
      body: SafeArea(
        top: false,
        child: SingleChildScrollView(
          controller: _rolagem,
          padding: const EdgeInsets.all(10),
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 720),
              child: Column(
                children: [
                  if (_falha case final falha?) _avisoDe(falha),
                  if (!_pronta && _falha == null)
                    const Padding(
                      padding: EdgeInsets.symmetric(vertical: 48),
                      child: Text('Carregando…'),
                    ),
                  if (_pronta)
                    for (final g in {for (final c in _campos) c.grupo})
                      _grupo(g),
                ],
              ),
            ),
          ),
        ),
      ),
    ),
  );

  AppBar _topo() {
    final v = _vizinhos;
    Widget seta(String id, IconData icone, String rotulo, int? para) =>
        IconButton(
          key: ValueKey(id),
          icon: Icon(icone),
          tooltip: rotulo,
          onPressed: para == null || para == _id || _gravando
              ? null
              : () => _irPara(para),
        );
    final String titulo;
    if (_nova) {
      titulo = widget.cadastro.novo;
    } else if (v == null) {
      titulo = '';
    } else {
      titulo = v.posicao == null
          ? 'fora do filtro'
          : '${v.posicao} / ${v.total}';
    }
    return AppBar(
      titleSpacing: 0,
      leading: IconButton(
        key: const ValueKey('voltar'),
        icon: const Icon(Icons.arrow_back),
        tooltip: 'Voltar à lista',
        onPressed: () => Navigator.maybePop(context),
      ),
      title: Text(
        titulo,
        key: const ValueKey('posicao'),
        style: const TextStyle(fontSize: 16),
      ),
      actions: v == null
          ? null
          : [
              seta('viz-primeiro', Icons.first_page, 'Primeiro', v.primeiro),
              seta('viz-anterior', Icons.chevron_left, 'Anterior', v.anterior),
              seta('viz-proximo', Icons.chevron_right, 'Próximo', v.proximo),
              seta('viz-ultimo', Icons.last_page, 'Último', v.ultimo),
            ],
    );
  }

  Widget _avisoDe(({String codigo, String texto}) falha) {
    final (acao, chave, aoTocar) = switch (falha.codigo) {
      'rev_antiga' => ('Ver a versão atual', 'ver-atual', _verAtual),
      final c when chaveGasta(c) => (
        'Salvar como outro cadastro',
        'salvar-outro',
        _salvarComoOutro,
      ),
      'nao_encontrado' => ('Voltar à lista', 'sair', _sair),
      _ when !_pronta => ('Tentar de novo', 'tentar', () => _ler(_id!)),
      _ => (null, null, null),
    };
    return Aviso(
      falha.texto,
      acao: acao,
      chave: chave,
      aoTocar: aoTocar,
      antes: falha.codigo == 'nao_encontrado' && _pronta
          ? (
              acao: 'Salvar como novo',
              chave: 'salvar-novo',
              aoTocar: _salvarComoNovo,
            )
          : null,
    );
  }

  Widget _botoes() => BarraDeBaixo(
    alinhar: MainAxisAlignment.spaceBetween,
    children: [
      if (_nova)
        const SizedBox.shrink()
      else
        OutlinedButton(
          key: const ValueKey('excluir'),
          style: OutlinedButton.styleFrom(
            foregroundColor: Cores.de(context).ruimTexto,
          ),
          onPressed: _gravando ? null : _excluir,
          child: const Text('Excluir'),
        ),
      FilledButton(
        key: const ValueKey('salvar'),
        onPressed: _gravando || (!_suja && !_nova) ? null : _salvar,
        child: Text(_gravando ? 'Salvando…' : 'Salvar'),
      ),
    ],
  );

  Widget _grupo(String nome) {
    final c = Cores.de(context);
    return Cartao(
      child: Padding(
        padding: const EdgeInsets.all(14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: 14,
          children: [
            Semantics(
              header: true,
              child: Text(nome, style: TextStyle(color: c.textoFraco)),
            ),
            for (final campo in _campos)
              if (campo.grupo == nome)
                KeyedSubtree(key: _lugares[campo.nome], child: _campo(campo)),
          ],
        ),
      ),
    );
  }

  Widget _campo(Campo c) => switch (c.tipo) {
    TipoCampo.liga => SwitchListTile(
      key: ValueKey(c.nome),
      contentPadding: EdgeInsets.zero,
      title: Text(c.rotulo),
      value: _valores[c.nome]! as bool,
      onChanged: _gravando ? null : (v) => setState(() => _valores[c.nome] = v),
    ),
    TipoCampo.cor => EscolhaDeCor(
      key: ValueKey(c.nome),
      rotulo: c.rotulo,
      valor: _valores[c.nome],
      aoMudar: _gravando ? null : (v) => setState(() => _valores[c.nome] = v),
    ),
    TipoCampo.relacao => _campoRelacao(c),
    TipoCampo.cep when _enderecoDoCep != null => Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        _campoTexto(c),
        TextButton(
          key: const ValueKey('usar-endereco'),
          onPressed: _gravando ? null : _usarEnderecoDoCep,
          child: const Text('Usar o endereço do CEP'),
        ),
      ],
    ),
    _ => _campoTexto(c),
  };

  InputDecoration _decoracao(Campo c, {Widget? sufixo}) => InputDecoration(
    labelText: c.obrigatorio ? '${c.rotulo} *' : c.rotulo,
    helperText: (c.tipo == TipoCampo.cep ? _avisoCep : null) ?? c.ajuda,
    errorText: _erros[c.nome] ?? passou(_textos[c.nome]?.text ?? '', c.maximo),
    errorMaxLines: 3,
    suffixIcon: sufixo,
  );

  Widget _campoTexto(Campo c) => TextField(
    key: ValueKey(c.nome),
    controller: _textos[c.nome],
    focusNode: _focos[c.nome],
    readOnly: _gravando,
    autofocus: _nova && c.nome == 'nome',
    autocorrect: false,
    keyboardType: switch (c.tipo) {
      TipoCampo.telefone => TextInputType.phone,
      TipoCampo.cep => TextInputType.number,
      _ => TextInputType.text,
    },
    textCapitalization: switch (c.tipo) {
      TipoCampo.uf => TextCapitalization.characters,
      _ => TextCapitalization.words,
    },
    textInputAction: TextInputAction.next,
    decoration: _decoracao(c),
    onChanged: (texto) => _aoDigitar(c, texto),
  );

  Widget _campoRelacao(Campo c) {
    final escolha = _escolhas[c.nome];
    return Semantics(
      button: true,
      child: InkWell(
        key: ValueKey(c.nome),
        borderRadius: BorderRadius.circular(8),
        onTap: _gravando ? null : () => _escolherRelacao(c),
        child: InputDecorator(
          isEmpty: escolha == null,
          decoration: _decoracao(
            c,
            sufixo: escolha == null
                ? const Icon(Icons.arrow_drop_down)
                : IconButton(
                    key: ValueKey('${c.nome}-limpar'),
                    tooltip: 'Tirar: ${c.rotulo}',
                    icon: const Icon(Icons.close),
                    onPressed: _gravando ? null : () => _porRelacao(c, null),
                  ),
          ),
          child: escolha == null
              ? null
              : Align(
                  alignment: Alignment.centerLeft,
                  heightFactor: 1,
                  child: escolha.cor == null
                      ? Text(escolha.nome)
                      : Etiqueta(escolha.nome, cor: escolha.cor!),
                ),
        ),
      ),
    );
  }
}
