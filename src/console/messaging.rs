use laravel::console::{Console, command};

use crate::actions::{digest, operations};
use crate::config::services::{Nats, Notifications, Operations};
use crate::services::jetstream::{self, Broker};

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

/// Resend notifications that failed permanently, after fixing the configuration that rejected them.
#[command("redoaali:notifications-retry")]
async fn retry_notifications(console: &mut Console) -> laravel::Result<()> {
    let (settings, admin_email) = jetstream::delivery_settings()?;
    let retried = jetstream::retry_failed(&settings, admin_email.as_deref()).await?;
    console.info(format!("Eventos reprocessados: {retried}."));
    Ok(())
}

/// Enqueue the past seven days' digest once per calendar week.
#[command("redoaali:digest")]
async fn weekly_digest() -> laravel::Result<()> {
    digest::enqueue().await
}

/// Alert on new dead letters, permanent notification failures and a stalled outbox.
#[command("redoaali:monitor")]
async fn monitor(console: &mut Console) -> laravel::Result<()> {
    let settings = laravel::config().section::<Operations>().clone();
    let notifications = laravel::config().section::<Notifications>().clone();
    let raised = operations::monitor(&settings, &notifications).await?;
    console.info(format!("Alertas emitidos: {raised}."));
    Ok(())
}
