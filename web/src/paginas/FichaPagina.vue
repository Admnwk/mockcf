<template>
  <div v-if="cad" class="pagina estreita">
    <h1 class="so-leitor">{{ novo ? cad.novo : `${cad.rotulo}: ${registro?.nome ?? ""}` }}</h1>
    <div class="topo">
      <q-btn flat dense :icon="matArrowBack" label="Lista" title="Esc" @click="voltar" />
      <q-space />
      <nav v-if="vizinhos" class="vizinhos cartao" aria-label="Andar pelos registros">
        <q-btn flat dense :icon="matFirstPage" aria-label="Primeiro" :disable="!outro(vizinhos.primeiro)" @click="irPara(vizinhos.primeiro)" />
        <q-btn flat dense :icon="matChevronLeft" aria-label="Anterior" title="Page Up" :disable="!outro(vizinhos.anterior)" @click="irPara(vizinhos.anterior)" />
        <span class="posicao" role="status">{{ vizinhos.posicao ? `${vizinhos.posicao} / ${vizinhos.total}` : "fora do filtro" }}</span>
        <q-btn flat dense :icon="matChevronRight" aria-label="Próximo" title="Page Down" :disable="!outro(vizinhos.proximo)" @click="irPara(vizinhos.proximo)" />
        <q-btn flat dense :icon="matLastPage" aria-label="Último" :disable="!outro(vizinhos.ultimo)" @click="irPara(vizinhos.ultimo)" />
      </nav>
    </div>

    <Aviso v-if="falha" :texto="falha.texto">
      <q-btn v-if="falha.codigo === 'rev_antiga'" flat dense label="Ver a versão atual" @click="verAtual" />
      <q-btn v-else-if="chaveGasta(falha.codigo)" flat dense label="Salvar como outro cadastro" @click="salvarComoOutro" />
      <template v-else-if="falha.codigo === 'nao_encontrado'">
        <q-btn v-if="pronta" flat dense label="Salvar como novo" @click="salvarComoNovo" />
        <q-btn flat dense label="Voltar à lista" @click="voltar" />
      </template>
      <q-btn v-else-if="!pronta" flat dense label="Tentar de novo" @click="ler" />
    </Aviso>

    <q-form v-if="pronta" novalidate :inert="gravando" @submit="salvar()">
      <fieldset v-for="g in grupos" :key="g.nome" class="cartao grupo">
        <legend>{{ g.nome }}</legend>
        <div class="campos">
          <div v-for="c in g.campos" :key="c.nome" class="campo" :class="`campo-${c.tipo}`" :data-campo="c.nome">
            <q-toggle v-if="c.tipo === 'liga'" v-model="modelo[c.nome]" :label="c.rotulo" color="primary" />
            <q-select
              v-else-if="c.tipo === 'cor'"
              v-model="modelo[c.nome]"
              outlined
              dense
              emit-value
              map-options
              option-value="valor"
              option-label="rotulo"
              :options="c.opcoes"
              :label="c.rotulo"
              :error="!!erros[c.nome]"
              :error-message="erros[c.nome]"
            />
            <CampoRelacao
              v-else-if="c.tipo === 'relacao'"
              :id="(modelo[c.nome] as number | null) ?? null"
              criar
              :relacao="c.relacao ?? ''"
              :rotulo="c.rotulo"
              :nome="nomes[c.nome] ?? ''"
              :ajuda="c.ajuda ?? undefined"
              :erro="erros[c.nome]"
              @escolheu="(o) => escolherRelacao(c.nome, o)"
              @escrito="(sim) => (escrito = sim)"
              @acertando="esperarRelacao"
            />
            <q-input
              v-else
              v-model="(modelo as Record<string, string>)[c.nome]"
              outlined
              dense
              :autofocus="novo && c.nome === 'nome'"
              :label="c.obrigatorio ? `${c.rotulo} *` : c.rotulo"
              :inputmode="c.tipo === 'telefone' ? 'tel' : c.tipo === 'cep' ? 'numeric' : undefined"
              :hint="(c.tipo === 'cep' && avisoCep) || c.ajuda || undefined"
              :error="!!erroDe(c)"
              :error-message="erroDe(c)"
              autocomplete="off"
              @update:model-value="aoDigitar(c)"
              @blur="arrumar(c)"
            />
            <q-btn v-if="c.tipo === 'cep' && enderecoDoCep" outline dense class="do-cep" label="Usar o endereço do CEP" @click="usarEnderecoDoCep" />
          </div>
        </div>
      </fieldset>
      <div class="botoes">
        <q-btn v-if="!novo" outline class="perigo" label="Excluir" @click="excluir" />
        <q-space />
        <q-btn flat label="Cancelar" @click="voltar" />
        <q-btn unelevated color="primary" type="submit" label="Salvar" title="Ctrl+S" :loading="gravando" :disable="!sujo && !novo" />
      </div>
    </q-form>
  </div>
