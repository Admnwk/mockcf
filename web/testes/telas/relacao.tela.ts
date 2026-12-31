import { expect, test } from "./mundo";

test("escrever o nome inteiro e sair escolhe a categoria", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  await tela.campo("categoria_id").fill("fornecedor");
  await tela.pg.locator(".q-menu", { hasText: "Fornecedor" }).waitFor();
  await tela.pg.keyboard.press("Tab");
  await expect(tela.campo("categoria_id")).toHaveValue("Fornecedor");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
});

test("Ctrl+S com o nome ainda no combo grava o que a tela mostra", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  await tela.campo("categoria_id").fill("Fornecedor");
  await tela.pg.locator(".q-menu", { hasText: "Fornecedor" }).waitFor();
  await tela.pg.keyboard.press("Control+s");
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
});

test("texto que não é nenhuma volta ao que estava escolhido", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const antes = await tela.campo("categoria_id").inputValue();
  await tela.campo("categoria_id").fill("Forn");
  await tela.pg.locator(".q-menu", { hasText: "Fornecedor" }).waitFor();
  await tela.pg.keyboard.press("Tab");
  await expect(tela.campo("categoria_id")).toHaveValue(antes);
  await expect(tela.recado('não achei "Forn"')).toBeVisible();
  await expect(tela.salvar).toBeDisabled();
  await tela.pg.keyboard.press("Control+s");
  await expect(tela.recado("Ainda não salvei")).toBeVisible();
  // apagar o nome inteiro é tirar a categoria
  await tela.campo("categoria_id").fill("");
  await tela.pg.keyboard.press("Tab");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_id: null });
});

test("sair antes de as opções chegarem ainda acha a escrita", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const opcoes = await tela.segurar("GET", "**/api/v1/categorias?**");
  await tela.campo("categoria_id").click();
  await tela.campo("categoria_id").fill("fornecedor");
  await tela.pg.keyboard.press("Control+s");
  await tela.pg.waitForTimeout(200);
  expect((await programa.ler(c.id)).rev).toBe(c.rev);
  opcoes.soltar();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
  await expect(tela.campo("categoria_id")).toHaveValue("Fornecedor");
});

for (const como of ["Ctrl+S", "clique em Salvar"]) {
  test(`${como} com um nome que não existe no combo não salva calado`, async ({ tela, programa }) => {
    const c = await programa.contato("Zz Combo", { categoria_id: 1 });
    await tela.ficha(c.id);
    const salvar = (): Promise<void> => (como === "Ctrl+S" ? tela.pg.keyboard.press("Control+s") : tela.salvar.click());
    await tela.campo("bairro").fill("Centro");
    await tela.campo("categoria_id").fill("Zz Ninguém");
    await tela.pg.locator(".q-menu", { hasText: "Nada com esse nome." }).waitFor();
    await salvar();
    await expect(tela.recado("Ainda não salvei")).toBeVisible();
    expect((await programa.ler(c.id)).rev).toBe(c.rev);
    // avisada, a pessoa salva assim mesmo
    await salvar();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect(await programa.ler(c.id)).toMatchObject({ bairro: "Centro", categoria_id: 1 });
  });
}

test("o nome escrito e ainda sem resposta conta como alteração", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const opcoes = await tela.segurar("GET", "**/api/v1/categorias?**");
  await tela.campo("categoria_id").fill("Fornecedor");
  await tela.campo("bairro").focus();
  await tela.pg.keyboard.press("Escape");
  await expect(tela.dialogo).toContainText("Descartar as alterações?");
  await tela.dialogo.getByRole("button", { name: "Cancelar" }).click();
  await expect(tela.dialogo).toHaveCount(0);
  // e o botão de salvar funciona, à espera da resposta
  await tela.salvar.click();
  opcoes.soltar();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
});

test("a resposta atrasada não passa por cima do que a pessoa fez depois", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const opcoes = await tela.segurar("GET", "**/api/v1/categorias?**");
  await tela.campo("categoria_id").fill("Fornecedor");
  await tela.campo("bairro").focus();
  await tela.pg.locator('[data-campo="categoria_id"]').getByRole("button", { name: "Limpar" }).or(tela.pg.locator('[data-campo="categoria_id"] .q-field__focusable-action')).first().click();
  opcoes.soltar();
  await tela.pg.waitForTimeout(300);
  await expect(tela.campo("categoria_id")).toHaveValue("");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_id: null });
});

