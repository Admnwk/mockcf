<template>
  <div v-if="cad" class="pagina">
    <h1 class="so-leitor">{{ cad.rotulo }}</h1>
    <div class="cartao">
      <div class="ferramentas">
        <q-input
          ref="campoBusca"
          v-model="texto"
          outlined
          dense
          clearable
          debounce="200"
          type="search"
          class="busca"
          :aria-label="`Buscar por ${cad.busca}`"
          :placeholder="`Buscar por ${cad.busca}`"
          @update:model-value="(v) => filtrar({ q: String(v ?? '') })"
          @keydown.down.prevent="escolher(sel < 0 ? 0 : sel, true)"
          @keydown.enter.prevent="escolher(0, true)"
        >
          <template #prepend><q-icon :name="matSearch" /></template>
          <template #append><span class="tecla gt-xs" aria-hidden="true">/</span></template>
        </q-input>
        <CampoRelacao
          v-for="c in relacoes"
          :id="filtro.campos[c.nome] ?? null"
          :key="c.nome"
          class="filtro"
          :relacao="c.relacao ?? ''"
          :rotulo="c.rotulo"
          :nome="nomeDoFiltro(c.nome)"
          @escolheu="(o) => filtrarRelacao(c.nome, o)"
        />
        <q-toggle
          :model-value="filtro.soAtivos"
          label="Só ativos"
          color="primary"
          @update:model-value="(v) => filtrar({ soAtivos: !!v })"
        />
        <q-space />
        <q-btn unelevated color="primary" :icon="matAdd" :label="cad.novo" title="Insert" :to="paraNovo" />
      </div>

      <div v-if="falha" class="aviso falha" role="alert">
        {{ falha }}
        <q-btn flat dense label="Tentar de novo" @click="ler" />
      </div>

      <div v-if="lista && lista.itens.length" class="rolagem" :aria-busy="lendo">
        <table class="grade">
          <thead>
            <tr>
              <th v-for="c in colunas" :key="c.nome" scope="col" :class="c.tipo">{{ c.rotulo }}</th>
              <th scope="col" class="acoes"><span class="so-leitor">Ações</span></th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="(r, i) in lista.itens"
              :key="r.id"
              :class="{ sel: i === sel }"
              @click="escolher(i)"
              @dblclick="abrir(r)"
            >
              <td v-for="c in colunas" :key="c.nome" :class="c.tipo">
                <template v-if="c.nome === 'nome'">
                  <router-link :to="paraFicha(r)" class="nome" @focus="sel = i" @click.exact.prevent="abrir(r)">{{ r.nome }}</router-link>
                  <span v-if="r[cad.campo_ativo] === false" class="inativo">desativado</span>
                </template>
                <EtiquetaCor v-else-if="corDaEtiqueta(c, r)" :cor="corDaEtiqueta(c, r)!">{{ emTexto(c, r) }}</EtiquetaCor>
                <template v-else>{{ emTexto(c, r) }}</template>
              </td>
              <td class="acoes">
                <q-btn flat round dense size="sm" :icon="matMoreVert" :aria-label="`Ações de ${r.nome}`" @dblclick.stop>
                  <q-menu auto-close>
                    <q-list dense style="min-width: 140px">
                      <q-item clickable @click="abrir(r)"><q-item-section>Abrir</q-item-section></q-item>
                      <q-item clickable @click="excluir(r)"><q-item-section class="perigo">Excluir</q-item-section></q-item>
                    </q-list>
                  </q-menu>
                </q-btn>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <div v-else-if="lista" class="vazio">
        <p>{{ filtrada ? "Nada neste filtro." : cad.vazio }}</p>
        <q-btn v-if="filtrada" outline label="Limpar o filtro" @click="limpar" />
      </div>
      <div v-else-if="!falha" class="vazio fraco">Carregando…</div>

      <div v-if="lista" class="rodape">
        <span role="status"><b>{{ linhas.de }}–{{ linhas.ate }}</b> de <b>{{ lista.total }}</b></span>
        <nav aria-label="Páginas">
          <q-btn flat round dense :icon="matFirstPage" aria-label="Primeira página" :disable="lista.pagina <= 1" @click="irPara(1)" />
          <q-btn flat round dense :icon="matChevronLeft" aria-label="Página anterior" title="Page Up" :disable="lista.pagina <= 1" @click="irPara(lista.pagina - 1)" />
          <span class="q-px-sm">{{ lista.pagina }} / {{ lista.paginas }}</span>
          <q-btn flat round dense :icon="matChevronRight" aria-label="Próxima página" title="Page Down" :disable="lista.pagina >= lista.paginas" @click="irPara(lista.pagina + 1)" />
          <q-btn flat round dense :icon="matLastPage" aria-label="Última página" :disable="lista.pagina >= lista.paginas" @click="irPara(lista.paginas)" />
        </nav>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  matAdd,
  matChevronLeft,
  matChevronRight,
  matFirstPage,
  matLastPage,
  matMoreVert,
  matSearch,
} from "@quasar/extras/material-icons";
import { Notify, type QInput } from "quasar";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter, type RouteLocationRaw } from "vue-router";
import { foiCancelado, pedir, textoDoErro, type Lista, type Registro } from "@/api/cliente";
import CampoRelacao from "@/componentes/CampoRelacao.vue";
import EtiquetaCor from "@/componentes/EtiquetaCor.vue";
import { algoPorCima, confirmar } from "@/componentes/confirmar";
import { corDaEtiqueta, emTexto } from "@/componentes/valores";
import { cadastro } from "@/estado";
import { andar, faixa, filtroNaConsulta, lerFiltro, lerNumero, linhaQueComeca, type Filtro } from "@/regras";