</template>

<script setup lang="ts">
import { matArrowBack, matChevronLeft, matChevronRight, matFirstPage, matLastPage } from "@quasar/extras/material-icons";
import { Notify } from "quasar";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import { onBeforeRouteLeave, onBeforeRouteUpdate, useRoute, useRouter } from "vue-router";
import {
  chaveGasta,
  ErroApi,
  excluirRegistro,
  foiCancelado,
  pedir,
  textoDoErro,
  type Campo,
  type Cep,
  type Registro,
  type Vizinhos,
} from "@/api/cliente";
import Aviso from "@/componentes/Aviso.vue";
import CampoRelacao from "@/componentes/CampoRelacao.vue";
import { aindaSalvando, algoPorCima, confirmar, haDialogo } from "@/componentes/confirmar";
import { emTexto } from "@/componentes/valores";
import { cadastro, porPagina } from "@/estado";
import { cepInteiro, encaixarEndereco, filtroNaConsulta, lerFiltro, limpo, passou, telefoneInteiro, type Acerto, type Endereco } from "@/regras";

const props = defineProps<{ cadastro: string; id: number | null }>();
const rota = useRoute();
const roteador = useRouter();

const cad = computed(() => cadastro(props.cadastro));
const campos = computed(() => cad.value?.campos.filter((c) => c.na_ficha) ?? []);
const grupos = computed(() => {
  const nomesDosGrupos = [...new Set(campos.value.map((c) => c.grupo))];
  return nomesDosGrupos.map((nome) => ({ nome, campos: campos.value.filter((c) => c.grupo === nome) }));
});
const novo = computed(() => props.id === null);
const filtro = computed(() => lerFiltro(rota.query, cad.value?.filtros ?? []));

const registro = ref<Registro | null>(null);
const vizinhos = ref<Vizinhos | null>(null);
const modelo = ref<Record<string, unknown>>({});
const nomes = ref<Record<string, string>>({});
const erros = ref<Record<string, string>>({});
const falha = ref<{ codigo: string; texto: string } | null>(null);
const pronta = ref(false);
const gravando = ref(false);
const avisoCep = ref("");
/** O endereço achado pelo CEP que não entrou por cima do digitado: a pessoa é que decide. */
const enderecoDoCep = ref<Endereco | null>(null);
const original = ref("");
/** Há um nome escrito numa relação que ainda não virou escolha. Perdê-lo também é perder o que se digitou. */
const escrito = ref(false);
/** A decisão sobre esse nome, a caminho. */
const relacaoPendente = shallowRef<Promise<Acerto> | null>(null);
/** O nome escrito não existe, e o campo voltou ao que estava: a próxima gravação pede que a pessoa confira. */
let relacaoNaoAchada = false;
const sujo = computed(
  () => pronta.value && (escrito.value || relacaoPendente.value !== null || JSON.stringify(modelo.value) !== original.value),
);

let controle: AbortController | null = null;
let chave = "";
/** O CEP já procurado: mexer na pontuação dele não procura de novo. */
let cepVisto: string | null = null;
/** Só a busca mais nova vale. */
let vezDoCep = 0;
/** O que o último CEP escreveu em cada campo. */
let postoPeloCep: Partial<Endereco> = {};
/** A busca do endereço em andamento. Diz se ele veio. */
let buscaCep: Promise<boolean> | null = null;
let liberado = false;
/** O que a gravação em curso faz: o aviso de esperar diz qual é. */
let excluindo = false;
/** A pessoa ainda está nesta ficha? A resposta que chega depois só avisa: não navega. */
let aqui = true;

function vazio(c: Campo): unknown {
  return c.tipo === "liga" ? true : c.tipo === "cor" ? c.opcoes[0]?.valor : c.tipo === "relacao" ? null : "";
}

