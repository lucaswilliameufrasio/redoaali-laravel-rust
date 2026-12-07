use laravel::db::{self, seeder};

use crate::config::services::AdminSeed;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let config = laravel::config();
    let settings = config.section::<AdminSeed>();
    let (Some(email), Some(password)) = (&settings.email, &settings.password) else {
        return Err(laravel::Error::msg(
            "Defina REDOAALI_ADMIN_EMAIL e REDOAALI_ADMIN_PASSWORD para executar o seed.",
        ));
    };
    let email = email.trim().to_lowercase();
    if !email.contains('@') || !(12..=72).contains(&password.len()) {
        return Err(laravel::Error::msg("E-mail ou senha do seed inválidos."));
    }
    let password = laravel::hash::make(password).await?.into_string();
    db::query!(
        "INSERT INTO users (business_name, representative_name, email, password,
            permission_access, status, created_at, updated_at)
         VALUES ('Administração', 'Administração', {email}, {password}, 1, true, now(), now())
         ON CONFLICT (email) DO NOTHING"
    )
    .insert()
    .await?;
    let is_admin = db::query!("SELECT permission_access = 1 AND status FROM users WHERE email = {email}")
        .scalar::<bool>()
        .await?;
    if is_admin != Some(true) {
        return Err(laravel::Error::msg("O e-mail cadastrado pertence a outra conta."));
    }
    Ok(())
}
