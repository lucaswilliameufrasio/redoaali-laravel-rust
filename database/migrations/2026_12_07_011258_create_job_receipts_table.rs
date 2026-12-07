use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE job_receipts (
            event_id uuid PRIMARY KEY,
            event_type text NOT NULL,
            payload jsonb NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now()
        );
        CREATE TABLE digest_weeks (
            week_start date PRIMARY KEY
        );
        CREATE TABLE dead_letter_receipts (
            stream_sequence bigint PRIMARY KEY,
            created_at timestamptz NOT NULL DEFAULT now()
        );"
    ).unprepared().await.map(|_| ())
}