function encher(r: Registro | null): void {
  registro.value = r;
  const m: Record<string, unknown> = {};
  for (const c of campos.value) {
    if (!r) m[c.nome] = vazio(c);
    else m[c.nome] = ["liga", "cor", "relacao"].includes(c.tipo) ? r[c.nome] : emTexto(c, r);
    if (c.tipo === "relacao") nomes.value[c.nome] = r ? emTexto(c, r) : "";
  }
  modelo.value = m;
  original.value = JSON.stringify(m);
  erros.value = {};
  avisoCep.value = "";
  enderecoDoCep.value = null;
  const cep = campos.value.find((c) => c.tipo === "cep");
  cepVisto = cep ? cepInteiro(String(m[cep.nome])) : null;
  vezDoCep++;
  postoPeloCep = {};
  buscaCep = null;
  escrito.value = false;
  relacaoPendente.value = null;
  relacaoNaoAchada = false;
}

function falhou(e: unknown): void {
  falha.value = { codigo: e instanceof ErroApi ? e.codigo : "", texto: textoDoErro(e) };
}

async function ler(): Promise<void> {
  controle?.abort();
  const meu = new AbortController();
  controle = meu;
  falha.value = null;
  if (props.id === null) {
    chave = crypto.randomUUID();
    vizinhos.value = null;
    encher(null);
    pronta.value = true;
    return;
  }
  try {
    const [r, v] = await Promise.all([
      pedir<Registro>("GET", `/${props.cadastro}/${props.id}`, { sinal: meu.signal }),
      lerVizinhos(props.id, meu.signal),
    ]);
    if (controle !== meu) return;
    encher(r);
    vizinhos.value = v;
    pronta.value = true;
  } catch (e) {
    if (foiCancelado(e) || controle !== meu) return;
    // nunca deixa na tela os dados de um registro com o endereço de outro
    pronta.value = false;
    registro.value = null;
    vizinhos.value = null;
    falhou(e);
  }
}

function lerVizinhos(id: number, sinal?: AbortSignal): Promise<Vizinhos> {
  const f = filtro.value;
  return pedir<Vizinhos>("GET", `/${props.cadastro}/${id}/vizinhos`, {
    consulta: { ...f.campos, q: f.q, so_ativos: f.soAtivos },
    sinal,
  });
}

/** O nome pode ter mudado de lugar na ordem. Vale só a leitura mais nova. */
async function atualizarPosicao(id: number): Promise<void> {
  controle?.abort();
  const meu = new AbortController();
  controle = meu;
  try {
    const v = await lerVizinhos(id, meu.signal);
    if (controle === meu) vizinhos.value = v;
  } catch (e) {
    if (foiCancelado(e) || controle !== meu) return;
    Notify.create({ type: "warning", message: `Salvo, mas não li o lugar na lista: ${textoDoErro(e)}` });
  }
}

/** A resposta do primeiro envio se perdeu e a pessoa mudou os dados: só ela sabe se quer mesmo dois cadastros. */
async function salvarComoOutro(): Promise<void> {
  chave = crypto.randomUUID();
  await salvar(true);
}

/** Outra pessoa excluiu o registro desta ficha. A chave é a mesma até gravar: repetir não cria dois. */
async function salvarComoNovo(): Promise<void> {
  chave ||= crypto.randomUUID();
  await salvar(true);
}

async function verAtual(): Promise<void> {
  if (sujo.value && !(await confirmar("Descartar as alterações?", "O que você digitou some, e a ficha volta como está gravada agora.", "Descartar"))) return;
  await ler();
}

