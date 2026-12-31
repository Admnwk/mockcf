<template>
  <div class="pagina estreita">
    <h1 class="so-leitor">Resumo</h1>
    <Aviso v-if="falha" :texto="falha">
      <q-btn flat dense label="Tentar de novo" @click="ler" />
    </Aviso>
    <div v-if="resumo" class="numeros">
      <router-link v-for="n in numeros" :key="n.rotulo" class="cartao numero-cartao" :to="n.para">
        <span class="fraco">{{ n.rotulo }}</span>
        <b>{{ n.valor }}</b>
      </router-link>
    </div>
    <div class="cartao q-pa-md">
      <h2 class="titulo q-mb-sm">Teclado</h2>
      <table class="atalhos">
        <tbody>
          <tr v-for="[tecla, faz] in ATALHOS" :key="tecla">
            <th scope="row"><span class="tecla">{{ tecla }}</span></th>
            <td>{{ faz }}</td>
          </tr>
        </tbody>
      </table>
      <p v-if="saude" class="fraco q-mt-md q-mb-none">
        {{ saude.implementacao }} {{ saude.versao }} · conexão
        {{ saude.troca_de_chaves ? `cifrada, troca de chaves ${saude.troca_de_chaves}` : "local, sem cifra" }}
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { pedir, textoDoErro, type Resumo, type Saude } from "@/api/cliente";
import Aviso from "@/componentes/Aviso.vue";

const ATALHOS = [
  ["/", "Na lista: vai para a busca"],
  ["↑ ↓ Home End", "Na lista: escolhe a linha"],
  ["letra", "Na lista: vai para o nome que começa com ela"],
  ["Enter", "Na lista: abre a ficha"],
  ["Insert", "Na lista: ficha nova"],
  ["Delete", "Na lista: exclui, com confirmação"],
  ["Page Up / Page Down", "Na lista, muda de página; na ficha, vai ao anterior ou ao próximo"],
  ["Ctrl+S", "Salva a ficha ou os parâmetros"],
  ["Esc", "Na ficha: volta para a lista"],
  ["Ctrl+K", "Nos parâmetros: acha uma opção"],
] as const;

const resumo = ref<Resumo | null>(null);
const saude = ref<Saude | null>(null);
const falha = ref("");
const numeros = computed(() =>
  resumo.value
    ? [
        { rotulo: "Contatos", valor: resumo.value.contatos, para: "/contatos" },
        { rotulo: "Contatos ativos", valor: resumo.value.ativos, para: "/contatos?so_ativos=true" },
        { rotulo: "Categorias", valor: resumo.value.categorias, para: "/categorias" },
        { rotulo: "Última cópia do banco", valor: resumo.value.ultima_copia?.split("-").reverse().join("/") ?? "Nenhuma", para: "/parametros" },
      ]
    : [],
);

async function ler(): Promise<void> {
  falha.value = "";
  try {
    [resumo.value, saude.value] = await Promise.all([pedir<Resumo>("GET", "/resumo"), pedir<Saude>("GET", "/saude")]);
  } catch (e) {
    falha.value = textoDoErro(e);
  }
}
onMounted(ler);
</script>

<style>
.numeros {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
  gap: 12px;
  margin-bottom: 14px;
}
.numero-cartao {
  display: flex;
  flex-direction: column;
  padding: 14px 16px;
  color: var(--texto);
  text-decoration: none;
}
.numero-cartao:hover {
  border-color: var(--acento-texto);
}
.numero-cartao b {
  font-size: 26px;
  line-height: 1.3;
}
.atalhos th {
  padding: 4px 16px 4px 0;
  text-align: left;
  font-weight: 400;
  white-space: nowrap;
}
</style>
