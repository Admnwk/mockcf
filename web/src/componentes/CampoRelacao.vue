<template>
  <q-select
    v-bind="$attrs"
    ref="campo"
    outlined
    dense
    clearable
    use-input
    hide-selected
    fill-input
    input-debounce="150"
    maxlength="200"
    option-value="id"
    option-label="nome"
    :model-value="escolhida"
    :options="opcoes"
    :label="rotulo"
    :hint="ajuda"
    :error="erro === undefined ? undefined : true"
    :error-message="erro"
    @filter="procurar"
    @filter-abort="controle?.abort()"
    @update:model-value="escolher"
    @input-value="avisarEscrito"
  >
    <template #option="{ itemProps, opt }">
      <q-item v-bind="itemProps">
        <q-item-section>
          <span>
            <EtiquetaCor :cor="opt.cor">{{ opt.nome }}</EtiquetaCor>
            <span v-if="!opt.ativa" class="inativo">desativada</span>
          </span>
        </q-item-section>
      </q-item>
    </template>
    <template #no-option>
      <q-item>
        <q-item-section class="fraco">{{ falha || "Nada com esse nome." }}</q-item-section>
      </q-item>
      <q-item v-if="criar" v-close-popup clickable @click="abrirNova"><q-item-section>{{ rotuloNova }}</q-item-section></q-item>
    </template>
    <template #after-options>
      <q-item v-if="total > opcoes.length">
        <q-item-section class="fraco">Mostrando {{ opcoes.length }} de {{ total }}. Digite para achar as outras.</q-item-section>
      </q-item>
      <q-separator v-if="criar" />
      <q-item v-if="criar" v-close-popup clickable @click="abrirNova"><q-item-section class="nova">{{ rotuloNova }}</q-item-section></q-item>
    </template>
  </q-select>
  <NovaCategoria v-if="criar" v-model="novaAberta" :nome="digitado" @criada="escolher" />
</template>

<script setup lang="ts">
import { Notify, type QSelect } from "quasar";
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { foiCancelado, pedir, textoDoErro, type Categoria } from "@/api/cliente";
import { limpo, semAcento, type Acerto } from "@/regras";
import EtiquetaCor from "./EtiquetaCor.vue";
import NovaCategoria from "./NovaCategoria.vue";

defineOptions({ inheritAttrs: false });

type Opcao = Pick<Categoria, "id" | "nome" | "cor" | "ativa">;

const props = defineProps<{
  /** O cadastro de onde vêm as opções. */
  relacao: string;
  rotulo: string;
  id: number | null;
  nome: string;
  criar?: boolean;
  /** Oferece também as desativadas: num filtro, os registros delas continuam lá. */
  todas?: boolean;
  ajuda?: string;
  erro?: string;
}>();
const emit = defineEmits<{
  escolheu: [Opcao | null];
  /** Há um nome escrito que ainda não é uma escolha. */
  escrito: [boolean];
  /** A pessoa saiu com um nome escrito. Antes de a promessa dizer se ele virou uma escolha, não é hora de gravar. */
  acertando: [Promise<Acerto>];
}>();

const campo = ref<QSelect | null>(null);
const opcoes = ref<Opcao[]>([]);
const total = ref(0);
const digitado = ref("");
/** O texto que trouxe as opções da lista, e se elas são todas as dele. */
let respondido = "";
let completas = false;
/** Conta o que a pessoa escreve e escolhe: a decisão sobre um texto não vale depois de outra ação dela. */
let vez = 0;
const falha = ref("");
const novaAberta = ref(false);
const controle = ref<AbortController | null>(null);
const escolhida = computed(() => (props.id === null ? null : { id: props.id, nome: props.nome }));
const rotuloNova = computed(() => (digitado.value ? `+ Criar "${digitado.value}"` : "+ Criar nova"));

type Achadas = { itens: Opcao[]; total: number; paginas: number };

function buscar(texto: string, { pagina = 1, sinal }: { pagina?: number; sinal?: AbortSignal } = {}): Promise<Achadas> {
  const consulta = { q: texto, so_ativos: !props.todas, por_pagina: 50, pagina };
  return pedir("GET", `/${props.relacao}`, { consulta, sinal });
}

