// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../estado.dart';
import '../falhas.dart';
import '../menu.dart';
import '../pecas/pecas.dart';
import '../pecas/relacao.dart';
import '../ponte/api.dart' as nucleo;
import '../registro.dart';
import '../tema.dart';
import 'ficha.dart';

typedef _Filtro = ({String q, bool soAtivos, Escolha? relacao});

const _Filtro _semFiltro = (q: '', soAtivos: false, relacao: null);

/// A lista de um cadastro, montada pelo dicionário: o nome em cima, o resto embaixo.
class Lista extends StatefulWidget {
  const Lista({
    required this.moldura,
    required this.menu,
    required this.cadastro,
    required this.soAtivos,
    super.key,
  });

  final GlobalKey<ScaffoldState> moldura;
  final Menu menu;
  final String cadastro;
  final bool soAtivos;

  @override
  State<Lista> createState() => _ListaState();
}

/// O que chegou, e o filtro que o trouxe.
typedef _Pagina = ({nucleo.Lista dados, List<Registro> itens, _Filtro filtro});

class _ListaState extends State<Lista> {
  final _busca = TextEditingController();
  final _rolagem = ScrollController();
  final _linhaEscolhida = GlobalKey();
  late _Filtro _filtro = (q: '', soAtivos: widget.soAtivos, relacao: null);
  _Pagina? _pagina;
  int _pedida = 1;
  String? _falha;
  bool _lendo = false;

  /// O registro de onde a pessoa acabou de voltar.
  int? _escolhido;
  Timer? _espera;

  /// Os registros com a exclusão a caminho: quem demora não se exclui duas vezes.
  final _saindo = <int>{};

  /// Só a leitura mais nova vale.
  int _vez = 0;

  Estado get _estado => EscopoDoEstado.sem(context);
  late final nucleo.Cadastro _cad = _estado.cadastro(widget.cadastro);
  late final nucleo.Campo? _relacao = _cad.campos
      .where((c) => _cad.filtros.contains(c.nome))
      .firstOrNull;

  @override
  void initState() {
    super.initState();
    _ler(1);
  }

  @override
  void dispose() {
    _espera?.cancel();
    _busca.dispose();
    _rolagem.dispose();
    super.dispose();
  }

  nucleo.Filtro _paraONucleo(_Filtro f) =>
      nucleo.Filtro(q: f.q, soAtivos: f.soAtivos, categoriaId: f.relacao?.id);

