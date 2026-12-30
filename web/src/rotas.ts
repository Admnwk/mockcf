import { createRouter, createWebHistory } from "vue-router";

const CADASTROS = "contatos|categorias";

export const rotas = createRouter({
  history: createWebHistory("/app/"),
  routes: [
    { path: "/", redirect: "/contatos" },
    {
      path: `/:cadastro(${CADASTROS})`,
      name: "lista",
      component: () => import("@/paginas/ListaPagina.vue"),
      props: true,
    },
    {
      path: `/:cadastro(${CADASTROS})/novo`,
      name: "novo",
      component: () => import("@/paginas/FichaPagina.vue"),
      props: (r) => ({ cadastro: r.params.cadastro, id: null }),
    },
    {
      path: `/:cadastro(${CADASTROS})/:id(\\d{1,15})`,
      name: "ficha",
      component: () => import("@/paginas/FichaPagina.vue"),
      props: (r) => ({ cadastro: r.params.cadastro, id: Number(r.params.id) }),
    },
    { path: "/parametros", name: "parametros", component: () => import("@/paginas/ParametrosPagina.vue") },
    { path: "/resumo", name: "resumo", component: () => import("@/paginas/ResumoPagina.vue") },
    { path: "/:resto(.*)*", redirect: "/contatos" },
  ],
});
