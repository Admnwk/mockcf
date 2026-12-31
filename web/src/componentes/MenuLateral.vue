<template>
  <div v-if="aberto" class="menu-fundo" @click="emit('update:aberto', false)" />
  <!-- o menu abre sozinho e empurra a tela; ao sair, encolhe para o trilho e a tela volta -->
  <div class="menu-trilho" :class="{ largo: expandido }">
    <nav
      ref="nav"
      class="menu"
      :class="{ largo: expandido, aberto }"
      aria-label="Menu principal"
      @pointerenter="sobre = $event.pointerType !== 'touch'"
      @pointerleave="sobre = false"
      @focusin="aoFocar"
      @focusout="aoSair"
    >
      <div class="menu-marca">
        <span class="menu-selo" aria-hidden="true">CF</span>
        <span class="menu-texto">{{ empresa }}</span>
      </div>

      <div class="menu-lista">
        <section v-for="s in MENU" :key="s.rotulo" class="menu-secao">
          <div class="menu-rotulo" aria-hidden="true">{{ s.rotulo }}</div>
          <router-link
            v-for="i in s.itens"
            :key="i.para"
            class="menu-item"
            :class="{ ativo: aqui(i) }"
            :aria-current="aqui(i) ? 'page' : undefined"
            :to="i.para"
            :title="expandido ? undefined : i.rotulo"
            @click="navegou"
          >
            <q-icon class="menu-icone" :name="i.icone" />
            <span class="menu-texto">{{ i.rotulo }}</span>
          </router-link>
          <div v-for="g in s.grupos" :key="g.id">
            <button
              type="button"
              class="menu-item"
              :class="{ 'filho-ativo': g.filhos.some(aqui) }"
              :aria-expanded="grupo === g.id && expandido"
              :aria-controls="`menu-${g.id}`"
              :title="expandido ? undefined : g.rotulo"
              @click="alternar(g.id)"
            >
              <q-icon class="menu-icone" :name="g.icone" />
              <span class="menu-texto">{{ g.rotulo }}</span>
              <q-icon class="menu-seta" :class="{ virada: grupo === g.id }" :name="matChevronRight" />
            </button>
            <div v-show="grupo === g.id && expandido" :id="`menu-${g.id}`" class="menu-filhos">
              <router-link
                v-for="f in g.filhos"
                :key="f.para"
                class="menu-filho"
                :class="{ ativo: aqui(f) }"
                :aria-current="aqui(f) ? 'page' : undefined"
                :to="f.para"
                @click="navegou"
              >
                {{ f.rotulo }}
              </router-link>
            </div>
          </div>
        </section>
      </div>

      <div class="menu-pe">
        <button type="button" class="menu-item" :title="expandido ? undefined : rotuloTema" @click="alternarTema">
          <q-icon class="menu-icone" :name="tema === 'escuro' ? matLightMode : matDarkMode" />
          <span class="menu-texto">{{ rotuloTema }}</span>
        </button>
        <button
          type="button"
          class="menu-item menu-pino"
          :aria-pressed="fixo"
          :title="expandido ? undefined : 'Fixar menu'"
          @click="alternarFixo"
        >
          <q-icon class="menu-icone" :name="fixo ? matKeyboardDoubleArrowLeft : matKeyboardDoubleArrowRight" />
          <span class="menu-texto">{{ fixo ? "Soltar menu" : "Fixar menu" }}</span>
        </button>
      </div>
    </nav>
  </div>
</template>

<script setup lang="ts">
import {
  matChevronRight,
  matDarkMode,
  matKeyboardDoubleArrowLeft,
  matKeyboardDoubleArrowRight,
  matLightMode,
} from "@quasar/extras/material-icons";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { alternarTema, empresa, guardado, guardar, tema } from "@/estado";
import { MENU, type ItemMenu } from "@/menu";

const CHAVE_FIXO = "mockcf.menu.fixo";

const props = defineProps<{ aberto: boolean }>();
const emit = defineEmits<{ "update:aberto": [boolean] }>();

const rota = useRoute();
const roteador = useRouter();
const fixo = ref(guardado(CHAVE_FIXO) === "sim");
const sobre = ref(false);
const comFoco = ref(false);
/** O dedo não passa por cima: no menu estreito, o primeiro toque num grupo é que abre. */
const tocado = ref(false);
const nav = ref<HTMLElement | null>(null);
const grupo = ref("");
const expandido = computed(() => fixo.value || sobre.value || comFoco.value || tocado.value || props.aberto);
const rotuloTema = computed(() => (tema.value === "escuro" ? "Tema claro" : "Tema escuro"));

/** A ficha de um contato também acende "Contatos"; os itens da mesma tela se separam pela guia. */
function aqui(i: ItemMenu): boolean {
  const alvo = roteador.resolve(i.para);
  const mesmaTela = rota.path === alvo.path || rota.path.startsWith(`${alvo.path}/`);
  const outroMaisExato = rota.query.guia === "Aparência" && alvo.path === "/parametros" && !alvo.query.guia;
  return mesmaTela && !outroMaisExato && (alvo.query.guia === undefined || alvo.query.guia === rota.query.guia);
}

// abre o grupo de onde a pessoa está; abrir um fecha o outro
watch(
  () => rota.fullPath,
  () => {
    const g = MENU.flatMap((s) => s.grupos).find((x) => x.filhos.some(aqui));
    if (g) grupo.value = g.id;
  },
  { immediate: true },
);

function alternar(id: string): void {
  if (!expandido.value) {
    tocado.value = true;
    grupo.value = id;
    return;
  }
  grupo.value = grupo.value === id ? "" : id;
}

function navegou(): void {
  tocado.value = false;
  emit("update:aberto", false);
}

