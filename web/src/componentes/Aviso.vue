<template>
  <div ref="faixa" class="aviso" role="alert">
    {{ texto }}
    <slot />
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref, watch } from "vue";

const props = defineProps<{ texto: string }>();
const faixa = ref<HTMLElement | null>(null);

/** Com a tela rolada, a faixa nasceria fora da vista e o botão pareceria não ter feito nada. */
function mostrar(): void {
  faixa.value?.scrollIntoView({ block: "nearest" });
}
onMounted(mostrar);
watch(() => props.texto, mostrar, { flush: "post" });
</script>
