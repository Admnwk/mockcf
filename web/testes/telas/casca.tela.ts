import { expect, test } from "./mundo";

test.describe("tela que não abre", () => {
  test("programa fechado: avisa, e recarrega quando ele volta", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.pg.context().setOffline(true);
    await tela.pg.getByRole("link", { name: "Novo contato" }).click();
    await expect(tela.recado("sem resposta do programa")).toBeVisible();
    // sem programa, não troca esta página pela de erro do navegador
    await tela.botao("Tentar de novo").click();
    await tela.pg.waitForTimeout(300);
    await expect(tela.pg).toHaveURL(/\/contatos$/);
    await tela.pg.context().setOffline(false);
    await tela.botao("Tentar de novo").last().click();
    await expect(tela.pg).toHaveURL(/\/contatos\/novo$/);
    await expect(tela.campo("nome")).toBeVisible();
  });

  test("programa trocado por outra versão: oferece recarregar", async ({ tela }) => {
    await tela.ir("/contatos");
    await tela.pg.route("**/app/assets/*", (r) => r.fulfill({ status: 404 }));
    await tela.pg.locator("nav.menu").hover();
    await tela.pg.getByRole("link", { name: "Resumo" }).click();
    await expect(tela.recado("o programa mudou desde que a página foi carregada")).toBeVisible();
    await expect(tela.botao("Recarregar")).toBeVisible();
  });

  test("endereços que não existem dizem o que houve", async ({ tela }) => {
    for (const [rota, texto] of [
      ["/contatos/999999", "Registro não encontrado"],
      ["/contatos/0", "Registro não encontrado"],
      ["/contatos/abc", "Só ativos"],
      ["/nada/disto", "Só ativos"],
      ["/contatos?pagina=999", "41–45"],
      ["/contatos/1?q=ninguem", "fora do filtro"],
    ] as const) {
      await tela.ir(rota);
      await expect(tela.pg.locator("main"), rota).toContainText(texto);
    }
  });
});

test.describe("parâmetros", () => {
  test("o que outra aba mudou aparece ao entrar", async ({ tela, programa }) => {
    await tela.ir("/contatos");
    await programa.parametro("empresa_nome", "Nome Novo");
    await tela.pg.locator("nav.menu").hover();
    await tela.pg.getByRole("link", { name: "Parâmetros" }).or(tela.pg.getByRole("button", { name: "Sistema" })).first().click();
    if (!/parametros/.test(tela.pg.url())) await tela.pg.getByRole("link", { name: "Parâmetros" }).click();
    await expect(tela.pg.locator(".parametro input").first()).toHaveValue("Nome Novo");
    await expect(tela.pg).toHaveTitle("Nome Novo");
  });

  test("o que chega de fora não entra por baixo do digitado", async ({ tela, programa }) => {
    await tela.ir("/resumo");
    const leitura = await tela.segurar("GET", "**/api/v1/parametros");
    await tela.pg.locator("nav.menu").hover();
    await tela.pg.getByRole("button", { name: "Sistema" }).click();
    await tela.pg.getByRole("link", { name: "Parâmetros" }).click();
    const nome = tela.pg.locator(".parametro input").first();
    await nome.fill("Meu");
    await programa.parametro("empresa_nome", "De outro");
    leitura.soltar();
    await expect(tela.pg).toHaveTitle("De outro");
    await expect(nome).toHaveValue("Meu");
    // a versão que a pessoa viu é a antiga: o programa acusa o conflito, em vez de gravar por cima
    await tela.salvar.click();
    await expect(tela.faixa).toContainText("Alguém mudou os parâmetros antes de você");
    expect(await programa.parametro("empresa_nome")).toBe("De outro");
    await tela.botao("Ler de novo").click();
    await tela.botao("Descartar").click();
    await expect(nome).toHaveValue("De outro");
    await nome.fill("Agora sim");
    await tela.salvar.click();
    await expect(tela.recado("Salvo.")).toBeVisible();
    expect(await programa.parametro("empresa_nome")).toBe("Agora sim");
  });

  test("desfeita a mudança, vale o que chegou de fora", async ({ tela, programa }) => {
    await tela.ir("/resumo");
    const leitura = await tela.segurar("GET", "**/api/v1/parametros");
    await tela.pg.locator("nav.menu").hover();
    await tela.pg.getByRole("button", { name: "Sistema" }).click();
    await tela.pg.getByRole("link", { name: "Parâmetros" }).click();
    const nome = tela.pg.locator(".parametro input").first();
    await nome.fill("Meu");
    await programa.parametro("empresa_nome", "De outro");
    leitura.soltar();
    await expect(tela.pg).toHaveTitle("De outro");
    await nome.fill("Mock CF");
    await expect(nome).toHaveValue("De outro");
  });

  test("releitura que falha avisa que os valores podem ser velhos", async ({ tela, programa }) => {
    await tela.ir("/resumo");
    await programa.parametro("empresa_nome", "Nome Novo");
    await tela.pg.route("**/api/v1/parametros", (r) => r.abort());
    await tela.pg.locator("nav.menu").hover();
    await tela.pg.getByRole("button", { name: "Sistema" }).click();
    await tela.pg.getByRole("link", { name: "Parâmetros" }).click();
    await expect(tela.faixa).toContainText("podem não ser os valores de agora");
    await tela.pg.unroute("**/api/v1/parametros");
    await tela.botao("Tentar de novo").click();
    await expect(tela.pg.locator(".parametro input").first()).toHaveValue("Nome Novo");
    await expect(tela.faixa).toHaveCount(0);
  });

  test("Ctrl+S com uma pergunta aberta não abre o Salvar do navegador", async ({ tela }) => {
    await tela.ir("/parametros");
    await tela.pg.locator(".parametro input").first().fill("Mudei");
    await tela.pg.evaluate(() => {
      window.addEventListener("keydown", (e) => {
        if (e.key === "s") document.title = `tratado: ${e.defaultPrevented}`;
      });
    });
    await tela.pg.locator("nav.menu").hover();
    await tela.pg.getByRole("link", { name: "Resumo" }).click();
    await expect(tela.dialogo).toBeVisible();
    await tela.pg.keyboard.press("Control+s");
    await expect(tela.pg).toHaveTitle("tratado: true");
    await expect(tela.dialogo).toBeVisible();
  });

  test("nome de empresa longo demais não se corta calado", async ({ tela, programa }) => {
    await tela.ir("/parametros");
    const nome = tela.pg.locator(".parametro input").first();
    await nome.fill("");
    await tela.colar(nome, "x".repeat(80));
    await expect(tela.pg.locator(".parametro").first()).toContainText("até 60 letras, e aqui há 80");
    await tela.salvar.click();
    await expect(tela.faixa).toContainText("Valor inválido");
    expect(await programa.parametro("empresa_nome")).toBe("Mock CF");
  });
});

