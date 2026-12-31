<template>
  <div class="pagina estreita">
    <h1 class="so-leitor">Parâmetros</h1>
    <div class="parametros-topo">
      <q-tabs :model-value="busca ? '' : guia" dense no-caps inline-label class="guias" @update:model-value="trocarGuia">
        <q-tab v-for="g in guias" :key="g" :name="g" :label="g" />
      </q-tabs>
      <q-space />
      <q-input ref="campoBusca" v-model="texto" outlined dense clearable type="search" class="busca" aria-label="Achar uma opção" placeholder="Achar uma opção">
        <template #append><span class="tecla gt-xs" aria-hidden="true">Ctrl K</span></template>
      </q-input>
    </div>
    <Aviso v-if="falha" :texto="falha">
      <q-btn v-if="antiga" flat dense label="Ler de novo" @click="reler" />
    </Aviso>
    <Aviso v-if="falhaDosParametros" :texto="`Estes podem não ser os valores de agora. ${falhaDosParametros}`">
      <q-btn flat dense label="Tentar de novo" @click="relerParametros" />
    </Aviso>
    <q-form :inert="gravando" @submit="salvar">
      <div class="cartao">
        <div v-for="p in visiveis" :key="p.chave" class="parametro">
          <div class="parametro-texto">
            <div :id="`p-${p.chave}`" class="parametro-titulo">
              {{ p.titulo }}
              <span v-if="busca" class="fraco">· {{ p.guia }}</span>
            </div>
            <div class="fraco">{{ p.explicacao }}</div>
            <code class="fraco">{{ p.chave }}</code>
          </div>
          <div class="parametro-valor">
            <q-toggle
              v-if="p.tipo === 'liga'"
              v-model="valores[p.chave]"
              true-value="sim"
              false-value="nao"
              color="primary"
              :aria-labelledby="`p-${p.chave}`"
            />
            <q-select
              v-else-if="p.tipo === 'opcao'"
              v-model="valores[p.chave]"
              outlined
              dense
              emit-value
              map-options
              option-value="valor"
              option-label="rotulo"
              :options="p.opcoes"
              :aria-label="p.titulo"
            />
            <q-input v-else v-model="valores[p.chave]" outlined dense :placeholder="p.padrao" :aria-label="p.titulo" :error="!!naoCabe(p)" :error-message="naoCabe(p)" />
          </div>
        </div>
        <div v-if="!visiveis.length" class="vazio">Nenhuma opção com esse nome.</div>
      </div>
      <div class="botoes q-mt-md">
        <q-space />
        <q-btn v-if="mudancas.length" flat label="Desfazer" @click="encher" />
        <q-btn unelevated color="primary" type="submit" title="Ctrl+S" :label="rotuloSalvar" :disable="!mudancas.length" :loading="gravando" />
      </div>
    </q-form>
  </div>
</template>

<script setup lang="ts">
import { Notify, type QInput } from "quasar";
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { onBeforeRouteLeave, useRoute, useRouter } from "vue-router";
import { ErroApi, pedir, textoDoErro, type Mudanca, type Parametro } from "@/api/cliente";
import Aviso from "@/componentes/Aviso.vue";
import { aindaSalvando, confirmar, haDialogo } from "@/componentes/confirmar";
import { falhaDosParametros, parametros, relerParametros, trocarParametros } from "@/estado";
import { chaveBusca, passou } from "@/regras";

/** O tamanho que o programa aceita num parâmetro de texto. */
const TEXTO_MAXIMO = 60;

const rota = useRoute();
const roteador = useRouter();

/** Os parâmetros sobre os quais a pessoa está mexendo. */
const base = ref<readonly Parametro[]>([]);
const valores = ref<Record<string, string>>({});
const texto = ref<string | null>("");
const falha = ref("");
const antiga = ref(false);
const gravando = ref(false);
const campoBusca = ref<QInput | null>(null);

