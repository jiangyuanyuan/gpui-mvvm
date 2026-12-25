use async_trait::async_trait;
use http::{
    Extensions,
    header::{ACCEPT, HeaderValue, USER_AGENT},
};
use reqwest::{Request, Response};
use reqwest_middleware::{Middleware, Next, Result};

const USER_AGENT_VALUE: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));

pub(super) struct CommonHeaders;

#[async_trait]
impl Middleware for CommonHeaders {
    async fn handle(
        &self,
        mut request: Request,
        extensions: &mut Extensions,
        next: Next<'_>,
    ) -> Result<Response> {
        let headers = request.headers_mut();
        headers
            .entry(USER_AGENT)
            .or_insert(HeaderValue::from_static(USER_AGENT_VALUE));
        headers
            .entry(ACCEPT)
            .or_insert(HeaderValue::from_static("application/json"));
        next.run(request, extensions).await
    }
}

pub(super) struct CheckStatus;

#[async_trait]
impl Middleware for CheckStatus {
    async fn handle(
        &self,
        request: Request,
        extensions: &mut Extensions,
        next: Next<'_>,
    ) -> Result<Response> {
        let response = next.run(request, extensions).await?;
        Ok(response.error_for_status()?)
    }
}

#[cfg(debug_assertions)]
pub(super) struct RequestLog;

#[cfg(debug_assertions)]
#[async_trait]
impl Middleware for RequestLog {
    async fn handle(
        &self,
        request: Request,
        extensions: &mut Extensions,
        next: Next<'_>,
    ) -> Result<Response> {
        let method = request.method().clone();
        let start = std::time::Instant::now();
        let result = next.run(request, extensions).await;
        // URL、请求头和响应体都可能包含敏感信息，日志只记录方法、结果和耗时。
        let outcome = match &result {
            Ok(response) => response.status().to_string(),
            Err(error) if error.is_timeout() => "timeout".into(),
            Err(error) => error
                .status()
                .map_or_else(|| "failed".into(), |s| s.to_string()),
        };
        eprintln!(
            "[http] {method} {outcome} {} ms",
            start.elapsed().as_millis()
        );
        result
    }
}
