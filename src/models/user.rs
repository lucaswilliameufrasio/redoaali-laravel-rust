use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

pub const ADMIN: i16 = 1;
pub const DONOR: i16 = 2;
pub const BENEFICIARY: i16 = 3;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub business_name: String,
    pub representative_name: String,
    pub cnpj: Option<String>,
    pub permission_access: i16,
    pub status: bool,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn allow(&self, role: i16) -> laravel::Result<()> {
        if self.status && self.permission_access == role {
            return Ok(());
        }
        Err(laravel::abort(403))
    }

    pub fn landing(&self) -> &'static str {
        match self.permission_access {
            ADMIN => "/admin",
            DONOR => "/produtos",
            BENEFICIARY => "/produtosdisponiveis",
            _ => "/",
        }
    }
}
