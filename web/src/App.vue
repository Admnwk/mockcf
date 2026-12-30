<template>
  <div class="casca">
    <MenuLateral v-model:aberto="menuAberto" />
    <div class="palco">
      <header class="barra-celular">
        <q-btn flat round dense :icon="matMenu" aria-label="Abrir o menu" @click="menuAberto = true" />
        <span>{{ empresa }}</span>
      </header>
      <main>
        <div v-if="falha" class="pagina">
          <div class="aviso" role="alert">
            {{ falha }}
            <q-btn flat dense label="Tentar de novo" @click="iniciar" />
          </div>
        </div>
        <!-- cada cadastro tem a própria tela; dentro dele, andar entre as fichas aproveita a mesma -->
        <router-view v-else-if="pronto" v-slot="{ Component, route }">
          <component :is="Component" :key="String(route.params.cadastro ?? route.name)" />
        </router-view>
        <div v-else class="pagina fraco">Carregando…</div>
      </main>
    </div>
  </div>
</template>

<script setup lang="ts">
import { matMenu } from "@quasar/extras/material-icons";
import { onMounted, ref, watch } from "vue";
import { textoDoErro } from "@/api/cliente";
import MenuLateral from "@/componentes/MenuLateral.vue";
import { carregar, empresa } from "@/estado";

const pronto = ref(false);
const falha = ref("");
const menuAberto = ref(false);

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
