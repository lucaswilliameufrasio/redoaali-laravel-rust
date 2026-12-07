use laravel::console::{Console, command};

use crate::actions::digest;
use crate::config::services::Nats;
use crate::services::jetstream::Broker;

async fn connect() -> laravel::Result<Broker> {
    Broker::connect(laravel::config().section::<Nats>()).await
}

/// Create the RedoaAli streams and durable pull consumers.
#[command("redoaali:nats-setup")]
async fn setup() -> laravel::Result<()> {
    connect().await?.provision().await
}

/// Publish a bounded batch from the PostgreSQL outbox.
#[command("redoaali:relay")]
async fn relay(console: &mut Console) -> laravel::Result<()> {
    let report = connect().await?.relay().await?;
    console.info(format!(
        "Publicado: {}; duplicatas reconhecidas: {}.",
        report.published, report.duplicates
    ));
    Ok(())
}

/// Process a batch of jobs and exhausted-delivery advisories.
#[command("redoaali:work")]
async fn work(console: &mut Console) -> laravel::Result<()> {
    let handled = connect().await?.work().await?;
    console.info(format!("Notificações registradas: {handled}."));
    Ok(())
}

/// Enqueue the past seven days' digest once per calendar week.
#[command("redoaali:digest")]
async fn weekly_digest() -> laravel::Result<()> {
    digest::enqueue().await
}
