use laravel::prelude::*;

use crate::actions::operations;
use crate::config::services::{Nats, Operations};
use crate::services::jetstream::Broker;

pub async fn index(request: Request) -> laravel::Result<Response> {
    let expected = {
        let config = laravel::config();
        config.section::<Operations>().metrics_token.clone()
    };
    let Some(expected) = expected.filter(|token| !token.is_empty()) else {
        return Err(laravel::abort(404));
    };
    if !request.bearer_token().is_some_and(|token| same(token, &expected)) {
        return Err(laravel::abort(401));
    }

    let nats = laravel::config().section::<Nats>().clone();
    let queue = match Broker::connect(&nats).await {
        Ok(broker) => broker.queue_stats().await.ok(),
        Err(_) => None,
    };
    Ok(operations::metrics(queue)
        .await?
        .with_header("content-type", "text/plain; version=0.0.4; charset=utf-8"))
}

fn same(given: &str, expected: &str) -> bool {
    given.len() == expected.len()
        && given
            .bytes()
            .zip(expected.bytes())
            .fold(0, |diff, (a, b)| diff | (a ^ b))
            == 0
}