function aoTocarFora(e: PointerEvent): void {
  if (!(e.target instanceof Node && nav.value?.contains(e.target))) tocado.value = false;
}

/** Esc fecha a gaveta esteja o foco onde estiver, e só ela: a tecla para aqui, e a tela de trás não sai do lugar. */
function aoTeclar(e: KeyboardEvent): void {
  if (e.key !== "Escape" || !props.aberto) return;
  e.preventDefault();
  e.stopPropagation();
  emit("update:aberto", false);
}

watch(
  () => props.aberto,
  async (aberto) => {
    if (!aberto) return;
    await nextTick();
    nav.value?.querySelector<HTMLElement>(".menu-lista .menu-item")?.focus();
  },
);

onMounted(() => {
  window.addEventListener("keydown", aoTeclar, { capture: true });
  document.addEventListener("pointerdown", aoTocarFora);
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", aoTeclar, { capture: true });
  document.removeEventListener("pointerdown", aoTocarFora);
});

/** Só o foco do teclado abre o menu: o do clique ficaria preso aberto depois de o mouse sair. */
function aoFocar(e: FocusEvent): void {
  comFoco.value = e.target instanceof Element && e.target.matches(":focus-visible");
}

function aoSair(e: FocusEvent): void {
  const nav = e.currentTarget as Element;
  if (!(e.relatedTarget instanceof Node && nav.contains(e.relatedTarget))) comFoco.value = false;
}

function alternarFixo(): void {
  fixo.value = !fixo.value;
  guardar(CHAVE_FIXO, fixo.value ? "sim" : "nao");
}
</script>

<style>
.menu-trilho {
  --estreito: 56px;
  --inteiro: 240px;
  position: relative;
  flex: none;
  width: var(--estreito);
  z-index: 40;
  transition: width 0.15s ease-out;
}
.menu-trilho.largo {
  width: var(--inteiro);
}
.menu {
  position: absolute;
  inset: 0 auto 0 0;
  width: var(--estreito);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: var(--fundo);
  border-right: 1px solid var(--borda);
  transition: width 0.15s ease-out;
}
.menu.largo {
  width: var(--inteiro);
}
.menu-marca {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 52px;
  padding: 0 8px;
  flex: none;
  border-bottom: 1px solid var(--borda);
  font-weight: 700;
}
.menu-selo {
  flex: none;
  width: 39px;
  height: 32px;
  display: grid;
  place-items: center;
  border-radius: 6px;
  background: var(--marca);
  color: var(--sobre-marca);
  font-size: 12px;
}
.menu-lista {
  flex: 1;
  overflow: hidden auto;
  padding-bottom: 8px;
  scrollbar-width: thin;
}
/* aberto mostra o nome da seção; estreito, o mesmo corte vira um traço */
.menu-rotulo {
  height: 15px;
  margin: 0 14px;
  overflow: hidden;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: transparent;
  white-space: nowrap;
}
.menu-secao + .menu-secao .menu-rotulo {
  border-top: 1px solid var(--borda);
  margin-top: 7px;
}
.menu.largo .menu-rotulo {
  height: 34px;
  padding-top: 14px;
  color: var(--texto-fraco);
  border-top: 0;
  margin-top: 0;
}
.menu-item {
  display: flex;
  align-items: center;
  width: calc(100% - 14px);
  height: 40px;
  margin: 2px 7px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--texto-fraco);
  font: inherit;
  text-align: left;
  text-decoration: none;
  cursor: pointer;
}
.menu-item:focus-visible,
.menu-filho:focus-visible {
  outline-offset: -2px;
}
.menu-item:hover,
.menu-filho:hover {
  background: var(--superficie-2);
  color: var(--texto);
}
.menu-item.ativo {
  background: var(--superficie-2);
  color: var(--texto);
  font-weight: 600;
  box-shadow: inset 2px 0 0 var(--marca);
}
.menu-item.ativo .menu-icone,
.menu-item.filho-ativo .menu-icone {
  color: var(--marca);
}
.menu-icone {
  flex: none;
  width: 41px;
  font-size: 20px;
}
.menu-texto {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  opacity: 0;
  transition: opacity 0.15s;
}
.menu.largo .menu-texto {
  opacity: 1;
}
.menu-seta {
  flex: none;
  margin-right: 10px;
  font-size: 18px;
  opacity: 0;
  transition: transform 0.15s;
}
.menu.largo .menu-seta {
  opacity: 0.8;
}
.menu-seta.virada {
  transform: rotate(90deg);
}
.menu-filhos {
  margin: 0 8px 4px 27px;
  border-left: 1px solid var(--borda);
}
.menu-filho {
  display: block;
  height: 34px;
  line-height: 34px;
  margin-left: -1px;
  padding: 0 8px 0 12px;
  border-left: 2px solid transparent;
  color: var(--texto-fraco);
  text-decoration: none;
  white-space: nowrap;
}
.menu-filho.ativo {
  background: var(--superficie-2);
  border-left-color: var(--marca);
  color: var(--texto);
  font-weight: 600;
}
.menu-pe {
  flex: none;
  border-top: 1px solid var(--borda);
  padding: 4px 0;
}
.menu-fundo {
  display: none;
}
@media (max-width: 700px) {
  .menu-trilho,
  .menu-trilho.largo {
    width: 0;
  }
  .menu,
  .menu.largo {
    position: fixed;
    width: var(--inteiro);
    visibility: hidden;
    transform: translateX(-100%);
    transition: transform 0.15s ease-out;
  }
  .menu.aberto {
    visibility: visible;
    transform: none;
  }
  .menu-pino {
    display: none;
  }
  .menu-fundo {
    display: block;
    position: fixed;
    inset: 0;
    z-index: 39;
    background: rgb(0 0 0 / 50%);
  }
}
</style>
