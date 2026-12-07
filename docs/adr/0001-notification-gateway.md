# ADR 0001 — Gateway de notificações

- **Status:** aceito
- **Data:** 2026-12-07
- **Contexto:** backlog de notificação externa da reserva e do resumo semanal.

## Decisão

O RedoaAli fala apenas com o **Sabiá** (`POST /v1/messages`) para e-mail. O
Sabiá é o gateway que já mapeia Cloudflare Email, Resend, MillionSend e Amazon
SES para e-mail, e Twilio, Amazon SNS, Zenvia, SMSDev e SMSGo para SMS; o
provedor efetivo fica no painel do Sabiá.

O app mantém um port `Notifier` com dois drivers:

- `log` (padrão em desenvolvimento): registra template e chave de idempotência,
  nunca destinatário ou dados;
- `sabia`: envia e-mail transacional e usa `Idempotency-Key` derivada do evento
  de negócio.

O JetStream continua sendo o transporte e o mecanismo de retry. Não há uma
segunda fila de notificações em banco: `job_receipts` registra o resultado por
evento (`sent`, `logged` ou `failed`) e a chave de idempotência do Sabiá absorve
reenvios após falha transitória.

Alertas operacionais usam o mesmo gateway, com templates de texto para Discord
e Telegram (`REDOAALI_ALERT_CHANNEL`); ntfy não é necessário.

## Alternativas

- **Resend, SES, SendGrid ou MillionSend direto:** exigiriam um adapter e uma
  credencial por provedor, além de repetir retry e idempotência no app.
- **Cloudflare Email:** é um recurso de Workers; o RedoaAli é um binário Rust.
- **SMS direto:** Twilio/SNS/Zenvia/SMSDev/SMSGo só entram pelo Sabiá, e SMS
  exige consentimento registrado por destinatário. Fica fora deste ADR.

## Consequências

- Falha transitória (429, 5xx, conexão) não confirma a mensagem; o JetStream
  reentrega com backoff e a mesma chave impede duplicata.
- Falha permanente (401, 403, 404, 409, 422) grava `failed` com o erro e
  confirma a mensagem, porque reenviar não corrige configuração.
- A ativação depende do painel do Sabiá: perfil de e-mail verificado,
  aplicação, chave `sb_live_…` e templates publicados a partir de
  `sabia/templates.json`.
- SMS fica como evolução.
- **Atualização (2026-12-07):** o recibo passou a ser por destinatário
  (`notification_receipts`). Uma falha permanente afeta só aquele destinatário,
  e uma falha transitória reenvia só os pendentes. O comando
  `redoaali:notifications-retry` reenvia os que falharam depois que a
  configuração é corrigida.