const props = defineProps<{ cadastro: string }>();
const rota = useRoute();
const meuCadastro = props.cadastro;
const roteador = useRouter();

const cad = computed(() => cadastro(props.cadastro));
const colunas = computed(() => cad.value?.campos.filter((c) => c.na_lista) ?? []);
const relacoes = computed(() => cad.value?.campos.filter((c) => cad.value?.filtros.includes(c.nome)) ?? []);
const filtro = computed(() => lerFiltro(rota.query, cad.value?.filtros ?? []));
const filtrada = computed(() => Object.keys(filtroNaConsulta(filtro.value)).length > 0);

const lista = ref<Lista | null>(null);
const lendo = ref(false);
const falha = ref("");
const sel = ref(-1);
const texto = ref<string | null>(filtro.value.q);
/** O nome da relação escolhida em cada filtro, com o id a que pertence. */
const nomes = ref<Record<string, { id: number; nome: string }>>({});
const campoBusca = ref<QInput | null>(null);
const linhas = computed(() =>
  lista.value ? faixa(lista.value.pagina, lista.value.por_pagina, lista.value.itens.length) : { de: 0, ate: 0 },
);
const paraNovo = computed<RouteLocationRaw>(() => ({
  name: "novo",
  params: { cadastro: props.cadastro },
  query: filtroNaConsulta(filtro.value),
}));

let controle: AbortController | null = null;

async function ler(): Promise<void> {
  controle?.abort();
  const meu = new AbortController();
  controle = meu;
  lendo.value = true;
  falha.value = "";
  try {
    const f = filtro.value;
    const consulta = { ...f.campos, q: f.q, so_ativos: f.soAtivos, pagina: lerNumero(rota.query, "pagina") };
    const nova = await pedir<Lista>("GET", `/${props.cadastro}`, { consulta, sinal: meu.signal });
    if (controle !== meu) return;
    const pedida = nova.itens.findIndex((r) => r.id === lerNumero(rota.query, "sel"));
    lista.value = nova;
    sel.value = pedida >= 0 ? pedida : andar(Math.max(sel.value, 0), 0, nova.itens.length);
    void mostrarLinha(false);
  } catch (e) {
    if (foiCancelado(e) || controle !== meu) return;
    falha.value = textoDoErro(e);
  } finally {
    if (controle === meu) lendo.value = false;
  }
}

