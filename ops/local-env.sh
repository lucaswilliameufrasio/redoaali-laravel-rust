#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

env_file=${ENV_FILE:-.env}
umask 077
touch "$env_file"
chmod 600 "$env_file"

get() {
	sed -n "s/^$1=//p" "$env_file" | head -n1
}

set_var() {
	local key=$1 value=$2
	if grep -q "^${key}=" "$env_file"; then
		sed -i "s|^${key}=.*|${key}=${value}|" "$env_file"
	else
		printf '%s=%s\n' "$key" "$value" >> "$env_file"
	fi
}

set_if_empty() {
	local key=$1 value=$2
	if [[ -z "$(get "$key")" ]]; then
		set_var "$key" "$value"
	fi
}

set_if_empty APP_NAME RedoaAli
set_if_empty APP_ENV local
set_if_empty APP_DEBUG true
set_if_empty APP_URL http://127.0.0.1:8000
set_if_empty SERVER_HOST 127.0.0.1
set_if_empty SERVER_PORT 8000
set_if_empty SESSION_DRIVER database
set_if_empty CACHE_STORE database
set_if_empty RUST_LOG info
set_if_empty REDOAALI_NOTIFY_DRIVER log
set_if_empty REDOAALI_ADMIN_EMAIL admin@redoaali.test

app_key=$(get APP_KEY)
if [[ -z "$app_key" || "$app_key" == *CHANGE_ME* ]]; then
	set_var APP_KEY "base64:$(openssl rand -base64 32)"
fi

postgres_password=$(get REDOAALI_POSTGRES_PASSWORD)
if [[ -z "$postgres_password" ]]; then
	postgres_password=$(openssl rand -hex 24)
	set_var REDOAALI_POSTGRES_PASSWORD "$postgres_password"
fi
set_if_empty REDOAALI_POSTGRES_PORT 5433
set_var DATABASE_URL "postgres://redoaali:${postgres_password}@127.0.0.1:$(get REDOAALI_POSTGRES_PORT)/redoaali"

set_if_empty REDOAALI_NATS_USER redoaali
set_if_empty REDOAALI_NATS_PORT 4222
set_if_empty REDOAALI_NATS_MONITOR_PORT 8222
nats_password=$(get REDOAALI_NATS_PASSWORD)
if [[ -z "$nats_password" ]]; then
	nats_password=$(openssl rand -hex 24)
	set_var REDOAALI_NATS_PASSWORD "$nats_password"
fi
set_var REDOAALI_NATS_URL "nats://127.0.0.1:$(get REDOAALI_NATS_PORT)"

set_if_empty REDOAALI_METRICS_TOKEN "$(openssl rand -hex 24)"

# Chaves antigas de alerta por ntfy não são mais lidas.
sed -i '/^REDOAALI_ALERT_URL=/d; /^REDOAALI_ALERT_TOKEN=/d' "$env_file"

admin_password=$(get REDOAALI_ADMIN_PASSWORD)
if [[ -z "$admin_password" ]]; then
	if [[ -t 0 ]]; then
		read -rsp 'Senha inicial do administrador (mín. 12): ' admin_password
		printf '\n'
	else
		admin_password=$(openssl rand -hex 12)
		printf 'Senha do administrador gerada em %s; leia com grep REDOAALI_ADMIN_PASSWORD.\n' "$env_file"
	fi
	set_var REDOAALI_ADMIN_PASSWORD "$admin_password"
fi
if [[ ${#admin_password} -lt 12 ]]; then
	printf 'A senha do administrador precisa ter ao menos 12 caracteres.\n' >&2
	exit 1
fi

chmod 600 "$env_file"
printf 'Variáveis gravadas em %s (modo 600). Valores existentes foram preservados.\n' "$env_file"
printf 'Senha do administrador: veja REDOAALI_ADMIN_PASSWORD em %s.\n' "$env_file"
