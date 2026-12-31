<template>
  <q-dialog v-model="aberto" :persistent="gravando" aria-labelledby="nova-categoria">
    <q-card style="width: 380px">
      <q-form :inert="gravando" @submit="salvar">
        <q-card-section>
          <h2 id="nova-categoria" class="titulo">Nova categoria</h2>
        </q-card-section>
        <q-card-section class="q-gutter-y-sm q-pt-none">
          <q-input v-model="texto" outlined dense autofocus label="Nome" maxlength="60" :error="!!erro" :error-message="erro" />
          <q-select v-model="cor" outlined dense emit-value map-options option-value="valor" option-label="rotulo" label="Cor da etiqueta" :options="CORES" />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn v-close-popup flat label="Cancelar" :disable="gravando" />
          <q-btn unelevated color="primary" type="submit" label="Criar" :loading="gravando" />
        </q-card-actions>
      </q-form>
    </q-card>
  </q-dialog>
</template>

<script setup lang="ts">
import { ref, watch } from "vue";
import { chaveGasta, ErroApi, pedir, textoDoErro, type Categoria, type Cor } from "@/api/cliente";
import { CORES } from "./valores";

const props = defineProps<{ nome: string }>();
const aberto = defineModel<boolean>({ required: true });
const emit = defineEmits<{ criada: [Categoria] }>();

const texto = ref("");
const cor = ref<Cor>("acento");
const erro = ref("");
const gravando = ref(false);
let chave = "";

watch(aberto, (a) => {
  if (!a) return;
  texto.value = props.nome;
  cor.value = "acento";
  erro.value = "";
  chave = crypto.randomUUID();
});

async function salvar(): Promise<void> {
  if (gravando.value) return;
  gravando.value = true;
  erro.value = "";
  try {
    const corpo = { nome: texto.value, cor: cor.value, ativa: true, chave };
    emit("criada", await pedir<Categoria>("POST", "/categorias", { corpo }));
    aberto.value = false;
  } catch (e) {
    erro.value = textoDoErro(e);
    // já avisada, a pessoa pode salvar de novo: vale como outro cadastro
    if (e instanceof ErroApi && chaveGasta(e.codigo)) chave = crypto.randomUUID();
  } finally {
    gravando.value = false;
  }
}
</script>