test("voltar ao campo não perde o nome escrito antes", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const opcoes = await tela.segurar("GET", "**/api/v1/categorias?**");
  await tela.campo("categoria_id").fill("Fornecedor");
  await tela.campo("bairro").focus();
  await tela.campo("categoria_id").focus();
  await tela.pg.keyboard.press("Control+s");
  opcoes.soltar();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor" });
});

test("acha o nome igual mesmo entre mais de cinquenta, e com espaço sobrando", async ({ tela, programa }) => {
  for (let i = 10; i < 62; i++) await programa.certo("POST", "/categorias", { nome: `Aa ${i} Zz Igual`, cor: "ok", ativa: true });
  await programa.certo("POST", "/categorias", { nome: "Zz Igual", cor: "ok", ativa: true });
  await tela.ficha(1);
  await tela.campo("categoria_id").fill("Zz  Igual ");
  await tela.pg.locator(".q-menu", { hasText: "Mostrando 50 de 53" }).waitFor();
  await tela.pg.keyboard.press("Tab");
  await expect(tela.campo("categoria_id")).toHaveValue("Zz Igual");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(1)).toMatchObject({ categoria_nome: "Zz Igual" });
});

test("clicar numa opção escolhe a clicada, e não a escrita", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await programa.certo("POST", "/categorias", { nome: "Fornecedor Dois", cor: "ok", ativa: true });
  await tela.ficha(c.id);
  await tela.campo("categoria_id").fill("Fornecedor");
  await tela.pg.locator(".q-menu .q-item", { hasText: "Fornecedor Dois" }).click();
  await expect(tela.campo("categoria_id")).toHaveValue("Fornecedor Dois");
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  expect(await programa.ler(c.id)).toMatchObject({ categoria_nome: "Fornecedor Dois" });
});

test("trocar e voltar à mesma categoria não é alteração", async ({ tela, programa }) => {
  const c = await programa.contato("Zz Combo", { categoria_id: 1 });
  await tela.ficha(c.id);
  const antes = await tela.campo("categoria_id").inputValue();
  const opcao = (nome: string) => tela.pg.locator(".q-menu .q-item", { hasText: nome });
  await tela.campo("categoria_id").click();
  await opcao("Fornecedor").click();
  await expect(tela.salvar).toBeEnabled();
  await tela.salvar.click();
  await expect(tela.recado("Salvo.")).toBeVisible();
  await expect(tela.salvar).toBeDisabled();
  await tela.campo("categoria_id").click();
  await opcao(antes).click();
  await expect(tela.salvar).toBeEnabled();
  await tela.campo("categoria_id").click();
  await opcao("Fornecedor").click();
  await expect(tela.salvar).toBeDisabled();
  // escrever pela metade, fechar a lista com Esc e sair também não
  await tela.campo("categoria_id").fill("Cli");
  await opcao("Cliente").waitFor();
  await tela.pg.keyboard.press("Escape");
  await tela.campo("bairro").focus();
  await expect(tela.campo("categoria_id")).toHaveValue("Fornecedor");
  await expect(tela.salvar).toBeDisabled();
});

test("categoria nova pelo combo, com a resposta perdida, é uma só", async ({ tela, programa }) => {
  await tela.ficha("novo");
  await tela.perderResposta("POST", "**/api/v1/categorias");
  await tela.campo("categoria_id").fill("Zz Pelo Combo");
  await tela.pg.getByText('+ Criar "Zz Pelo Combo"').click();
  await tela.botao("Criar").click();
  await expect(tela.dialogo).toContainText("Sem resposta do programa");
  await tela.botao("Criar").click();
  await expect(tela.dialogo).toHaveCount(0);
  await expect(tela.campo("categoria_id")).toHaveValue("Zz Pelo Combo");
  expect(await programa.achar("zz pelo combo", "categorias")).toHaveLength(1);
});

test("a categoria desativada continua no filtro, e sai da ficha", async ({ tela, programa }) => {
  const [parceiro] = await programa.achar("parceiro", "categorias");
  const { id, nome, cor, rev } = parceiro!;
  await programa.certo("PUT", `/categorias/${id}`, { nome, cor, ativa: false, rev });
  await tela.ir("/contatos");
  await tela.pg.locator(".filtro input").fill("Parceiro");
  const opcao = tela.pg.locator(".q-menu .q-item", { hasText: "Parceiro" });
  await expect(opcao).toContainText("desativada");
  await opcao.click();
  await expect(tela.pg).toHaveURL(new RegExp(`categoria_id=${id}`));
  await expect(tela.nomes.first()).toBeVisible();
  await tela.ficha("novo");
  await tela.campo("categoria_id").fill("Parceiro");
  await expect(tela.pg.locator(".q-menu")).toContainText("Nada com esse nome.");
});
