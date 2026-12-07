use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE job_receipts
            ADD COLUMN status text NOT NULL DEFAULT 'logged'
                CHECK (status IN ('sent', 'logged', 'failed')),
            ADD COLUMN error text,
            ADD COLUMN delivery_id text;"
    )
    .unprepared()
    .await
    .map(|_| ())
}
