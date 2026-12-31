# Segurança

## Como relatar uma vulnerabilidade

Use o relato privado do GitHub: aba **Security**, botão **Report a vulnerability**. Não abra uma issue pública. Diga o
que acontece, como reproduzir e qual o efeito, sem anexar senha nem dado de pessoa de verdade. Vale o código mais recente
do ramo principal.

## O que o programa protege

* Atende só em `127.0.0.1`. Não há opção para abrir na rede.
* Recusa o pedido cujo endereço não é o dele (contra DNS rebinding) e o que vem de outro site (`Origin` e
  `Sec-Fetch-Site`): uma página aberta no mesmo navegador não lê nem altera o cadastro.
* A tela roda com uma política de conteúdo (CSP) que só aceita arquivo do próprio programa. Nada vem de CDN.
* O erro interno mostra à pessoa um número; o detalhe fica no registro do servidor.
* Com `--https`, só aceita TLS 1.3 com X25519MLKEM768, e a janela confia só no certificado que o programa acabou de criar.

* O aplicativo de celular não pede permissão de rede, e o banco fica fora da cópia do Android para a nuvem e da
  troca de aparelho.

## O que ele não protege

* **Não há login.** Quem usa o mesmo computador, ou qualquer programa que rode nele, alcança a API.
* O banco **não é cifrado** no disco.

É uma bancada para comparar tecnologias. Não ponha dado de gente de verdade nele.
