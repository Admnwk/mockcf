<template>
  <div class="casca">
    <MenuLateral v-model:aberto="menuAberto" />
    <div class="palco">
      <header class="barra-celular">
        <q-btn ref="botaoMenu" flat round dense :icon="matMenu" aria-label="Abrir o menu" @click="menuAberto = true" />
        <span>{{ empresa }}</span>
      </header>
      <main>
        <div v-if="falha" class="pagina">
          <Aviso :texto="falha">
            <q-btn flat dense label="Tentar de novo" @click="iniciar" />
          </Aviso>
        </div>
        <!-- cada registro tem a própria tela: resposta atrasada de um nunca cai na ficha de outro -->
        <router-view v-else-if="pronto" v-slot="{ Component, route }">
          <component :is="Component" :key="chaveDaTela(route)" />
        </router-view>
        <div v-else class="pagina fraco">Carregando…</div>
      </main>
    </div>
  </div>
</template>

<script setup lang="ts">
import { matMenu } from "@quasar/extras/material-icons";
import type { QBtn } from "quasar";
import { nextTick, onMounted, ref, watch } from "vue";
import { useRoute, type RouteLocationNormalizedLoaded } from "vue-router";
import { textoDoErro } from "@/api/cliente";
import Aviso from "@/componentes/Aviso.vue";
import MenuLateral from "@/componentes/MenuLateral.vue";
import { carregar, empresa, relerParametros } from "@/estado";

const rota = useRoute();
const pronto = ref(false);
const falha = ref("");
const menuAberto = ref(false);
const botaoMenu = ref<QBtn | null>(null);

function chaveDaTela(r: RouteLocationNormalizedLoaded): string {
  return [r.name, r.params.cadastro, r.params.id].map(String).join("/");
}

async function iniciar(): Promise<void> {
  falha.value = "";
  try {
    await carregar();
    pronto.value = true;
  } catch (e) {
    falha.value = textoDoErro(e);
  }
}
watch(empresa, (nome) => (document.title = nome || "mockcf"));
// a gaveta que se fecha leva o foco com ela: ele volta para o botão que a abriu
watch(menuAberto, async (aberto) => {
  if (aberto) return;
  await nextTick();
  const foco = document.activeElement;
  if (!foco || foco === document.body || foco.closest(".menu")) (botaoMenu.value?.$el as HTMLElement | undefined)?.focus();
});
watch(
  () => chaveDaTela(rota),
  () => {
    if (pronto.value) void relerParametros();
  },
);
onMounted(iniciar);
</script>

<style>
.casca {
  display: flex;
  height: 100vh;
  height: 100dvh;
  overflow: hidden;
}
.palco {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}
.palco > main {
  /* prende aqui o que tem posição absoluta: solto, ele faria a janela inteira rolar */
  position: relative;
  flex: 1;
  min-height: 0;
  overflow: auto;
}
.barra-celular {
  display: none;
}
@media (max-width: 700px) {
  .barra-celular {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: var(--fundo);
    border-bottom: 1px solid var(--borda);
    font-weight: 600;
  }
}
</style>
