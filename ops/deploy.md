# Deploy em VPS

Este runbook leva o RedoaAli de um VPS limpo a uma instância HTTPS, com
Postgres, NATS JetStream, servidor, worker e Caddy. O código de aplicação é o
commit em que este runbook foi escrito; confirme `git rev-parse HEAD` e valide
o gate antes de implantar.

## 1. Pré-requisitos

- VPS Linux com Docker Engine e Compose v2.
- DNS: registro `A`/`AAAA` de `DOMAIN` apontando para o VPS.
- Portas 80 e 443 liberadas. Não exponha 5432, 4222, 8222 ou 9090.
- 2 vCPU e 2 GB de RAM como mínimo confortável; 4 GB se o build for feito no
  próprio VPS.

## 2. Configuração

```bash
git clone git@github.com:lucaswilliameufrasio/redoaali-laravel-rust.git
cd redoaali-laravel-rust
cp .env.prod.example .env.prod
chmod 600 .env.prod
```

Preencha `.env.prod`:

- `DOMAIN` e `APP_URL` com o mesmo domínio HTTPS;
- `APP_KEY` com `printf 'base64:%s\n' "$(openssl rand -base64 32)"`;
- `POSTGRES_PASSWORD` e `REDOAALI_NATS_PASSWORD` com `openssl rand -hex 24`;
- `REDOAALI_ADMIN_EMAIL` e uma senha forte em `REDOAALI_ADMIN_PASSWORD`;
- `REDOAALI_METRICS_TOKEN` com `openssl rand -hex 24` (sem ele, `/api/metrics`
  responde 404);
- `REDOAALI_ALERT_CHANNEL` (`discord` ou `telegram`) e o destino da aplicação
  no Sabiá; vazio significa alertas apenas no log;
- `REDOAALI_SABIA_API_KEY` com a chave `sb_live_…` da aplicação no Sabiá.

No painel do Sabiá, antes do primeiro envio:

1. perfil de e-mail com domínio remetente verificado (Cloudflare Email,
   Resend, MillionSend ou SES);
2. aplicação e chave `sb_live_…`;
3. templates publicados a partir de `sabia/templates.json`:

```bash
jq '. + {confirmations: []}' sabia/templates.json > /tmp/sabia-apply.json
curl --fail-with-body -X POST "$SABIA_BASE_URL/v1/template-deployments/apply" \
  -H "Authorization: Bearer $SABIA_TEMPLATE_DEPLOY_KEY" \
  -H "Content-Type: application/json" \
  --data-binary @/tmp/sabia-apply.json
rm /tmp/sabia-apply.json
```

## 3. Primeiro deploy

```bash
docker compose --env-file .env.prod -f compose.prod.yaml build
docker compose --env-file .env.prod -f compose.prod.yaml up -d postgres nats
docker compose --env-file .env.prod -f compose.prod.yaml run --rm migrate
docker compose --env-file .env.prod -f compose.prod.yaml run --rm app ./redoaali-laravel-rust db:seed --force
docker compose --env-file .env.prod -f compose.prod.yaml run --rm app ./redoaali-laravel-rust redoaali:nats-setup
docker compose --env-file .env.prod -f compose.prod.yaml up -d app worker caddy
```

O `seed` cria o administrador e é idempotente. O `nats-setup` cria os streams
e consumidores duráveis; pode ser repetido.

## 4. Verificação

```bash
docker compose --env-file .env.prod -f compose.prod.yaml ps
curl -fsS "https://$DOMAIN/up"
set -a; . ./.env.prod; set +a
test "$(curl -s -o /dev/null -w '%{http_code}' "https://$DOMAIN/api/metrics")" = 404
curl -fsS -H "Authorization: Bearer $REDOAALI_METRICS_TOKEN" "http://127.0.0.1:9090/api/metrics" | head
docker compose --env-file .env.prod -f compose.prod.yaml logs --tail=50 app worker
```

O endpoint de métricas não fica no domínio público: o Caddy responde 404 e
expõe apenas `127.0.0.1:9090` no host. Não libere essa porta no firewall.

No navegador: entre como administrador, cadastre doador e beneficiário,
ative as duas contas, publique uma oferta, reserve e confirme a retirada.
Depois:

- `worker` deve registrar `Notification processed status="sent"`;
- o Sabiá deve mostrar as entregas;
- o fake não existe em produção: sem chave/domínio válidos o recibo fica
  `failed` e o log aponta o `error_code`.

## 5. Atualização

Valide o commit localmente antes (fmt, clippy, testes, e2e) e então:

```bash
git pull --ff-only
docker compose --env-file .env.prod -f compose.prod.yaml build
docker compose --env-file .env.prod -f compose.prod.yaml run --rm migrate
docker compose --env-file .env.prod -f compose.prod.yaml up -d app worker caddy
```

Migrations são forward-only. Para rollback de aplicação, suba a imagem
anterior com `TAG=<anterior>`; rollback de schema exige restaurar o backup.

## 6. Backup e restauração

```bash
./ops/backup.sh
```

O dump é `pg_dump -Fc` em `backups/`, com retenção de 14 dias. Guarde uma
cópia fora do VPS. O NATS é transporte, não fonte de verdade: o outbox no
Postgres permite republicar eventos não publicados; não é necessário backup
do volume do NATS.

Ensaio de restauração (destrutivo, faça em um banco descartável):

```bash
docker compose --env-file .env.prod -f compose.prod.yaml exec -T postgres \
  createdb -U "$POSTGRES_USER" restauracao
docker compose --env-file .env.prod -f compose.prod.yaml exec -T postgres \
  pg_restore -U "$POSTGRES_USER" -d restauracao --clean --if-exists < backups/redoaali-....dump
```

Confira contagens em `users`, `reservas`, `produtos_reserva` e `job_receipts`
antes de autorizar qualquer troca.

## 7. Operação

- Logs: `docker compose --env-file .env.prod -f compose.prod.yaml logs -f app worker`.
- Saúde: `/up` responde 200; `docker compose ps` mostra `app` e `postgres`
  saudáveis.
- Fila parada: verifique `outbox` com `published_at IS NULL`, logs do worker e
  `job_receipts.status = 'failed'`.
- Alertas: o `redoaali:monitor` roda a cada minuto pelo `schedule:work` e
  publica pelo Sabiá no canal de `REDOAALI_ALERT_CHANNEL`; sem canal, só
  registra no log.
- Template ausente: `404 TEMPLATE_NOT_FOUND` no Sabiá significa que o apply não
  rodou ou a chave/locale está errada.
- Chave inválida: `401`/`403` no Sabiá viram `failed` com o `error_code`; corrija
  a chave e reprocesse apagando o recibo do evento, se necessário.

## 8. Limites conhecidos

- Nó único: sem HA de Postgres, NATS ou app. O runbook cobre backup, não
  failover automático.
- SMS não está habilitado: exige consentimento registrado e perfil SMS no Sabiá.
- O resumo semanal depende de `REDOAALI_ADMIN_EMAIL`; o worker enfileira uma vez
  por semana.
- O workflow de CI (`.github/workflows/ci.yml`) roda o gate em push e pull
  request; ele não substitui a validação local do commit que será implantado.
