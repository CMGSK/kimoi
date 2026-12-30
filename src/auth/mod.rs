//! Native Microsoft Entra sign-in for work or school accounts.

mod callback;

use std::{
    env, fmt,
    sync::LazyLock,
    time::{Duration, Instant},
};

use oauth2::{
    AuthUrl, ClientId, CsrfToken, PkceCodeChallenge, Scope, TokenResponse, TokenUrl,
    basic::{BasicClient, BasicTokenResponse},
};
use serde::Deserialize;
use tokio::{runtime::Runtime, sync::Mutex};

use self::callback::Callback;

const AUTHORITY: &str = "https://login.microsoftonline.com";
const GRAPH: &str = "https://graph.microsoft.com";

pub static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("failed to start Kimoi's service runtime")
});

pub struct AuthConfig {
    client_id: ClientId,
    tenant: String,
}

impl AuthConfig {
    pub fn from_environment() -> Result<Self, SignInError> {
        let client_id = env::var("KIMOI_ENTRA_CLIENT_ID")
            .ok()
            .or_else(|| option_env!("KIMOI_ENTRA_CLIENT_ID").map(str::to_owned))
            .ok_or(SignInError::AppRegistrationRequired)?;
        let tenant = env::var("KIMOI_ENTRA_TENANT")
            .ok()
            .or_else(|| option_env!("KIMOI_ENTRA_TENANT").map(str::to_owned))
            .unwrap_or_else(|| "organizations".into());

        let client_id = client_id.trim();
        let tenant = tenant.trim();
        if !is_guid(client_id)
            || !("organizations" == tenant
                || is_guid(tenant)
                || (tenant.contains('.')
                    && tenant.split('.').all(|label| {
                        !label.is_empty()
                            && label
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    })))
        {
            return Err(SignInError::InvalidConfiguration);
        }
        Ok(Self {
            client_id: ClientId::new(client_id.to_owned()),
            tenant: tenant.to_owned(),
        })
    }

    fn client(
        &self,
    ) -> BasicClient<
        oauth2::EndpointSet,
        oauth2::EndpointNotSet,
        oauth2::EndpointNotSet,
        oauth2::EndpointNotSet,
        oauth2::EndpointSet,
    > {
        let base = format!("{AUTHORITY}/{}/oauth2/v2.0", self.tenant);
        BasicClient::new(self.client_id.clone())
            .set_auth_type(oauth2::AuthType::RequestBody)
            .set_auth_uri(AuthUrl::new(format!("{base}/authorize")).expect("validated authority"))
            .set_token_uri(TokenUrl::new(format!("{base}/token")).expect("validated authority"))
    }

    pub async fn sign_in(self) -> Result<Session, SignInError> {
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| SignInError::Network)?;
        let callback = Callback::bind().await.map_err(|_| SignInError::Loopback)?;
        let client = self.client().set_redirect_uri(callback.redirect());
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let (url, state) = client
            .authorize_url(CsrfToken::new_random)
            .set_pkce_challenge(challenge)
            .add_scope(Scope::new("https://graph.microsoft.com/User.Read".into()))
            .add_scope(Scope::new("offline_access".into()))
            .add_extra_param("response_mode", "query")
            .add_extra_param("prompt", "select_account")
            .url();
        let browser_url = url.to_string();
        tokio::task::spawn_blocking(move || open::that_detached(browser_url))
            .await
            .map_err(|_| SignInError::Browser)?
            .map_err(|_| SignInError::Browser)?;
        let code = callback.wait(&state).await?;
        drop(callback);
        let token = client
            .exchange_code(code)
            .set_pkce_verifier(verifier)
            .request_async(&http)
            .await
            .map_err(|error| match error {
                oauth2::RequestTokenError::ServerResponse(response) => SignInError::from_provider(
                    &response.error().to_string(),
                    response.error_description().map(String::as_str),
                ),
                _ => SignInError::Network,
            })?;