/** O nome da relação filtrada, quando a tela abre já com o filtro no endereço. */
async function lerNomes(): Promise<void> {
  for (const c of relacoes.value) {
    const id = filtro.value.campos[c.nome];
    if (id === undefined || nomes.value[c.nome]?.id === id) continue;
    try {
      const { nome } = await pedir<Registro>("GET", `/${c.relacao}/${id}`);
      if (filtro.value.campos[c.nome] === id) nomes.value[c.nome] = { id, nome };
    } catch (e) {
      Notify.create({ type: "negative", message: `${c.rotulo} do filtro: ${textoDoErro(e)}` });
    }
  }
}

function nomeDoFiltro(campo: string): string {
  const n = nomes.value[campo];
  const id = filtro.value.campos[campo];
  if (id === undefined) return "";
  return n?.id === id ? n.nome : `nº ${id}`;
}

// só o que muda a lista: a linha escolhida também mora no endereço e não pede nova leitura
watch(
  () => (rota.name === "lista" ? JSON.stringify([filtro.value, lerNumero(rota.query, "pagina")]) : null),
  (chave) => {
    if (chave === null) return;
    if ((texto.value ?? "").trim() !== filtro.value.q) texto.value = filtro.value.q;
    void ler();
    void lerNomes();
  },
  { immediate: true },
);

function nestaLista(): boolean {
  return rota.name === "lista" && rota.params.cadastro === meuCadastro;
}

function filtrar(muda: Partial<Filtro>): void {
  // a busca espera a pessoa parar de digitar, e pode avisar depois de ela já ter saído daqui
  if (!nestaLista()) return;
  const f = { ...filtro.value, ...muda };
  sel.value = 0;
  void roteador.replace({ query: filtroNaConsulta(f) });
}

function filtrarRelacao(campo: string, o: { id: number; nome: string } | null): void {
  const campos = { ...filtro.value.campos };
  delete campos[campo];
  if (o) campos[campo] = o.id;
  if (o) nomes.value[campo] = o;
  filtrar({ campos });
}

function limpar(): void {
  texto.value = "";
  nomes.value = {};
  filtrar({ q: "", soAtivos: false, campos: {} });
}

function irPara(pagina: number): void {
  if (!lista.value || pagina < 1 || pagina > lista.value.paginas || pagina === lista.value.pagina) return;
  void roteador.replace({ query: { ...filtroNaConsulta(filtro.value), pagina } });
}

function paraFicha(r: Registro): RouteLocationRaw {
  return { name: "ficha", params: { cadastro: props.cadastro, id: r.id }, query: filtroNaConsulta(filtro.value) };
}

async function abrir(r: Registro): Promise<void> {
  if (!nestaLista()) return;
  // deixa a linha no endereço da lista: o "voltar" do navegador cai nela
  await roteador.replace({ query: { ...rota.query, sel: r.id } });
  await roteador.push(paraFicha(r));
}

async function excluir(r: Registro): Promise<void> {
  if (!(await confirmar("Excluir", `Excluir "${r.nome}"? Não dá para desfazer.`, "Excluir"))) return;
  try {
    await pedir("DELETE", `/${props.cadastro}/${r.id}`, { consulta: { rev: r.rev } });
    Notify.create({ type: "positive", message: `Excluído: ${r.nome}.` });
  } catch (e) {
    Notify.create({ type: "negative", message: textoDoErro(e) });
  }
  await ler();
}

function escolher(i: number, focar = false): void {
  sel.value = andar(i, 0, lista.value?.itens.length ?? 0);
  void mostrarLinha(focar);
}

