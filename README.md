# RedoaAli

O RedoaAli conecta mercados, atacados e feiras que doam alimentos a instituições
que podem recebê-los. O aplicativo usa Laravel for Rust 0.2.0, PostgreSQL,
Inertia e Svelte 5. A referência de comportamento é
[o RedoaAli original no commit `402e395`](https://github.com/lucaswilliameufrasio/redoaali/tree/402e3951f2c8fe624204fd686fac5b312eda484c).

## Interface

A direção visual, os tokens e as regras de componentes estão em
[docs/design-system.md](docs/design-system.md).

## Desenvolvimento local

Requer Rust 1.99+, Node.js 26, Docker Compose e, para os comandos curtos,
Laravel CLI 0.5.x. O scaffold foi criado com `laravel new redoaali-laravel-rust --rust`
no diretório pai, pois a CLI 0.5.1 rejeitou `laravel new . --rust`.

Em Bash, gere ou carregue as variáveis da sua instalação de desenvolvimento:

```bash
export APP_URL=http://127.0.0.1:8000
export APP_KEY="base64:$(openssl rand -base64 32)"
export REDOAALI_POSTGRES_PASSWORD="$(openssl rand -hex 24)"
export DATABASE_URL="postgres://redoaali:${REDOAALI_POSTGRES_PASSWORD}@127.0.0.1:5433/redoaali"
export REDOAALI_NATS_USER=redoaali
export REDOAALI_NATS_PASSWORD="$(openssl rand -hex 24)"
export REDOAALI_NATS_URL=nats://127.0.0.1:4222
export REDOAALI_ADMIN_EMAIL=admin@redoaali.test
read -rs -p 'Senha inicial do administrador (mín. 12 caracteres): ' REDOAALI_ADMIN_PASSWORD
export REDOAALI_ADMIN_PASSWORD
export REDOAALI_NOTIFY_DRIVER=log
# Para envio real, troque por sabia e configure a chave:
# export REDOAALI_SABIA_URL=https://sabiah.lucaswilliameufrasio.com
# export REDOAALI_SABIA_API_KEY=sb_live_...
```

Reutilize a mesma chave de aplicativo e senhas do Compose entre reinícios. A
migração cria os três níveis de acesso; o seed cria o administrador sem
substituir sua senha quando executado novamente. As contas autônomas nascem
inativas e só entram depois que o administrador as ativa.

```bash
docker compose up -d --wait
npm ci
npm run build
laravel migrate --force
laravel db:seed --force
laravel redoaali:nats-setup
laravel serve
```

Abra `http://127.0.0.1:8000`. Use `cargo run -- <comando>` se preferir executar
sem a CLI. Para aplicar alterações da interface, reconstrua os assets e
reinicie o servidor. O Compose também expõe o monitor NATS em `127.0.0.1:8222`.
Se alguma porta estiver em uso, ajuste `REDOAALI_POSTGRES_PORT`,
`REDOAALI_NATS_PORT` ou `REDOAALI_NATS_MONITOR_PORT` e a URL correspondente.

Em outro terminal, com o mesmo ambiente, execute `laravel schedule:work` para
rodar o relay e o worker a cada dez segundos. Para executar manualmente:

```bash
laravel redoaali:digest
laravel redoaali:relay
laravel redoaali:work
```

O digest cobre a semana anterior em Santarém e é enfileirado uma vez por semana.
Os horários das ofertas também usam `America/Santarem`. O catálogo expira as
ofertas automaticamente; a confirmação revalida a janela e o estoque dentro
da transação. O histórico de retirada mantém a descrição, o local e a janela
combinados na hora da reserva, inclusive após uma edição ou exclusão do produto.

### Eventos e jobs

- `redoaali.reservation.created` e `redoaali.jobs.admin-digest` vão para o
  stream `REDOAALI_JOBS`. O consumidor pull confirma a mensagem depois de
  gravar o recibo de notificação em `job_receipts`. O driver é de log; não
  envia e-mail externo.
- `redoaali.product.updated`, `redoaali.audit.*` e `redoaali.jobs.dead-letter`
  vão para `REDOAALI_EVENTS`. `audit_log` guarda ator, ação e antes/depois.
- O relay publica com `Nats-Msg-Id` e só preenche `published_at` após o
  reconhecimento do broker. O JetStream deduplica por 24 horas; a chave
  primária do recibo impede outra notificação mesmo fora dessa janela.
- Depois de cinco entregas sem confirmação, o worker processa o aviso
  durável do JetStream e grava um evento de dead letter no outbox. A próxima
  execução do relay publica o evento.

### Notificações

O driver padrão é `log`. Para enviar de verdade, configure
`REDOAALI_NOTIFY_DRIVER=sabia`, `REDOAALI_SABIA_API_KEY` e, se necessário,
`REDOAALI_SABIA_URL`. O worker envia e-mail ao doador e à instituição em cada
reserva e o resumo semanal para `REDOAALI_ADMIN_EMAIL`.

`job_receipts.status` registra `logged`, `sent` ou `failed`; falhas transitórias
(429, 5xx, conexão) não confirmam a mensagem e o JetStream reentrega com a mesma
`Idempotency-Key`, então o Sabiá não duplica. Falhas permanentes (401, 403, 404,
409, 422) viram `failed` com o erro e são confirmadas para não repetir um erro
de configuração.

Ativação no Sabiá (fora do repositório):

1. criar o perfil de e-mail com o domínio remetente verificado (Cloudflare,
   Resend, MillionSend ou SES);
2. criar a aplicação e a chave `sb_live_…`;
3. publicar os templates de `sabia/templates.json` com a chave de deploy:

   ```bash
   jq '. + {confirmations: []}' sabia/templates.json > /tmp/sabia-templates-apply.json
   curl --fail-with-body -X POST "$SABIA_BASE_URL/v1/template-deployments/apply" \
     -H "Authorization: Bearer $SABIA_TEMPLATE_DEPLOY_KEY" \
     -H "Content-Type: application/json" \
     --data-binary @/tmp/sabia-templates-apply.json
   rm /tmp/sabia-templates-apply.json
   ```

   `SABIA_BASE_URL` é a URL do Sabiá (a mesma de
   `REDOAALI_SABIA_URL`). Se quiser restringir os templates a uma aplicação,
   troque `"application_id": null` pelo UUID dela antes do apply.

SMS não está habilitado: exige consentimento registrado por destinatário.

## Validação local

Execute contra PostgreSQL e JetStream **dedicados a testes**, usando as mesmas
variáveis de conexão acima. O usuário PostgreSQL precisa de permissão para
criar bancos: o teste de concorrência usa conexões reais e um banco descartável.
A suíte provisiona os streams no broker isolado.

```bash
npm ci
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run check
npm run build
```

Os testes cobrem papéis, isolamento por dono, validação, expiração, estoque,
repetição idempotente, disputa simultânea pela última unidade, trilha de
auditoria, deduplicação e dead letter no JetStream.

### Roteiro de aceite no navegador

Executado com Chromium e dados fictícios contra o servidor local:

1. **Administrador:** entrou pelo seed, ativou as duas contas que haviam sido
   bloqueadas no login, consultou o painel, editou e excluiu um produto e
   desativou a instituição. A sessão da instituição recebeu HTTP 403 no
   acesso seguinte.
2. **Doador:** cadastrou a organização, entrou após a ativação, criou e
   editou um endereço, publicou três unidades com instruções e viu o
   contato da instituição após ela reservar duas unidades.
3. **Beneficiário:** cadastrou a instituição, entrou após a ativação, abriu
   a oferta, adicionou ao carrinho, ajustou a quantidade para duas
   unidades, confirmou e abriu a reserva com instruções e horário de retirada.

Um POST sem token retornou HTTP 419 no servidor local.

**Backlog:** um canal externo para notificações, se aprovado.
