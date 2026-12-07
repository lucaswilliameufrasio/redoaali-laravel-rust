use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("Welcome", props! {})
}

pub async fn about() -> Page {
    inertia::render("About", props! {})
}
