use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct AdminSeed {
    #[env("REDOAALI_ADMIN_EMAIL")]
    pub email: Option<String>,
    #[env("REDOAALI_ADMIN_PASSWORD")]
    pub password: Option<String>,
}
