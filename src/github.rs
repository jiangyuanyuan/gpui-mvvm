use std::sync::OnceLock;

use reqwest_middleware::{ClientWithMiddleware, Result};
use serde::Deserialize;

use crate::network;

const API_HOST: &str = "api.github.com";
pub(super) const REPOSITORY: &str = "longbridge/gpui-kit";

#[derive(Deserialize)]
struct Repository {
    stargazers_count: u64,
}

fn client() -> Result<&'static ClientWithMiddleware> {
    static CLIENT: OnceLock<ClientWithMiddleware> = OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let client = network::build_client(API_HOST)?;
    Ok(CLIENT.get_or_init(|| client))
}

pub(super) async fn fetch_stars() -> Result<u64> {
    let url = format!("https://{API_HOST}/repos/{REPOSITORY}");
    read_stars(client()?.get(url)).await
}

async fn read_stars(request: reqwest_middleware::RequestBuilder) -> Result<u64> {
    let repo = request.send().await?.json::<Repository>().await?;
    Ok(repo.stargazers_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_compat::CompatExt;
    use futures_lite::future::block_on;

    fn read_response(status: u16, body: &str) -> Result<u64> {
        let (result, _) = network::tests::serve(&[status], body, |client, url| {
            block_on(read_stars(client.get(url)).compat())
        });
        result
    }

    #[test]
    fn reads_star_count_from_repository_json() {
        let body = r#"{"id":123,"stargazers_count":42}"#;
        assert_eq!(read_response(200, body).unwrap(), 42);
    }

    #[test]
    fn reports_http_errors_before_decoding_the_body() {
        let error = read_response(503, "Service Unavailable").unwrap_err();
        assert_eq!(
            error.status(),
            Some(reqwest::StatusCode::SERVICE_UNAVAILABLE)
        );
    }

    #[test]
    fn missing_count_is_not_treated_as_zero() {
        let error = read_response(200, "{}").unwrap_err();
        assert!(error.is_decode());
    }
}
