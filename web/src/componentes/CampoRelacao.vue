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
import type { QSelect } from "quasar";
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { foiCancelado, pedir, textoDoErro, type Categoria } from "@/api/cliente";
import { semAcento } from "@/regras";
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
const emit = defineEmits<{ escolheu: [Opcao | null] }>();

const campo = ref<QSelect | null>(null);
const opcoes = ref<Opcao[]>([]);
const total = ref(0);
const digitado = ref("");
const falha = ref("");
const novaAberta = ref(false);
const controle = ref<AbortController | null>(null);
const escolhida = computed(() => (props.id === null ? null : { id: props.id, nome: props.nome }));
const rotuloNova = computed(() => (digitado.value ? `+ Criar "${digitado.value}"` : "+ Criar nova"));

async function procurar(texto: string, mostrar: (f: () => void) => void): Promise<void> {
  controle.value?.abort();
  const meu = new AbortController();
  controle.value = meu;
  digitado.value = texto.trim();
  let achadas: { itens: Opcao[]; total: number } = { itens: [], total: 0 };
  let problema = "";
  try {
    const consulta = { q: texto, so_ativos: !props.todas, por_pagina: 50 };
    achadas = await pedir("GET", `/${props.relacao}`, { consulta, sinal: meu.signal });
  } catch (e) {
    if (foiCancelado(e)) return;
    problema = textoDoErro(e);
  }
  if (controle.value !== meu) return;
  mostrar(() => {
    opcoes.value = achadas.itens;
    total.value = achadas.total;
    falha.value = problema;
  });
}

function abrirNova(): void {
  novaAberta.value = true;
}

function escolher(o: Opcao | null): void {
  digitado.value = "";
  emit("escolheu", o);
}

/**
 * Quem escreve o nome inteiro e sai sem escolher quis aquele. Qualquer outro texto volta ao que está escolhido: o campo nunca
 * mostra o que não vai ser gravado.
 */
function aoSair(e: FocusEvent): void {
  if (!(e.target instanceof HTMLInputElement)) return;
  // o clique numa opção também tira o foco daqui: quem escolhe é ele
  if (e.relatedTarget instanceof Element && e.relatedTarget.closest(".q-menu, .q-dialog")) return;
  const texto = semAcento(e.target.value);
  if (texto === semAcento(props.nome)) return;
  const iguais = texto === semAcento(digitado.value) ? opcoes.value.filter((o) => semAcento(o.nome) === texto) : [];
  const [unica] = iguais;
  const escolheu = iguais.length === 1 ? unica : undefined;
  if (escolheu) escolher(escolheu);
  campo.value?.updateInputValue(escolheu?.nome ?? props.nome, true);
}

// o `blur` do componente só vem quando o foco sai também do botão de limpar
onMounted(() => (campo.value?.$el as HTMLElement).addEventListener("focusout", aoSair));
onBeforeUnmount(() => (campo.value?.$el as HTMLElement).removeEventListener("focusout", aoSair));
</script>

<style>
.nova {
  color: var(--acento-texto);
}
</style>
