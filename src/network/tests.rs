use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

use async_compat::CompatExt;
use futures_lite::future::block_on;
use reqwest::{Method, StatusCode};
use reqwest_middleware::{ClientWithMiddleware, RequestBuilder, Result};

use super::{transport, with_interceptors};

// 用回环地址走完整的 HTTP 链，避免替换传输层后漏测 reqwest 内部的重试。
pub(crate) fn serve<T: Send>(
    statuses: &[u16],
    body: &str,
    run: impl FnOnce(ClientWithMiddleware, String) -> T + Send,
) -> (T, Vec<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let client = transport("127.0.0.1").no_proxy().build().unwrap();
    let client = with_interceptors(client);

    thread::scope(|scope| {
        let task = scope.spawn(move || run(client, url));
        let mut requests = Vec::new();
        while !task.is_finished() {
            let mut stream = match listener.accept() {
                Ok((stream, _)) => stream,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }
                Err(error) => panic!("accept failed: {error}"),
            };
            // macOS 上新连接会继承监听器的非阻塞模式，读请求头前要恢复阻塞才能等待超时。
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut reader = BufReader::new(&stream);
            let mut headers = String::new();
            while !headers.ends_with("\r\n\r\n") {
                assert_ne!(reader.read_line(&mut headers).unwrap(), 0);
            }
            let status = StatusCode::from_u16(statuses[requests.len()]).unwrap();
            requests.push(headers.to_ascii_lowercase());
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
        (task.join().unwrap(), requests)
    })
}

fn send(request: RequestBuilder) -> Result<StatusCode> {
    block_on(request.send().compat()).map(|response| response.status())
}

#[test]
fn adds_default_headers_and_preserves_explicit_values() {
    let (_, requests) = serve(&[200, 200], "", |client, url| {
        send(client.get(&url)).unwrap();
        send(client.get(&url).header("Accept", "text/plain")).unwrap();
    });
    assert!(requests[0].contains("user-agent: gpui-mvvm/"));
    assert!(requests[0].contains("accept: application/json\r\n"));
    assert!(requests[1].contains("accept: text/plain\r\n"));
    assert!(!requests[1].contains("application/json"));
}

#[test]
fn retries_a_gateway_failure_once_and_returns_the_final_status() {
    let (result, requests) = serve(&[502, 200], "", |client, url| send(client.get(url)));
    assert_eq!(result.unwrap(), StatusCode::OK);
    assert_eq!(requests.len(), 2);

    let (result, requests) = serve(&[504, 504], "", |client, url| send(client.get(url)));
    assert_eq!(
        result.unwrap_err().status(),
        Some(StatusCode::GATEWAY_TIMEOUT)
    );
    assert_eq!(requests.len(), 2);
}

#[test]
fn does_not_retry_writes_authentication_errors_or_rate_limits() {
    for (method, status) in [(Method::POST, 502), (Method::GET, 401), (Method::GET, 429)] {
        let (result, requests) = serve(&[status], "", |client, url| {
            send(client.request(method, url))
        });
        assert_eq!(result.unwrap_err().status().unwrap().as_u16(), status);
        assert_eq!(requests.len(), 1);
    }
}