test.describe("menu", () => {
  test.describe("no toque, com a tela larga", () => {
    test.use({ viewport: { width: 1024, height: 768 }, hasTouch: true });

    test("o primeiro toque abre o grupo, e o toque fora fecha", async ({ tela }) => {
      await tela.ir("/contatos");
      const filhos = tela.pg.locator("#menu-cadastro");
      await tela.pg.locator("button[aria-controls=menu-cadastro]").tap();
      await expect(filhos).toBeVisible();
      await tela.pg.locator(".rodape").tap();
      await expect(filhos).toBeHidden();
      await tela.pg.locator("button[aria-controls=menu-sistema]").tap();
      await tela.pg.getByRole("link", { name: "Parâmetros" }).tap();
      await expect(tela.pg).toHaveURL(/\/parametros$/);
      await expect(tela.pg.locator("nav.menu")).not.toHaveClass(/largo/);
    });
  });

  test.describe("na tela estreita", () => {
    test.use({ viewport: { width: 390, height: 800 } });

    for (const onde of ["dentro", "fora"]) {
      test(`Esc com o foco ${onde} fecha a gaveta, e só ela`, async ({ tela }) => {
        await tela.ficha(1);
        await tela.botao("Abrir o menu").click();
        await expect(tela.pg.locator("nav.menu")).toHaveClass(/aberto/);
        await expect(tela.pg.locator(".menu-lista .menu-item").first()).toBeFocused();
        if (onde === "fora") await tela.pg.evaluate(() => (document.activeElement as HTMLElement).blur());
        await tela.pg.keyboard.press("Escape");
        await expect(tela.pg.locator("nav.menu")).not.toHaveClass(/aberto/);
        await expect(tela.pg).toHaveURL(/\/contatos\/1$/);
        await expect(tela.botao("Abrir o menu")).toBeFocused();
        // com a gaveta fechada, o Esc volta a ser da ficha
        await tela.pg.keyboard.press("Escape");
        await expect(tela.pg).toHaveURL(/\/contatos\?/);
      });
    }
  });
});

test("preferência guardada com lixo não impede a tela", async ({ tela }) => {
  await tela.pg.addInitScript(() => {
    localStorage.setItem("mockcf.tema", "{roxo");
    localStorage.setItem("mockcf.menu.fixo", "NaN");
  });
  await tela.ir("/contatos");
  await expect(tela.nomes).toHaveCount(20);
});

for (const [largura, altura] of [
  [320, 568],
  [360, 640],
  [640, 360],
  [1024, 600],
] as const) {
  test(`em ${largura}x${altura} nada fica para fora`, async ({ tela }) => {
    await tela.pg.setViewportSize({ width: largura, height: altura });
    for (const rota of ["/contatos", "/contatos/1", "/categorias", "/parametros", "/resumo"]) {
      await tela.ir(rota);
      const fora = await tela.pg.evaluate(() =>
        [...document.querySelectorAll("main button, main input, main a")]
          .filter((e) => !e.closest(".rolagem, .q-tabs, .so-leitor"))
          .map((e) => ({ e, r: e.getBoundingClientRect() }))
          .filter(({ r }) => r.width >= 2 && (r.right > innerWidth + 1 || r.left < -1))
          .map(({ e }) => e.getAttribute("aria-label") ?? e.textContent),
      );
      expect(fora, rota).toEqual([]);
    }
  });
}
