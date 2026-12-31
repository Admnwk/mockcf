import { Dialog, Notify, Quasar } from "quasar";
import icones from "quasar/icon-set/svg-material-icons";
import ptBR from "quasar/lang/pt-BR";
import { createApp } from "vue";
import "quasar/src/css/index.sass";
import "./css/temas.css";
import "./css/tela.css";
import App from "./App.vue";
import { textoDoErro } from "./api/cliente";
import { telaNaoAbriu } from "./componentes/telaQueNaoAbriu";
import { rotas } from "./rotas";

const app = createApp(App);
app.use(Quasar, {
  plugins: { Dialog, Notify },
  lang: ptBR,
  iconSet: icones,
  config: { notify: { position: "bottom-right", timeout: 3500 } },
});
// o que nenhuma tela tratou ainda aparece para a pessoa, em vez de sumir no console
app.config.errorHandler = (erro) => {
  console.error(erro);
  Notify.create({ type: "negative", message: textoDoErro(erro) });
};
rotas.onError((erro, para) => void telaNaoAbriu(erro, para));
app.use(rotas);
app.mount("#app");