async function salvar(comoNovo = false): Promise<void> {
  if (gravando.value || !pronta.value) return;
  const foco = document.activeElement;
  // sair do campo acerta o que ficou pela metade: a máscara, e o nome escrito no combo sem escolher
  if (foco instanceof HTMLElement) foco.blur();
  const criando = novo.value || comoNovo;
  if (!criando && !sujo.value && !relacaoNaoAchada) {
    if (foco instanceof HTMLElement) foco.focus({ preventScroll: true });
    return;
  }
  gravando.value = true;
  falha.value = null;
  erros.value = {};
  try {
    await relacaoPendente.value;
    if (relacaoNaoAchada) {
      relacaoNaoAchada = false;
      Notify.create({ type: "warning", message: "Ainda não salvei: o nome escrito não existe, e o campo ficou como estava. Confira e salve de novo." });
      return;
    }
    if (!criando && !sujo.value) return;
    if (buscaCep) {
      const veio = await buscaCep;
      if (!veio || enderecoDoCep.value) {
        const motivo = veio ? "o endereço do CEP é outro" : "o endereço não veio pelo CEP";
        Notify.create({ type: "warning", message: `Ainda não salvei: ${motivo}. Confira e salve de novo.` });
        return;
      }
    }
    const corpo = { ...modelo.value, ...(criando ? { chave } : { rev: registro.value?.rev }) };
    const salvo = criando
      ? await pedir<Registro>("POST", `/${props.cadastro}`, { corpo })
      : await pedir<Registro>("PUT", `/${props.cadastro}/${props.id}`, { corpo });
    Notify.create({ type: "positive", message: "Salvo." });
    if (!aqui) return;
    encher(salvo);
    if (criando) {
      liberado = true;
      await roteador.replace({ name: "ficha", params: { cadastro: props.cadastro, id: salvo.id }, query: rota.query });
    } else {
      // sem esperar: já está salvo, e a pessoa pode sair ou salvar de novo
      void atualizarPosicao(salvo.id);
    }
  } catch (e) {
    if (!aqui) {
      Notify.create({ type: "negative", message: `Não salvou: ${textoDoErro(e)}` });
      return;
    }
    const campo = e instanceof ErroApi ? e.campo : null;
    if (campo && campos.value.some((c) => c.nome === campo)) {
      erros.value = { [campo]: textoDoErro(e) };
      gravando.value = false;
      await nextTick();
      document.querySelector<HTMLElement>(`[data-campo="${campo}"] input`)?.focus();
    } else {
      falhou(e);
    }
  } finally {
    gravando.value = false;
    // travar a ficha tirou o foco de onde a pessoa estava. Sem rolar: a faixa do erro acabou de vir à vista
    await nextTick();
    if (aqui && document.activeElement === document.body && foco instanceof HTMLElement) foco.focus({ preventScroll: falha.value !== null });
  }
}

async function excluir(): Promise<void> {
  const r = registro.value;
  if (!r || gravando.value || !(await confirmar("Excluir", `Excluir "${r.nome}"? Não dá para desfazer.`, "Excluir"))) return;
  falha.value = null;
  gravando.value = true;
  excluindo = true;
  try {
    Notify.create({ type: "positive", message: await excluirRegistro(props.cadastro, r) });
    if (aqui) sairSemPerguntar();
  } catch (e) {
    if (aqui) falhou(e);
    else Notify.create({ type: "negative", message: `Não excluiu: ${textoDoErro(e)}` });
  } finally {
    excluindo = false;
    gravando.value = false;
  }
}

/** Volta para a página da lista onde este registro está, com ele escolhido. */
function voltar(): void {
  const posicao = vizinhos.value?.posicao;
  const pagina = posicao && porPagina.value ? Math.ceil(posicao / porPagina.value) : 1;
  void roteador.push({
    name: "lista",
    params: { cadastro: props.cadastro },
    query: {
      ...filtroNaConsulta(filtro.value),
      ...(pagina > 1 ? { pagina } : {}),
      ...(props.id === null ? {} : { sel: props.id }),
    },
  });
}

function sairSemPerguntar(): void {
  liberado = true;
  voltar();
}

function outro(id: number | null | undefined): boolean {
  return id !== null && id !== undefined && id !== props.id;
}

function irPara(id: number | null | undefined): void {
  if (outro(id)) void roteador.push({ name: "ficha", params: { cadastro: props.cadastro, id: String(id) }, query: rota.query });
}

function esperarRelacao(acerto: Promise<Acerto>): void {
  relacaoPendente.value = acerto;
  void acerto.then((deu) => {
    if (relacaoPendente.value !== acerto) return;
    relacaoPendente.value = null;
    relacaoNaoAchada = deu === "nao_achado";
  });
}

function escolherRelacao(campo: string, o: { id: number; nome: string } | null): void {
  relacaoNaoAchada = false;
  modelo.value[campo] = o?.id ?? null;
  nomes.value[campo] = o?.nome ?? "";
  delete erros.value[campo];
}

function aoDigitar(c: Campo): void {
  delete erros.value[c.nome];
  if (c.tipo === "cep") aoDigitarCep(String(modelo.value[c.nome] ?? ""));
}

/** A recusa do programa, ou o aviso de que o texto não cabe. */
function erroDe(c: Campo): string {
  return erros.value[c.nome] || passou(String(modelo.value[c.nome]), c.maximo);
}

/** Ao sair do campo, tira o espaço que veio na colagem e põe a máscara, se o que foi digitado está completo. */
function arrumar(c: Campo): void {
  const texto = limpo(String(modelo.value[c.nome]));
  modelo.value[c.nome] = texto;
  if (c.tipo !== "telefone" && c.tipo !== "cep") return;
  const digitos = c.tipo === "cep" ? cepInteiro(texto) : telefoneInteiro(texto);
  if (digitos) modelo.value[c.nome] = emTexto(c, { [c.nome]: digitos } as Registro);
}