const guias = computed(() => [...new Set(parametros.value.map((p) => p.guia))]);
const guia = computed(() => guias.value.find((g) => g === rota.query.guia) ?? guias.value[0] ?? "");
const busca = computed(() => chaveBusca(texto.value ?? ""));
const visiveis = computed(() =>
  parametros.value.filter((p) =>
    busca.value ? chaveBusca(`${p.titulo} ${p.chave} ${p.explicacao}`).includes(busca.value) : p.guia === guia.value,
  ),
);
const mudancas = computed<Mudanca[]>(() =>
  base.value
    .filter((p) => (valores.value[p.chave] ?? "") !== p.valor)
    .map((p) => ({ chave: p.chave, valor: valores.value[p.chave] ?? "", rev: p.rev })),
);
const rotuloSalvar = computed(() => (mudancas.value.length > 1 ? `Salvar ${mudancas.value.length} mudanças` : "Salvar"));

function naoCabe(p: Parametro): string {
  return passou(valores.value[p.chave] ?? p.valor, TEXTO_MAXIMO);
}

function encher(): void {
  base.value = parametros.value;
  valores.value = Object.fromEntries(base.value.map((p) => [p.chave, p.valor]));
}
// com mudança por salvar, o que chega de fora não entra por baixo: a versão nova com o valor velho gravaria por cima do outro
watch(
  [parametros, () => mudancas.value.length === 0],
  ([novos, nadaMudado]) => {
    if (nadaMudado && base.value !== novos) encher();
  },
  { immediate: true },
);

function aceitar(lista: Parametro[]): void {
  trocarParametros(lista);
  encher();
}

function trocarGuia(g: string): void {
  if (!g) return;
  texto.value = "";
  void roteador.replace({ query: { guia: g } });
}

async function salvar(): Promise<void> {
  if (gravando.value || !mudancas.value.length) return;
  gravando.value = true;
  falha.value = "";
  antiga.value = false;
  try {
    aceitar(await pedir<Parametro[]>("PUT", "/parametros", { corpo: mudancas.value }));
    Notify.create({ type: "positive", message: "Salvo." });
  } catch (e) {
    antiga.value = e instanceof ErroApi && e.codigo === "rev_antiga";
    falha.value = antiga.value ? "Alguém mudou os parâmetros antes de você. Leia de novo e refaça." : textoDoErro(e);
  } finally {
    gravando.value = false;
  }
}

async function reler(): Promise<void> {
  if (mudancas.value.length && !(await confirmar("Descartar as mudanças?", "O que você mudou some, e os parâmetros voltam como estão gravados agora.", "Descartar"))) return;
  try {
    aceitar(await pedir<Parametro[]>("GET", "/parametros"));
    falha.value = "";
    antiga.value = false;
  } catch (e) {
    falha.value = textoDoErro(e);
  }
}

onBeforeRouteLeave(() => {
  if (gravando.value) return aindaSalvando();
  if (!mudancas.value.length) return true;
  return confirmar("Descartar as mudanças?", "Há parâmetros alterados que ainda não foram salvos.", "Descartar");
});

function aoTeclar(e: KeyboardEvent): void {
  if (!(e.ctrlKey || e.metaKey)) return;
  const tecla = e.key.toLowerCase();
  if (tecla !== "k" && tecla !== "s") return;
  // mesmo com um diálogo por cima: sem isto, o navegador abriria o "Salvar página" dele
  e.preventDefault();
  if (haDialogo()) return;
  if (tecla === "k") campoBusca.value?.focus();
  else void salvar();
}
function aoFechar(e: BeforeUnloadEvent): void {
  if (mudancas.value.length) e.preventDefault();
}
onMounted(() => {
  window.addEventListener("keydown", aoTeclar);
  window.addEventListener("beforeunload", aoFechar);
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", aoTeclar);
  window.removeEventListener("beforeunload", aoFechar);
});
</script>

<style>
.parametros-topo {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin-bottom: 12px;
}
.parametros-topo .busca {
  width: 260px;
  padding-bottom: 0;
}
.guias .q-tab--active {
  color: var(--acento-texto);
}
.parametro {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px 24px;
  padding: 14px 16px;
}
.parametro + .parametro {
  border-top: 1px solid var(--borda);
}
.parametro-texto {
  flex: 1 1 320px;
}
.parametro-titulo {
  font-weight: 600;
}
.parametro-valor {
  flex: 0 0 220px;
}
.parametro code {
  font-size: 12px;
}
</style>
