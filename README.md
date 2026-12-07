# RedoaAli

[![CI](https://github.com/lucaswilliameufrasio/redoaali-laravel-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/lucaswilliameufrasio/redoaali-laravel-rust/actions/workflows/ci.yml)

**Rede de doação de alimentos.** O RedoaAli liga mercados, atacados e feiras
que têm alimento sobrando a instituições e ONGs que podem recebê-lo. Ele cobre
o caminho inteiro, do cadastro da oferta até a retirada no balcão.

![Tela inicial do RedoaAli](docs/screenshots/home.png)

## O nome

**RedoaAli** junta três sílabas: **Re**de de **Doa**ção de **Ali**mentos. O
rodapé de todas as telas repete a frase por extenso: "rede de doação de
alimentos em Santarém, Pará".

## O problema

Banca de feira e gôndola de mercado descartam todo dia alimento que ainda
serve: a fruta madura demais para vender, o lote perto do vencimento, a sobra
do fim da feira. Do outro lado da cidade, cozinhas comunitárias, abrigos e
ONGs precisam desse alimento e não ficam sabendo que ele existe.

A doação costuma emperrar em três pontos:

- **Ninguém sabe o que está disponível.** A oferta circula de boca em boca e
  chega tarde.
- **A retirada tem hora.** Alimento perecível precisa ser buscado numa janela
  curta, no endereço certo.
- **Duas instituições disputam o mesmo lote.** Sem reserva, quem chega por
  último encontra a banca vazia.

## Como o RedoaAli resolve

| Quem | O que faz |
| --- | --- |
| **Doador** (mercado, atacado, feira) | Cadastra endereços de retirada e publica o alimento, a quantidade, a janela de horário e as instruções. Vê quem reservou, com contato, e exporta as reservas em CSV. |
| **Beneficiário** (instituição, ONG) | Vê só as ofertas ainda dentro da janela, monta o carrinho, confirma a reserva e consulta local, horário e instruções de retirada. |
| **Administração** | Confere e ativa cada organização antes do primeiro acesso, acompanha o painel e audita as mudanças. Pode desativar uma conta, e a sessão perde o acesso na hora. |

A reserva é atômica: o estoque e a janela são conferidos dentro da mesma
transação, então duas instituições nunca levam a mesma última unidade. Cada
reserva avisa por e-mail o doador e a instituição.

### Por dentro

| Catálogo de ofertas (beneficiário) | Painel da administração |
| --- | --- |
| ![Catálogo de ofertas](docs/screenshots/catalogo.png) | ![Painel da administração com a entrega de avisos](docs/screenshots/admin.png) |

<p align="center">
  <img src="docs/screenshots/home-mobile.png" alt="Tela inicial no celular" width="280">
</p>

A interface segue a direção "banca de feira": etiqueta de preço, papel kraft e
cartaz condensado. Tokens e regras estão em
[docs/design-system.md](docs/design-system.md).

## Origem

O RedoaAli nasceu em 2018, na disciplina de Programação Web, como um app em
Laravel 5.7 com Vue 2
([repositório original](https://github.com/lucaswilliameufrasio/redoaali/tree/402e3951f2c8fe624204fd686fac5b312eda484c)).
Esta versão o refaz do zero em **[Laravel for Rust](https://github.com/laravel/rust)**
e mantém o comportamento original. A ela se somam reserva com controle de
estoque, janela de retirada, auditoria, exportação CSV e avisos por e-mail.

## Stack

- **Laravel for Rust 0.2** (crate `laravel-rust`), um framework full-stack em Rust
- **PostgreSQL 18** para dados, outbox e trilha de auditoria somente de inclusão
- **NATS JetStream** para jobs duráveis, deduplicação e dead letter
- **Inertia + Svelte 5 + TypeScript**, com build pelo Vite
- **[Sabiá](https://sabiah.lucaswilliameufrasio.com)**, o gateway de e-mail ([ADR 0001](docs/adr/0001-notification-gateway.md))

```text
reserva ──► outbox (mesma transação) ──► relay ──► JetStream ──► worker ──► Sabiá
                                                        │                   │
                                                  dead letter      recibo por destinatário
                                                        └──────► monitor ──► alerta (Sabiá: Discord/Telegram)
```

## Rodando localmente

Requer Rust 1.99+, Node.js 26, Docker Compose e, para os comandos curtos, a
Laravel CLI 0.5.x. Sem a CLI, troque `laravel <comando>` por
`cargo run -- <comando>`.

O script grava as variáveis em `.env` com permissão 600 e preserva valores
existentes. Ele pergunta a senha inicial do administrador:

```bash
./ops/local-env.sh
```

`docker compose` e `laravel` leem o `.env`; não é preciso exportar nada no
shell. Se o script rodar sem terminal, ele gera a senha do administrador e
avisa para lê-la em `.env`. O `REDOAALI_METRICS_TOKEN` também é gerado.

Reutilize a mesma chave e as mesmas senhas entre reinícios. Depois:

```bash
docker compose up -d --wait
npm ci
npm run build
laravel migrate --force
laravel db:seed --force
laravel redoaali:nats-setup
laravel serve
```

Abra `http://127.0.0.1:8000` e entre com o administrador. As contas de doador e
de beneficiário nascem inativas, e o administrador as ativa em **Gerenciar
usuários**. Depois de mudar a interface, rode `npm run build` de novo.

Se uma porta estiver ocupada, ajuste `REDOAALI_POSTGRES_PORT`,
`REDOAALI_NATS_PORT` ou `REDOAALI_NATS_MONITOR_PORT` e a URL correspondente.

### Tarefas em segundo plano

Em outro terminal, com o mesmo ambiente, rode `laravel schedule:work`. Ele
executa:

| Comando | Frequência | Função |
| --- | --- | --- |
| `redoaali:relay` | 10 s | Publica o outbox no JetStream com `Nats-Msg-Id`. |
| `redoaali:work` | 10 s | Consome os jobs, envia os avisos e trata dead letters. |
| `redoaali:monitor` | 1 min | Alerta sobre dead letters, avisos recusados e outbox parado. |
| `redoaali:digest` | 1 h | Enfileira o resumo semanal da administração (uma vez por semana). |

Os horários seguem `America/Santarem`.

## Produção

O [runbook de deploy](ops/deploy.md) traz Dockerfile, Compose com Postgres,
NATS, app, worker e Caddy, backup e rollback. Os segredos ficam em `.env.prod`
(ignorado pelo Git); `.env.prod.example` lista as variáveis.

## Avisos por e-mail

O driver padrão é `log`: ele registra o template e a chave de idempotência, mas
nunca o destinatário. Para enviar de verdade, use `REDOAALI_NOTIFY_DRIVER=sabia`,
`REDOAALI_SABIA_API_KEY` e, se precisar, `REDOAALI_SABIA_URL`.

- Cada reserva gera um aviso para cada doador envolvido e um para a
  instituição. **Cada destinatário tem o próprio recibo** em
  `notification_receipts`, e `job_receipts` guarda o resumo do evento.
- Falha transitória (429, 5xx, conexão) deixa a mensagem sem confirmação. O
  JetStream reentrega, e só os destinatários ainda pendentes recebem, com a
  mesma `Idempotency-Key`.
- Falha permanente (401, 403, 404, 409, 422) marca só aquele destinatário como
  `failed`, e os outros recebem normalmente. Depois de corrigir a
  configuração, reenvie apenas os que falharam:

  ```bash
  laravel redoaali:notifications-retry
  ```

Ativação no Sabiá (fora do repositório):

1. criar o perfil de e-mail com o domínio remetente verificado;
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

SMS não está habilitado: ele exige consentimento registrado de cada destinatário.

## Operação e observabilidade

**Métricas.** Com `REDOAALI_METRICS_TOKEN` definido, `GET /api/metrics`
responde no formato Prometheus para quem enviar `Authorization: Bearer <token>`.
Sem o token, a rota responde 404. Em produção o domínio público responde 404
em `/api/metrics`; o Caddy expõe o endpoint apenas em `127.0.0.1:9090`. Não
publique essa porta: para um Prometheus externo use VPN/SSH tunnel e mantenha o
token. Localmente o servidor escuta em loopback e o endpoint usa o token do
`.env`.

| Métrica | Tipo | O que mede |
| --- | --- | --- |
| `redoaali_outbox_pending` | gauge | Eventos ainda não publicados |
| `redoaali_outbox_oldest_pending_seconds` | gauge | Idade do evento pendente mais antigo |
| `redoaali_notifications_total{status}` | counter | Recibos por destinatário: `sent`, `logged`, `failed` |
| `redoaali_dead_letters_total` | counter | Jobs que esgotaram as entregas |
| `redoaali_jetstream_up` | gauge | Se o JetStream respondeu nesta coleta |
| `redoaali_jobs_pending`, `_ack_pending`, `_redelivered` | gauge | Estado do consumidor de jobs |
| `redoaali_dead_letter_advisories_pending` | gauge | Avisos de dead letter na fila |

**Alertas.** O `redoaali:monitor` publica pelo Sabiá em **Discord** ou
**Telegram**, conforme `REDOAALI_ALERT_CHANNEL`, usando o template
`redoaali.ops-alert`. Configure o destino da aplicação (webhook do Discord ou
bot/chat do Telegram) no painel do Sabiá. Ele alerta:

- uma vez por dead letter nova;
- uma vez por aviso recusado de forma permanente;
- quando o outbox fica parado por mais de 5 minutos, repetindo no máximo a
  cada 30 minutos.

Sem `REDOAALI_ALERT_CHANNEL`, o alerta vai só para o log, com nível `error`.
Se o envio falhar, o alerta continua pendente para a próxima execução.

**Painel.** A tela de administração mostra os eventos na fila, os avisos
recusados e os jobs esgotados das últimas 24 horas.

## Qualidade

Rode contra PostgreSQL e NATS **dedicados a testes**, com as variáveis de
conexão acima. O usuário do PostgreSQL precisa poder criar bancos.

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run check
npm run build
```

Os testes cobrem papéis, isolamento por dono, validação, expiração, estoque,
reserva idempotente, disputa simultânea pela última unidade, trilha de
auditoria, JetStream (deduplicação e dead letter), recibos por destinatário,
métricas e alertas.

Os testes no navegador exigem o app rodando com o banco semeado (detalhes em
[tests/e2e/README.md](tests/e2e/README.md)):

- `npm run e2e` percorre as jornadas dos três papéis. Em cada tela ele roda o
  **axe com as regras WCAG 2.2 AA**, confere se há rolagem horizontal e, nos
  formulários, percorre os campos com Tab para conferir se o foco fica visível.
  O relatório sai em `storage/e2e/a11y.json`.
- `npm run e2e:visual` compara cinco telas públicas em **390 px e 360 px** com
  as imagens de referência em `tests/e2e/visual/`. O navegador roda na imagem
  Docker do Playwright fixada no `package.json`, então a renderização é a mesma
  em qualquer máquina. Para aceitar uma mudança intencional, rode com
  `E2E_UPDATE_SNAPSHOTS=1`.

O [workflow de CI](.github/workflows/ci.yml) repete o gate em push e pull
request. A validação local continua sendo a evidência amarrada ao SHA.

## Licença

MIT. Veja [LICENSE.md](LICENSE.md).