async function mostrarLinha(focar: boolean): Promise<void> {
  await nextTick();
  const linha = document.querySelector(".grade tr.sel");
  linha?.scrollIntoView({ block: "nearest" });
  if (focar) linha?.querySelector<HTMLElement>("a.nome")?.focus({ preventScroll: true });
}

let digitado = "";
let relogio = 0;

function procurarLetra(letra: string): void {
  window.clearTimeout(relogio);
  relogio = window.setTimeout(() => (digitado = ""), 700);
  digitado += letra;
  const i = linhaQueComeca(lista.value?.itens.map((r) => r.nome) ?? [], digitado);
  if (i >= 0) escolher(i, true);
}

function aoTeclar(e: KeyboardEvent): void {
  if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || algoPorCima() || !lista.value) return;
  const alvo = e.target instanceof Element ? e.target : null;
  if (alvo?.closest("input, textarea, select, .menu")) return;
  const atual = lista.value.itens[sel.value];
  const acoes: Record<string, () => void> = {
    "/": () => campoBusca.value?.focus(),
    Insert: () => void roteador.push(paraNovo.value),
    ArrowDown: () => escolher(sel.value + 1, true),
    ArrowUp: () => escolher(sel.value - 1, true),
    Home: () => escolher(0, true),
    End: () => escolher(Number.MAX_SAFE_INTEGER, true),
    PageDown: () => irPara((lista.value?.pagina ?? 0) + 1),
    PageUp: () => irPara((lista.value?.pagina ?? 0) - 1),
    Delete: () => void (atual && excluir(atual)),
  };
  const acao = acoes[e.key];
  if (acao) {
    e.preventDefault();
    acao();
  } else if (e.key === "Enter") {
    // num botão ou link com foco, o Enter é dele
    if (alvo?.closest("button, a") || !atual) return;
    e.preventDefault();
    void abrir(atual);
  } else if (e.key.length === 1 && e.key !== " ") {
    procurarLetra(e.key);
  }
}

onMounted(() => window.addEventListener("keydown", aoTeclar));
onBeforeUnmount(() => {
  window.removeEventListener("keydown", aoTeclar);
  window.clearTimeout(relogio);
  controle?.abort();
});
</script>

<style>
.ferramentas {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  padding: 12px;
}
.ferramentas .busca {
  flex: 1 1 260px;
  max-width: 460px;
}
.ferramentas .filtro {
  flex: 0 1 210px;
}
.ferramentas .q-field {
  padding-bottom: 0;
}
.falha {
  margin: 0 12px 12px;
}
.rolagem {
  position: relative;
  overflow-x: auto;
}
.grade {
  width: 100%;
  border-collapse: collapse;
}
.grade th {
  padding: 8px 12px;
  text-align: left;
  font-size: 12px;
  font-weight: 600;
  color: var(--texto-fraco);
  border-bottom: 1px solid var(--borda);
}
.grade td {
  padding: 0 12px;
  height: 42px;
  border-bottom: 1px solid var(--borda);
  white-space: nowrap;
}
.grade .numero {
  text-align: right;
}
.grade .telefone,
.grade .numero {
  font-variant-numeric: tabular-nums;
}
.grade .acoes {
  width: 1%;
  text-align: right;
}
.grade tbody tr {
  cursor: default;
}
.grade tbody tr:hover {
  background: var(--superficie-2);
}
.grade tr.sel {
  background: var(--superficie-2);
  box-shadow: inset 2px 0 0 var(--marca);
}
.grade .nome {
  font-weight: 600;
  text-decoration: none;
}
.grade .nome:hover {
  text-decoration: underline;
}
.inativo {
  margin-left: 8px;
  font-size: 12px;
  color: var(--texto-fraco);
}
.rodape {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 8px 12px;
  position: sticky;
  bottom: -1px;
  background: var(--superficie);
  border-top: 1px solid var(--borda);
  border-radius: 0 0 10px 10px;
}
.grade tbody tr:last-child td {
  border-bottom: 0;
}
</style>