function aoDigitarCep(texto: string): void {
  const digitos = cepInteiro(texto);
  if (digitos === cepVisto) return;
  cepVisto = digitos;
  vezDoCep++;
  avisoCep.value = "";
  enderecoDoCep.value = null;
  buscaCep = digitos ? buscarCep(digitos) : null;
}

async function buscarCep(digitos: string): Promise<boolean> {
  // a pessoa pode ter mudado o CEP enquanto a resposta vinha
  const vez = vezDoCep;
  const aindaVale = (): boolean => aqui && vez === vezDoCep;
  try {
    const achado = await pedir<Cep>("GET", `/ceps/${digitos}`);
    if (!aindaVale()) return true;
    const { muda, ficou } = encaixarEndereco(modelo.value, postoPeloCep, achado);
    preencherEndereco(muda);
    enderecoDoCep.value = ficou ? achado : null;
    avisoCep.value = ficou ? "Mantive o endereço que já estava na ficha." : "Endereço preenchido pela tabela de exemplo.";
    return true;
  } catch (e) {
    if (aindaVale()) avisoCep.value = textoDoErro(e);
    return false;
  } finally {
    if (aindaVale()) buscaCep = null;
  }
}

function preencherEndereco(partes: Partial<Endereco>): void {
  Object.assign(modelo.value, partes);
  for (const nome of Object.keys(partes)) delete erros.value[nome];
  postoPeloCep = partes;
}

function usarEnderecoDoCep(): void {
  const achado = enderecoDoCep.value;
  if (!achado) return;
  // o que a tabela não sabe não apaga o digitado
  const partes = Object.entries(achado).filter(([nome, valor]) => nome in modelo.value && nome !== "cep" && valor);
  preencherEndereco(Object.fromEntries(partes));
  enderecoDoCep.value = null;
  avisoCep.value = "Endereço preenchido pela tabela de exemplo.";
}

async function podeSair(): Promise<boolean> {
  if (liberado) return true;
  if (gravando.value) return aindaSalvando(excluindo ? "excluindo" : "salvando");
  if (!sujo.value) return true;
  return confirmar("Descartar as alterações?", "O que você mudou nesta ficha ainda não foi salvo.", "Descartar");
}
onBeforeRouteLeave(podeSair);
onBeforeRouteUpdate(podeSair);

function aoFechar(e: BeforeUnloadEvent): void {
  if (sujo.value) e.preventDefault();
}

function aoTeclar(e: KeyboardEvent): void {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
    e.preventDefault();
    if (!haDialogo()) void salvar();
    return;
  }
  // o combo fechado dá o Esc por tratado sem fazer nada com ele
  if ((e.defaultPrevented && e.key !== "Escape") || e.ctrlKey || e.metaKey || e.altKey || algoPorCima()) return;
  if (e.key === "Escape") voltar();
  else if (e.key === "PageUp") irPara(vizinhos.value?.anterior);
  else if (e.key === "PageDown") irPara(vizinhos.value?.proximo);
  else return;
  e.preventDefault();
}

onMounted(() => {
  void ler();
  window.addEventListener("keydown", aoTeclar);
  window.addEventListener("beforeunload", aoFechar);
});
onBeforeUnmount(() => {
  aqui = false;
  window.removeEventListener("keydown", aoTeclar);
  window.removeEventListener("beforeunload", aoFechar);
  controle?.abort();
});
</script>

<style>
.topo {
  display: flex;
  align-items: center;
  min-height: 38px;
  margin-bottom: 12px;
}
.vizinhos {
  display: flex;
  align-items: center;
  padding: 2px;
}
.vizinhos .posicao {
  min-width: 78px;
  padding: 0 6px;
  text-align: center;
  font-variant-numeric: tabular-nums;
}
.grupo {
  margin: 0 0 14px;
  padding: 6px 16px 10px;
}
.grupo legend {
  padding: 0 6px;
  font-weight: 600;
}
.campos {
  display: grid;
  grid-template-columns: repeat(6, 1fr);
  gap: 6px 14px;
}
.campo {
  grid-column: span 3;
}
.campo[data-campo="nome"],
.campo[data-campo="logradouro"] {
  grid-column: span 6;
}
.campo-cep,
.campo-uf {
  grid-column: span 2;
}
.do-cep {
  margin: 6px 0 14px;
}
@media (max-width: 700px) {
  .campo {
    grid-column: span 6;
  }
}
</style>
