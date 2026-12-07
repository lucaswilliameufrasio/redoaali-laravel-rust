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

#[derive(Clone, Section)]
pub struct Nats {
    #[env("REDOAALI_NATS_URL", default = "nats://127.0.0.1:4222")]
    pub url: String,
    #[env("REDOAALI_NATS_USER")]
    pub user: Option<String>,
    #[env("REDOAALI_NATS_PASSWORD")]
    pub password: Option<String>,
}

#[derive(Clone, Section)]
pub struct Notifications {
    #[env("REDOAALI_NOTIFY_DRIVER", default = "log")]
    pub driver: String,
    #[env("REDOAALI_SABIA_URL", default = "https://sabiah.lucaswilliameufrasio.com")]
    pub url: String,
    #[env("REDOAALI_SABIA_API_KEY")]
    pub api_key: Option<String>,
}

#[derive(Clone, Section)]
pub struct Operations {
    #[env("REDOAALI_METRICS_TOKEN")]
    pub metrics_token: Option<String>,
    #[env("REDOAALI_ALERT_URL")]
    pub alert_url: Option<String>,
    #[env("REDOAALI_ALERT_TOKEN")]
    pub alert_token: Option<String>,
}