        let response = http
            .get(format!("{GRAPH}/v1.0/me"))
            .query(&[("$select", "id,displayName,userPrincipalName")])
            .bearer_auth(token.access_token().secret())
            .send()
            .await
            .map_err(|_| SignInError::Network)?;
        let profile: Profile = response
            .error_for_status()
            .map_err(|_| SignInError::Profile)?
            .json()
            .await
            .map_err(|_| SignInError::Profile)?;
        if profile.id.is_empty() || profile.user_principal_name.is_empty() {
            return Err(SignInError::Profile);
        }
        Ok(Session {
            profile,
            config: self,
            http,
            tokens: Mutex::new(Tokens::new(token)),
        })
    }
}

fn is_guid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub user_principal_name: String,
}

/// Session secrets live in memory. Give an adapter only the session for its own account.
pub struct Session {
    pub profile: Profile,
    config: AuthConfig,
    http: reqwest::Client,
    tokens: Mutex<Tokens>,
}

struct Tokens {
    current: BasicTokenResponse,
    refresh: Option<oauth2::RefreshToken>,
    expires_at: Instant,
}

impl Tokens {
    fn new(current: BasicTokenResponse) -> Self {
        let expires_at = Instant::now()
            + current
                .expires_in()
                .unwrap_or_default()
                .min(Duration::from_secs(86_400))
                .saturating_sub(Duration::from_secs(60));
        let refresh = current.refresh_token().cloned();
        Self {
            current,
            refresh,
            expires_at,
        }
    }
}

impl Session {
    /// Returns a Microsoft Graph access token, renewing it once across concurrent requests.
    pub async fn graph_access_token(&self) -> Result<oauth2::AccessToken, SessionError> {
        let mut tokens = self.tokens.lock().await;
        if tokens.expires_at <= Instant::now() {
            let refresh = tokens
                .refresh
                .as_ref()
                .ok_or(SessionError::SignInRequired)?;
            let refreshed = self
                .config
                .client()
                .exchange_refresh_token(refresh)
                .request_async(&self.http)
                .await
                .map_err(|error| match error {
                    oauth2::RequestTokenError::ServerResponse(response)
                        if *response.error()
                            == oauth2::basic::BasicErrorResponseType::InvalidGrant =>
                    {
                        SessionError::SignInRequired
                    }
                    _ => SessionError::Unavailable,
                })?;
            let mut next = Tokens::new(refreshed);
            if next.refresh.is_none() {
                next.refresh = tokens.refresh.take();
            }
            *tokens = next;
        }
        Ok(tokens.current.access_token().clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    SignInRequired,
    Unavailable,
}

#[derive(Debug)]
pub enum SignInError {
    AppRegistrationRequired,
    InvalidConfiguration,
    Loopback,
    Browser,
    TimedOut,
    Cancelled,
    Rejected(Option<u32>),
    Network,
    Profile,
}

impl SignInError {
    fn from_provider(error: &str, description: Option<&str>) -> Self {
        if error == "access_denied" && description.is_none() {
            return Self::Cancelled;
        }
        let code = description.and_then(|text| {
            let tail = text.split_once("AADSTS")?.1;
            let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
            tail[..digits].parse().ok()
        });
        Self::Rejected(code)
    }
}

impl fmt::Display for SignInError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AppRegistrationRequired => {
                f.write_str("Configure KIMOI_ENTRA_CLIENT_ID to enable work sign-in.")
            }
            Self::InvalidConfiguration => {
                f.write_str("Check Kimoi’s Entra application and tenant settings.")
            }
            Self::Loopback => {
                f.write_str("Kimoi could not receive the browser’s sign-in response.")
            }
            Self::Browser => f.write_str("Kimoi could not open your default browser."),
            Self::TimedOut => f.write_str("Sign-in timed out. Start again from Kimoi."),
            Self::Cancelled => f.write_str("Sign-in was cancelled."),
            Self::Rejected(Some(code)) => write!(f, "Microsoft declined sign-in (AADSTS{code})."),
            Self::Rejected(None) => f.write_str("Microsoft declined sign-in."),
            Self::Network => {
                f.write_str("Kimoi could not complete its request to Microsoft. Try again.")
            }
            Self::Profile => f.write_str("Kimoi could not load your Microsoft account profile."),
        }
    }
}
