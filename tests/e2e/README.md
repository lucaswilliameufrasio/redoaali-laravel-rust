# Jornadas no navegador

Roteiro Playwright que percorre os três papéis contra uma instância real:

1. **Administrador:** ativa as contas, vê o painel, exporta reservas, edita e
   exclui um produto e desativa a instituição.
2. **Doador:** cadastra a organização, cria e edita endereço, publica uma
   oferta, confere a reserva e exporta o CSV.
3. **Beneficiário:** cadastra a organização, abre a oferta, ajusta a
   quantidade, confirma a reserva e consulta a retirada.

O roteiro exige um banco migrado e semeado, com um administrador ativo, e o
servidor rodando em `E2E_BASE_URL`.

```bash
# banco e broker
docker compose up -d --wait
laravel migrate --force

# administrador (a senha precisa ser a mesma de E2E_PASSWORD)
export REDOAALI_ADMIN_EMAIL=admin@journey.test
export REDOAALI_ADMIN_PASSWORD='...'
laravel db:seed --force

# servidor em outro terminal
laravel serve

# jornadas
npx playwright install chromium   # uma vez, se o navegador não estiver instalado
E2E_BASE_URL=http://127.0.0.1:8000 \
E2E_ADMIN_EMAIL=admin@journey.test \
E2E_PASSWORD='...' \
npm run e2e
```

Variáveis:

| Variável | Padrão | Uso |
| --- | --- | --- |
| `E2E_BASE_URL` | `http://127.0.0.1:8000` | URL da aplicação |
| `E2E_ADMIN_EMAIL` | `admin@journey.test` | conta administradora do seed |
| `E2E_PASSWORD` | obrigatória | senha das contas criadas e do administrador |
| `E2E_ARTIFACTS` | `storage/e2e` | pasta das capturas de tela |

## Acessibilidade

Durante as jornadas, cada tela passa pelo axe com as regras WCAG 2.2 AA
(`wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`, `wcag22aa`). O roteiro também
confere se há rolagem horizontal e, nas telas de formulário, percorre os
controles com Tab para ver se o anel de foco aparece. Qualquer achado faz o
roteiro falhar, e o relatório completo fica em `storage/e2e/a11y.json`.

## Regressão visual mobile

```bash
E2E_BASE_URL=http://127.0.0.1:8000 npm run e2e:visual
```

O script compara cinco telas públicas (início, sobre, login, cadastro e 404)
em 390 e 360 px com as imagens de `tests/e2e/visual/`. O Chromium roda na
imagem `mcr.microsoft.com/playwright` da mesma versão do `package.json`, e o
script local se conecta com `exposeNetwork`. Assim, o navegador alcança o app
no loopback sem expô-lo na rede, e as fontes renderizam igual em qualquer
máquina. Uma tela falha quando mais de 0,2% dos pixels mudam. As diferenças
ficam em `storage/e2e/visual/`. Para aceitar uma mudança intencional:

```bash
E2E_UPDATE_SNAPSHOTS=1 npm run e2e:visual
```

As capturas ficam fora do Git (`storage/e2e`). O roteiro não altera o
repositório legado e cria contas novas a cada execução, com e-mail e CNPJ
derivados do timestamp.