  /// [levar]: a pessoa voltou da ficha, e a lista vai até o registro dela.
  Future<void> _ler(int pagina, {bool levar = false}) async {
    final vez = ++_vez;
    final filtro = _filtro;
    _pedida = pagina;
    setState(() => _lendo = true);
    try {
      final dados = await _estado.nucleo.listar(
        cadastro: widget.cadastro,
        filtro: _paraONucleo(filtro),
        pagina: pagina,
      );
      if (!mounted || vez != _vez) return;
      final itens = dados.itens.map(Registro.de).toList();
      final outra =
          _pagina?.filtro != filtro || _pagina?.dados.pagina != dados.pagina;
      setState(() {
        _pagina = (dados: dados, itens: itens, filtro: filtro);
        _falha = null;
        _lendo = false;
      });
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _rolar(levar: levar, paginaNova: outra);
      });
    } catch (e) {
      final texto = textoDoErro(e);
      if (!mounted || vez != _vez) return;
      setState(() {
        // linhas de outro filtro não podem passar pelas deste
        if (_pagina?.filtro != filtro) _pagina = null;
        _falha = texto;
        _lendo = false;
      });
      mostrarOTopo(_rolagem);
    }
  }

  void _rolar({required bool levar, required bool paginaNova}) {
    final linha = _linhaEscolhida.currentContext;
    if (levar && linha != null) {
      Scrollable.ensureVisible(linha, alignment: 0.5);
    } else if (paginaNova && _rolagem.hasClients) {
      _rolagem.jumpTo(0);
    }
  }

  /// O texto sai sempre da caixa: trocar um filtro cancela a espera da busca, e o que se digitou não pode se perder com ela.
  void _filtrar({required bool soAtivos, required Escolha? relacao}) {
    _espera?.cancel();
    final f = (q: _busca.text.trim(), soAtivos: soAtivos, relacao: relacao);
    if (f == _filtro) return;
    _filtro = f;
    _escolhido = null;
    _ler(1);
  }

  void _aoDigitar(String texto) {
    // o botão de limpar aparece e some com o texto
    setState(() {});
    _espera?.cancel();
    _espera = Timer(const Duration(milliseconds: 200), _buscar);
  }

  void _buscar() =>
      _filtrar(soAtivos: _filtro.soAtivos, relacao: _filtro.relacao);

  void _limpar() {
    _busca.clear();
    _filtrar(soAtivos: false, relacao: null);
  }

  Future<void> _escolherRelacao(nucleo.Campo c) async {
    final escolha = await escolherRelacao(context, campo: c);
    if (!mounted || escolha == null) return;
    _trocarRelacao(escolha);
  }

  void _trocarRelacao(Escolha? escolha) =>
      _filtrar(soAtivos: _filtro.soAtivos, relacao: escolha);

  Future<void> _abrir(int? id) async {
    // a busca ainda por fazer valeria só depois de a ficha já ter aberto com o filtro velho
    if (_espera?.isActive ?? false) _buscar();
    final rastro = Rastro();
    await Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => Ficha(
          cadastro: _cad,
          id: id,
          filtro: _paraONucleo(_filtro),
          rastro: rastro,
        ),
      ),
    );
    await rastro.aCaminho;
    if (!mounted) return;
    _escolhido = rastro.id;
    final posicao = rastro.posicao;
    final porPagina = _pagina?.dados.porPagina;
    await _ler(
      posicao == null || porPagina == null
          ? _pagina?.dados.pagina ?? 1
          : nucleo.paginaDaPosicao(posicao: posicao, porPagina: porPagina),
      levar: true,
    );
  }

  Future<void> _excluir(Registro r) async {
    if (_saindo.contains(r.id)) return;
    if (!await confirmarExclusao(context, r.nome)) return;
    if (!mounted) return;
    setState(() => _saindo.add(r.id));
    String recado;
    try {
      recado = await excluirRegistro(_estado.nucleo, widget.cadastro, r);
    } catch (e) {
      recado = textoDoErro(e);
    }
    if (!mounted) return;
    avisar(context, recado);
    await _ler(_pagina?.dados.pagina ?? 1);
    if (mounted) setState(() => _saindo.remove(r.id));
  }

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    final pagina = _pagina;
    return Scaffold(
      key: widget.moldura,
      drawer: widget.menu,
      appBar: AppBar(titleSpacing: 0, title: _campoBusca()),
      floatingActionButton: FloatingActionButton.extended(
        key: const ValueKey('novo'),
        onPressed: () => _abrir(null),
        icon: const Icon(Icons.add),
        label: Text(_cad.novo),
      ),
      bottomNavigationBar: pagina == null
          ? null
          : _Rodape(
              dados: pagina.dados,
              itens: pagina.itens.length,
              ir: _lendo ? null : _ler,
            ),
      body: SafeArea(
        top: false,
        child: RefreshIndicator(
          onRefresh: () => _ler(_pagina?.dados.pagina ?? _pedida),
          child: SingleChildScrollView(
            controller: _rolagem,
            physics: const AlwaysScrollableScrollPhysics(),
            // o botão de criar não cobre a última linha
            padding: const EdgeInsets.fromLTRB(10, 10, 10, 88),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                _filtros(),
                const SizedBox(height: 8),
                if (_falha case final falha?)
                  Aviso(
                    falha,
                    acao: 'Tentar de novo',
                    chave: 'tentar',
                    aoTocar: () => _ler(_pedida),
                  ),
                if (pagina == null && _falha == null)
                  _recado('Carregando…', c)
                else if (pagina != null && pagina.itens.isEmpty)
                  _vazia(pagina.filtro, c)
                else if (pagina != null)
                  Cartao(
                    child: Column(
                      children: [
                        for (final (i, r) in pagina.itens.indexed) ...[
                          if (i > 0) const Divider(),
                          _linha(i, r, c),
                        ],
                      ],
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _campoBusca() => Padding(
    padding: const EdgeInsets.only(right: 12),
    child: TextField(
      key: const ValueKey('busca'),
      controller: _busca,
      onChanged: _aoDigitar,
      onSubmitted: (_) => _buscar(),
      textInputAction: TextInputAction.search,
      autocorrect: false,
      decoration: InputDecoration(
        isDense: true,
        hintText: 'Buscar por ${_cad.busca}',
        prefixIcon: const Icon(Icons.search),
        suffixIcon: _busca.text.isEmpty
            ? null
            : IconButton(
                key: const ValueKey('limpar-busca'),
                tooltip: 'Limpar a busca',
                icon: const Icon(Icons.close),
                onPressed: () {
                  _busca.clear();
                  _buscar();
                },
              ),
      ),
    ),
  );

  Widget _filtros() => Wrap(
    spacing: 8,
    children: [
      if (_relacao case final c?)
        InputChip(
          key: const ValueKey('filtro-relacao'),
          label: Text(_filtro.relacao?.nome ?? c.rotulo),
          selected: _filtro.relacao != null,
          showCheckmark: false,
          onPressed: () => _escolherRelacao(c),
          onDeleted: _filtro.relacao == null
              ? null
              : () => _trocarRelacao(null),
          deleteButtonTooltipMessage: 'Tirar o filtro',
        ),
      FilterChip(
        key: const ValueKey('so-ativos'),
        label: const Text('Só ativos'),
        selected: _filtro.soAtivos,
        onSelected: (v) => _filtrar(soAtivos: v, relacao: _filtro.relacao),
      ),
    ],
  );

  Widget _recado(String texto, Cores c) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 48),
    child: Center(
      child: Text(texto, style: TextStyle(color: c.textoFraco)),
    ),
  );

  Widget _vazia(_Filtro filtro, Cores c) => Column(
    crossAxisAlignment: CrossAxisAlignment.center,
    children: [
      _recado(filtro == _semFiltro ? _cad.vazio : 'Nada neste filtro.', c),
      if (filtro != _semFiltro)
        Center(
          child: OutlinedButton(
            key: const ValueKey('limpar'),
            onPressed: _limpar,
            child: const Text('Limpar o filtro'),
          ),
        ),
    ],
  );

  Widget _linha(int i, Registro r, Cores c) {
    final mascara = Estado.de(context).mascara;
    final textos = <String>[];
    final etiquetas = <Widget>[];
    for (final campo in _cad.campos) {
      if (!campo.naLista || campo.nome == 'nome') continue;
      final texto = emTexto(campo, r, mascara: mascara);
      if (texto.isEmpty) continue;
      if (corDaEtiqueta(campo, r) case final cor?) {
        etiquetas.add(Etiqueta(texto, cor: cor));
      } else {
        textos.add(
          campo.tipo == nucleo.TipoCampo.numero
              ? '${campo.rotulo}: $texto'
              : texto,
        );
      }
    }
    final escolhida = r.id == _escolhido;
    // saindo, a linha inteira para: o toque no botão desligado cairia nela
    final saindo = _saindo.contains(r.id);
    return KeyedSubtree(
      key: escolhida ? _linhaEscolhida : null,
      child: InkWell(
        key: ValueKey('linha-$i'),
        onTap: saindo ? null : () => _abrir(r.id),
        child: Container(
          color: escolhida ? c.acentoFundo : null,
          padding: const EdgeInsets.fromLTRB(14, 8, 0, 8),
          child: Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  spacing: 4,
                  children: [
                    Text.rich(
                      TextSpan(
                        text: r.nome,
                        children: [
                          if (r[_cad.campoAtivo] == false)
                            TextSpan(
                              text: '  desativado',
                              style: TextStyle(
                                color: c.textoFraco,
                                fontSize: 12,
                                fontWeight: FontWeight.w400,
                              ),
                            ),
                        ],
                      ),
                      key: ValueKey('nome-$i'),
                      style: const TextStyle(
                        fontSize: 16,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                    if (textos.isNotEmpty)
                      Text(
                        textos.join(' · '),
                        style: TextStyle(color: c.textoFraco),
                      ),
                    ...etiquetas,
                  ],
                ),
              ),
              PopupMenuButton<void>(
                key: ValueKey('acoes-$i'),
                enabled: !saindo,
                tooltip: 'Ações de ${r.nome}',
                icon: Icon(Icons.more_vert, color: c.textoFraco),
                itemBuilder: (_) => [
                  PopupMenuItem(
                    onTap: () => _abrir(r.id),
                    child: const Text('Abrir'),
                  ),
                  PopupMenuItem(
                    key: const ValueKey('acao-excluir'),
                    onTap: () => _excluir(r),
                    child: Text(
                      'Excluir',
                      style: TextStyle(color: c.ruimTexto),
                    ),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// Em que linhas a pessoa está, e as setas das páginas.
class _Rodape extends StatelessWidget {
  const _Rodape({required this.dados, required this.itens, required this.ir});

  final nucleo.Lista dados;
  final int itens;
  final ValueChanged<int>? ir;

  @override
  Widget build(BuildContext context) {
    final c = Cores.de(context);
    final antes = (dados.pagina - 1) * dados.porPagina;
    final de = itens == 0 ? 0 : antes + 1;
    Widget seta(String id, IconData icone, String rotulo, int para) {
      final fora = para < 1 || para > dados.paginas || para == dados.pagina;
      return IconButton(
        key: ValueKey(id),
        icon: Icon(icone),
        tooltip: rotulo,
        onPressed: fora || ir == null ? null : () => ir!(para),
      );
    }

    return Material(
      color: c.fundo,
      shape: Border(top: BorderSide(color: c.borda)),
      child: SafeArea(
        top: false,
        child: Row(
          children: [
            seta('pag-primeira', Icons.first_page, 'Primeira página', 1),
            seta(
              'pag-anterior',
              Icons.chevron_left,
              'Página anterior',
              dados.pagina - 1,
            ),
            Expanded(
              child: Semantics(
                liveRegion: true,
                child: Text(
                  '$de–${itens == 0 ? 0 : antes + itens} de ${dados.total}',
                  key: const ValueKey('faixa'),
                  textAlign: TextAlign.center,
                ),
              ),
            ),
            seta(
              'pag-proxima',
              Icons.chevron_right,
              'Próxima página',
              dados.pagina + 1,
            ),
            seta('pag-ultima', Icons.last_page, 'Última página', dados.paginas),
          ],
        ),
      ),
    );
  }
}
