<template>
  <span class="etiqueta" :class="`cor-${cor}`"><slot /></span>
</template>

<script setup lang="ts">
import type { Cor } from "@/api/cliente";

defineProps<{ cor: Cor }>();
</script>

<style>
.etiqueta {
  display: inline-block;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  vertical-align: middle;
  padding: 1px 10px;
  border: 1px solid currentcolor;
  border-radius: 999px;
  font-size: 12px;
}
.cor-acento {
  color: var(--acento-texto);
  background: var(--acento-fundo);
}
.cor-marca {
  color: var(--marca-texto);
  background: var(--marca-fundo);
}
.cor-ok {
  color: var(--ok-texto);
  background: var(--ok-fundo);
}
.cor-alerta {
  color: var(--alerta-texto);
  background: var(--alerta-fundo);
}
.cor-ruim {
  color: var(--ruim-texto);
  background: var(--ruim-fundo);
}
</style>
