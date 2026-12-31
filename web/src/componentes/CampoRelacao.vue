<template>
  <q-select
    v-bind="$attrs"
    outlined
    dense
    clearable
    use-input
    hide-selected
    fill-input
    input-debounce="150"
    maxlength="60"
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
          <span><EtiquetaCor :cor="opt.cor">{{ opt.nome }}</EtiquetaCor></span>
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
import { computed, ref } from "vue";
import { foiCancelado, pedir, textoDoErro, type Categoria } from "@/api/cliente";
import EtiquetaCor from "./EtiquetaCor.vue";
import NovaCategoria from "./NovaCategoria.vue";

defineOptions({ inheritAttrs: false });

type Opcao = Pick<Categoria, "id" | "nome" | "cor">;

const props = defineProps<{
  /** O cadastro de onde vêm as opções. */
  relacao: string;
  rotulo: string;
  id: number | null;
  nome: string;
  criar?: boolean;
  ajuda?: string;
  erro?: string;
}>();
const emit = defineEmits<{ escolheu: [Opcao | null] }>();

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
    const consulta = { q: texto, so_ativos: true, por_pagina: 50 };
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
  emit("escolheu", o);
}
</script>

<style>
.nova {
  color: var(--acento-texto);
}
</style>
