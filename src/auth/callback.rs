use std::{io, time::Duration};

use oauth2::{AuthorizationCode, CsrfToken, RedirectUrl};
use reqwest::Url;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};

use super::SignInError;

const PATH: &str = "/oauth/callback";
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(300);
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(2);

pub(super) struct Callback {
    listener: TcpListener,
    host: String,
}

impl Callback {
    pub(super) async fn bind() -> io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let host = format!("localhost:{}", listener.local_addr()?.port());
        Ok(Self { listener, host })
    }

    pub(super) fn redirect(&self) -> RedirectUrl {
        RedirectUrl::new(format!("http://{}{PATH}", self.host))
            .expect("loopback redirect URI is valid")
    }

    pub(super) async fn wait(&self, state: &CsrfToken) -> Result<AuthorizationCode, SignInError> {
        timeout(CALLBACK_TIMEOUT, async {
            loop {
                let (stream, _) = self
                    .listener
                    .accept()
                    .await
                    .map_err(|_| SignInError::Loopback)?;
                if let Ok(Ok(Some(result))) =
                    timeout(CONNECTION_TIMEOUT, receive(stream, &self.host, state)).await
                {
                    return result;
                }
            }
        })
        .await
        .map_err(|_| SignInError::TimedOut)?
    }
}

async fn receive(
    mut stream: TcpStream,
    host: &str,
    state: &CsrfToken,
) -> io::Result<Option<Result<AuthorizationCode, SignInError>>> {
    let mut buffer = [0; 8192];
    let mut length = 0;
    let result = loop {
        if length == buffer.len() {
            break None;
        }
        let count = stream.read(&mut buffer[length..]).await?;
        if count == 0 {
            return Ok(None);
        }
        length += count;

        let mut headers = [httparse::EMPTY_HEADER; 64];
        let mut request = httparse::Request::new(&mut headers);
        match request.parse(&buffer[..length]) {
            Ok(httparse::Status::Partial) => continue,
            Ok(httparse::Status::Complete(_)) => break parse(&request, host, state),
            Err(_) => break None,
        }
    };

    let (status, message) = match &result {
        Some(Ok(_)) => ("200 OK", "Return to Kimoi to finish signing in."),
        Some(Err(_)) => ("200 OK", "Sign-in did not complete. Return to Kimoi."),
        None => (
            "400 Bad Request",
            "This request does not match the current sign-in.",
        ),
    };
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{message}",
        message.len()
    );
    // A browser closing after sending the callback does not invalidate the code.
    let _ = stream.write_all(reply.as_bytes()).await;
    Ok(result)
}

fn parse(
    request: &httparse::Request<'_, '_>,
    host: &str,
    expected_state: &CsrfToken,
) -> Option<Result<AuthorizationCode, SignInError>> {
    let mut hosts = request
        .headers
        .iter()
        .filter(|h| h.name.eq_ignore_ascii_case("host"));
    if request.method != Some("GET")
        || hosts.next()?.value != host.as_bytes()
        || hosts.next().is_some()
    {
        return None;
    }

    let target = request.path?;
    let (path, _) = target.split_once('?')?;
    if path != PATH {
        return None;
    }
    let url = Url::parse(&format!("http://{host}{target}")).ok()?;
    if url.fragment().is_some() {
        return None;
    }
    let (mut state, mut code, mut error, mut description) = (None, None, None, None);
    for (name, value) in url.query_pairs() {
        let slot = match name.as_ref() {
            "state" => &mut state,
            "code" => &mut code,
            "error" => &mut error,
            "error_description" => &mut description,
            _ => continue,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    if state?.as_ref() != expected_state.secret() {
        return None;
    }
    match (code, error) {
        (Some(code), None) if !code.is_empty() => {
            Some(Ok(AuthorizationCode::new(code.into_owned())))
        }
        (None, Some(error)) => Some(Err(SignInError::from_provider(
            &error,
            description.as_deref(),
        ))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn callback(host: &str, path: &str) -> Option<Result<AuthorizationCode, SignInError>> {
        let wire = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n");
        let mut headers = [httparse::EMPTY_HEADER; 4];
        let mut request = httparse::Request::new(&mut headers);
        assert!(request.parse(wire.as_bytes()).unwrap().is_complete());
        parse(
            &request,
            "localhost:43101",
            &CsrfToken::new("expected".into()),
        )
    }

    #[test]
    fn accepts_the_matching_callback_and_decodes_the_code() {
        let code = callback(
            "localhost:43101",
            "/oauth/callback?state=expected&code=one%2Btime",
        )
        .unwrap()
        .unwrap();
        assert_eq!(code.secret(), "one+time");
    }

    #[test]
    fn ignores_callbacks_for_another_attempt_or_origin() {
        for target in [
            "/oauth/callback?state=other&code=one",
            "/oauth/callback?state=expected&state=other&code=one",
            "/oauth/callback?state=expected&code=one&error=access_denied",
            "/wrong?state=expected&code=one",
        ] {
            assert!(callback("localhost:43101", target).is_none());
        }
        assert!(callback("example.org", "/oauth/callback?state=expected&code=one").is_none());
    }

    #[test]
    fn preserves_provider_error_code_without_exposing_its_message() {
        let error = callback(
            "localhost:43101",
            "/oauth/callback?state=expected&error=access_denied&error_description=AADSTS53003%3A+blocked",
        )
        .unwrap()
        .unwrap_err();
        assert!(matches!(error, SignInError::Rejected(Some(53003))));
    }

    #[test]
    #[ignore = "requires permission to bind a local TCP socket"]
    fn loopback_listener_keeps_waiting_after_an_unrelated_request() {
        crate::auth::RUNTIME.block_on(async {
            let listener = Callback::bind().await.unwrap();
            let address = listener.listener.local_addr().unwrap();
            let host = listener.host.clone();
            let browser = tokio::spawn(async move {
                for (state, status) in [("unrelated", "400"), ("expected", "200")] {
                    let mut stream = TcpStream::connect(address).await.unwrap();
                    let request = format!(
                        "GET {PATH}?state={state}&code=example HTTP/1.1\r\nHost: {host}\r\n\r\n"
                    );
                    stream.write_all(request.as_bytes()).await.unwrap();
                    let mut response = String::new();
                    stream.read_to_string(&mut response).await.unwrap();
                    assert!(response.starts_with(&format!("HTTP/1.1 {status} ")));
                }
            });
            let state = CsrfToken::new("expected".into());
            let code = timeout(Duration::from_secs(3), listener.wait(&state))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(code.secret(), "example");
            browser.await.unwrap();
        });
    }
}
