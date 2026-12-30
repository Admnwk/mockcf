import { fileURLToPath } from "node:url";
import { quasar, transformAssetUrls } from "@quasar/vite-plugin";
import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite";

// O build vai para `dist` e o servidor o embute em `/app`. Em desenvolvimento, `pnpm dev` atende em 9641 e manda `/api`
// para um servidor aberto com `--sem-janela` na porta 8641.
export default defineConfig({
  base: "/app/",
  plugins: [vue({ template: { transformAssetUrls } }), quasar()],
  resolve: { alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) } },
  server: {
    host: "127.0.0.1",
    port: 9641,
    // sem o `origin` do Vite, que o servidor recusaria como outra origem
    proxy: {
      "/api": {
        target: "http://127.0.0.1:8641",
        changeOrigin: true,
        configure: (p) => p.on("proxyReq", (pedido) => pedido.removeHeader("origin")),
      },
    },
  },
  build: { outDir: "dist", emptyOutDir: true, assetsInlineLimit: 0 },
});
