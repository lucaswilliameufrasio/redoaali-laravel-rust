use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE notification_receipts (
            event_id uuid NOT NULL,
            idempotency_key text NOT NULL,
            template text NOT NULL,
            status text NOT NULL CHECK (status IN ('sent', 'logged', 'failed')),
            error text,
            delivery_id text,
            created_at timestamptz NOT NULL DEFAULT now(),
            PRIMARY KEY (event_id, idempotency_key)
        );
        CREATE INDEX notification_receipts_failed_idx
            ON notification_receipts (created_at) WHERE status = 'failed';"
    )
    .unprepared()
    .await
    .map(|_| ())
}