async function procurar(texto: string, mostrar: (f: () => void) => void): Promise<void> {
  controle.value?.abort();
  const meu = new AbortController();
  controle.value = meu;
  digitado.value = texto.trim();
  let achadas: Achadas = { itens: [], total: 0, paginas: 1 };
  let problema = "";
  try {
    achadas = await buscar(texto, { sinal: meu.signal });
  } catch (e) {
    if (foiCancelado(e)) return;
    problema = textoDoErro(e);
  }
  if (controle.value !== meu) return;
  mostrar(() => {
    respondido = texto;
    completas = !problema && achadas.paginas <= 1;
    opcoes.value = achadas.itens;
    total.value = achadas.total;
    falha.value = problema;
  });
}

function abrirNova(): void {
  novaAberta.value = true;
}

function escolher(o: Opcao | null): void {
  vez++;
  digitado.value = "";
  emit("escrito", false);
  emit("escolheu", o);
}

function chaveDe(nome: string): string {
  return semAcento(limpo(nome));
}

function avisarEscrito(texto: string): void {
  emit("escrito", chaveDe(texto) !== chaveDe(props.nome));
}

/** O que a pessoa escreve agora vale mais que a decisão sobre o que escreveu antes. */
function aoEscrever(e: Event): void {
  if (!(e.target instanceof HTMLInputElement)) return;
  vez++;
  avisarEscrito(e.target.value);
}

/**
 * Quem escreve o nome inteiro e sai sem escolher quis aquele. Qualquer outro texto volta ao que está escolhido: o campo nunca
 * mostra o que não vai ser gravado.
 */
function aoSair(e: FocusEvent): void {
  if (!(e.target instanceof HTMLInputElement)) return;
  // o clique numa opção também tira o foco daqui: quem escolhe é ele
  if (e.relatedTarget instanceof Element && e.relatedTarget.closest(".q-menu, .q-dialog")) return;
  const texto = limpo(e.target.value);
  if (chaveDe(texto) === chaveDe(props.nome)) return;
  // apagou tudo: é o mesmo que o botão de limpar
  if (texto) emit("acertando", acertar(texto));
  else escolher(null);
}

async function acertar(texto: string): Promise<Acerto> {
  const minha = vez;
  let escolhido = opcoes.value.find((o) => chaveDe(o.nome) === chaveDe(texto));
  let problema = "";
  if (!escolhido && !(completas && chaveDe(respondido) === chaveDe(texto))) {
    // saiu antes de as opções deste texto chegarem, ou elas são mais do que a lista mostra
    try {
      escolhido = await acharIgual(texto);
    } catch (e) {
      problema = ` ${textoDoErro(e)}`;
    }
    if (minha !== vez) return "superado";
  }
  if (escolhido) escolher(escolhido);
  else Notify.create({ type: "warning", message: `${props.rotulo}: não achei "${texto}". Ficou como estava.${problema}` });
  campo.value?.updateInputValue(escolhido?.nome ?? props.nome, true);
  return escolhido ? "achado" : "nao_achado";
}

async function acharIgual(texto: string): Promise<Opcao | undefined> {
  for (let pagina = 1, paginas = 1; pagina <= paginas; pagina++) {
    const lida = await buscar(texto, { pagina });
    const igual = lida.itens.find((o) => chaveDe(o.nome) === chaveDe(texto));
    if (igual) return igual;
    paginas = lida.paginas;
  }
  return undefined;
}

// o `blur` do componente só vem quando o foco sai também do botão de limpar
onMounted(() => {
  const el = campo.value?.$el as HTMLElement;
  el.addEventListener("focusout", aoSair);
  el.addEventListener("input", aoEscrever);
});
onBeforeUnmount(() => {
  const el = campo.value?.$el as HTMLElement;
  el.removeEventListener("focusout", aoSair);
  el.removeEventListener("input", aoEscrever);
});
</script>

<style>
.nova {
  color: var(--acento-texto);
}
</style>
