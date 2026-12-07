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

As capturas ficam fora do Git (`storage/e2e`). O roteiro não altera o
repositório legado e cria contas novas a cada execução, com e-mail e CNPJ
derivados do timestamp.
