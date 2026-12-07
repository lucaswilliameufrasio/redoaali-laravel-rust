#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

set -a
# shellcheck disable=SC1091
. ./.env.prod
set +a

backup_dir=${BACKUP_DIR:-./backups}
mkdir -p "$backup_dir"
chmod 700 "$backup_dir"

stamp=$(date -u +%Y%m%dT%H%M%SZ)
file="$backup_dir/redoaali-$stamp.dump"

docker compose --env-file .env.prod -f compose.prod.yaml exec -T postgres \
	pg_dump -U "${POSTGRES_USER:-redoaali}" -d "${POSTGRES_DB:-redoaali}" -Fc > "$file"

printf 'backup: %s (%s bytes)\n' "$file" "$(wc -c < "$file")"
find "$backup_dir" -type f -name 'redoaali-*.dump' -mtime +14 -delete
