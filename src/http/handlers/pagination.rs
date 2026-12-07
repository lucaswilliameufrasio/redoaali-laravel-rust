use serde::Serialize;

#[laravel::query]
pub struct Filters {
    pub before: Option<i64>,
    pub q: Option<String>,
}

impl Filters {
    pub fn cursor(&self) -> i64 {
        self.before.unwrap_or(i64::MAX)
    }

    pub fn search(&self) -> String {
        self.q.as_deref().unwrap_or_default().trim().chars().take(160).collect()
    }
}

#[derive(Serialize)]
pub struct Listing<T> {
    pub rows: Vec<T>,
    pub next: Option<i64>,
}

impl<T> Listing<T> {
    pub fn new(mut rows: Vec<T>, id: impl Fn(&T) -> i64) -> Self {
        let next = if rows.len() > 20 {
            rows.truncate(20);
            rows.last().map(id)
        } else {
            None
        };
        Self { rows, next }
    }
}
