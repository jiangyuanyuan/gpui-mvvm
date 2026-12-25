mod interceptors;
mod request;

pub(crate) use request::{RequestState, load};

use std::time::Duration;

use interceptors::{CheckStatus, CommonHeaders};
use reqwest::{Client, Method, StatusCode, retry};
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware, Result};

pub(super) fn build_client(host: &'static str) -> Result<ClientWithMiddleware> {
    Ok(with_interceptors(transport(host).build()?))
}

fn transport(host: &'static str) -> reqwest::ClientBuilder {
    Client::builder()
        .timeout(Duration::from_secs(10))
        .retry(retry_policy(host))
}

fn with_interceptors(client: Client) -> ClientWithMiddleware {
    let builder = ClientBuilder::new(client).with(CommonHeaders);
    #[cfg(debug_assertions)]
    let builder = builder.with(interceptors::RequestLog);
    builder.with(CheckStatus).build()
}

fn retry_policy(host: &'static str) -> retry::Builder {
    retry::for_host(host)
        .max_retries_per_request(1)
        .classify_fn(move |exchange| {
            if exchange.uri().host() == Some(host)
                && exchange.method() == Method::GET
                && matches!(
                    exchange.status(),
                    Some(StatusCode::BAD_GATEWAY | StatusCode::GATEWAY_TIMEOUT)
                )
            {
                exchange.retryable()
            } else {
                exchange.success()
            }
        })
}

#[cfg(test)]
pub(super) mod tests;
