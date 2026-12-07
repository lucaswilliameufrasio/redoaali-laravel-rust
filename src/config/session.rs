use laravel::config::session::{Driver, Session};
use laravel::config::{self, Env};

#[config::section]
fn session(env: &Env) -> Session {
    let mut session = Session::from_env(env);
    if session.driver == Driver::Cookie {
        session.driver = Driver::Database;
    }
    session
}
