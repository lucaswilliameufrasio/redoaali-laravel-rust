use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE ops_alerts (
            kind text PRIMARY KEY,
            alerted_at timestamptz NOT NULL
        );
        ALTER TABLE dead_letter_receipts ADD COLUMN alerted_at timestamptz;
        ALTER TABLE notification_receipts ADD COLUMN alerted_at timestamptz;
        CREATE INDEX dead_letter_receipts_created_at_idx ON dead_letter_receipts (created_at);
        CREATE INDEX dead_letter_receipts_unalerted_idx ON dead_letter_receipts (stream_sequence)
            WHERE alerted_at IS NULL;
        CREATE INDEX notification_receipts_unalerted_idx ON notification_receipts (event_id)
            WHERE status = 'failed' AND alerted_at IS NULL;"
    )
    .unprepared()
    .await
    .map(|_| ())
}
