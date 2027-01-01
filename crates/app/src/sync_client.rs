//! Client du serveur `roselet-sync` (étape 42) : des appels bloquants, à lancer hors du fil de
//! l'interface. Le serveur ne voit que du chiffré ; ici, on ne fait pas non plus confiance à
//! ses réponses (tailles bornées, aucune redirection suivie avec le jeton).

use std::time::Duration;

use roselet_core::Zeroizing;
use serde::Deserialize;
use ureq::http::{Response, StatusCode, Uri};

/// Même limite que le serveur et que l'import.
pub const MAX_SIZE: usize = 16 * 1024 * 1024;
/// La liste des versions fait moins de 3 Kio.
const MAX_LIST: u64 = 256 * 1024;
const VERSION: &str = "roselet-version";
const BASE: &str = "roselet-base";

/// Adresse de serveur refusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlProblem {
    Invalid,
    /// `http://` vers une autre machine : le jeton passerait en clair.
    NotEncrypted,
}

/// Échec d'une demande au serveur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerError {
    /// Pas de réponse (détail technique en anglais) : on réessaiera.
    Unreachable(String),
    /// Jeton inconnu ou révoqué.
    Refused,
    /// Occupé, ou trop de demandes : on réessaiera.
    Busy,
    /// Contenu au-dessus de [`MAX_SIZE`].
    TooBig,
    /// Une réponse, mais pas celle de `roselet-sync`.
    NotRoselet,
    /// Panne du serveur (code HTTP).
    Failed(u16),
}

/// Version gardée par le serveur.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Version {
    pub version: u64,
    /// Machine qui l'a envoyée, d'après le serveur.
    pub machine: String,
    /// Secondes Unix.
    pub at: u64,
    pub size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Put {
    Saved(u64),
    /// Une autre machine est passée avant : rien n'a été écrit.
    Behind,
}

/// Ce que la synchronisation demande au serveur ; les tests en ont une version en mémoire.
pub trait Remote {
    /// Versions gardées, de la plus récente à la plus ancienne.
    fn versions(&self) -> Result<Vec<Version>, ServerError>;
    /// Une version (`None` : la courante) et son numéro. `Ok(None)` : il n'y en a pas.
    fn get(&self, version: Option<u64>) -> Result<Option<(u64, Vec<u8>)>, ServerError>;
    /// Envoie une version faite à partir de `base`.
    fn put(&self, base: u64, bytes: &[u8]) -> Result<Put, ServerError>;
}

/// Adresse saisie, mise en forme : `https://` ajouté s'il manque, sans `/` final. En clair
/// seulement vers cette machine (serveur local, tunnel).
pub fn check_url(text: &str) -> Result<String, UrlProblem> {
    let text = text.trim();
    let text = if text.contains("://") {
        text.to_owned()
    } else {
        format!("https://{text}")
    };
    let text = text.trim_end_matches('/').to_owned();
    let uri: Uri = text.parse().map_err(|_| UrlProblem::Invalid)?;
    let (Some(authority), Some(host)) = (uri.authority(), uri.host()) else {
        return Err(UrlProblem::Invalid);
    };
    // `nom:mot-de-passe@` finirait dans les messages d'erreur, `?…` au milieu des demandes.
    if host.is_empty() || authority.as_str().contains('@') || text.contains(['?', '#']) {
        return Err(UrlProblem::Invalid);
    }
    match uri.scheme_str() {
        Some("https") => {}
        Some("http") if is_local(host) => {}
        Some("http") => return Err(UrlProblem::NotEncrypted),
        _ => return Err(UrlProblem::Invalid),
    }
    Ok(text)
}

/// Cette machine, sans passer par un nom que quelqu'un d'autre pourrait donner.
fn is_local(host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    host.eq_ignore_ascii_case("localhost")
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

pub struct Client {
    agent: ureq::Agent,
    url: String,
    authorization: Zeroizing<String>,
}

impl Client {
    pub fn new(url: &str, token: &str) -> Result<Self, UrlProblem> {
        let url = check_url(url)?;
        let encrypted = url.starts_with("https://");
        let mut config = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_global(Some(Duration::from_secs(120)))
            .user_agent(format!("Roselet/{}", env!("CARGO_PKG_VERSION")))
            .http_status_as_error(false)
            // Une redirection emmènerait le jeton ailleurs.
            .max_redirects(0)
            .max_redirects_will_error(false)
            .https_only(encrypted);
        if !encrypted {
            // Le jeton en clair ne doit pas partir vers un proxy.
            config = config.proxy(None);
        }
        let token: Zeroizing<String> = Zeroizing::new(token.split_whitespace().collect());
        Ok(Self {
            agent: config.build().into(),
            url,
            authorization: Zeroizing::new(format!("Bearer {}", token.as_str())),
        })
    }

    fn get_path(&self, path: &str) -> Result<Response<ureq::Body>, ServerError> {
        let request = self.agent.get(format!("{}{path}", self.url));
        let answer = request.header("Authorization", self.authorization.as_str());
        answer.call().map_err(unreachable)
    }
}

fn unreachable(error: ureq::Error) -> ServerError {
    ServerError::Unreachable(error.to_string())
}

fn refusal(status: StatusCode) -> ServerError {
    match status.as_u16() {
        401 => ServerError::Refused,
        413 => ServerError::TooBig,
        408 | 429 | 502..=504 => ServerError::Busy,
        code @ 500..=599 => ServerError::Failed(code),
        _ => ServerError::NotRoselet,
    }
}

fn number<T>(response: &Response<T>) -> Result<u64, ServerError> {
    let value = response.headers().get(VERSION);
    value
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .ok_or(ServerError::NotRoselet)
}

fn read(response: Response<ureq::Body>, limit: u64) -> Result<Vec<u8>, ServerError> {
    let body = response.into_body().into_with_config().limit(limit);
    body.read_to_vec().map_err(|e| match e {
        ureq::Error::BodyExceedsLimit(_) => ServerError::TooBig,
        other => unreachable(other),
    })
}

impl Remote for Client {
    fn versions(&self) -> Result<Vec<Version>, ServerError> {
        let response = self.get_path("/v1/versions")?;
        if response.status() != StatusCode::OK {
            return Err(refusal(response.status()));
        }
        let bytes = read(response, MAX_LIST)?;
        serde_json::from_slice(&bytes).map_err(|_| ServerError::NotRoselet)
    }

    fn get(&self, version: Option<u64>) -> Result<Option<(u64, Vec<u8>)>, ServerError> {
        let path = match version {
            Some(version) => format!("/v1/data/{version}"),
            None => "/v1/data".to_owned(),
        };
        let response = self.get_path(&path)?;
        match response.status() {
            StatusCode::OK => {
                let number = number(&response)?;
                let bytes = read(response, MAX_SIZE as u64 + 1)?;
                if bytes.len() > MAX_SIZE {
                    return Err(ServerError::TooBig);
                }
                Ok(Some((number, bytes)))
            }
            StatusCode::NO_CONTENT => number(&response).map(|_| None),
            StatusCode::NOT_FOUND if version.is_some() => Ok(None),
            status => Err(refusal(status)),
        }
    }

    fn put(&self, base: u64, bytes: &[u8]) -> Result<Put, ServerError> {
        if bytes.len() > MAX_SIZE {
            return Err(ServerError::TooBig);
        }
        let request = self.agent.put(format!("{}/v1/data", self.url));
        let response = request
            .header("Authorization", self.authorization.as_str())
            .header("Content-Type", "application/octet-stream")
            .header(BASE, base.to_string())
            .send(bytes)
            .map_err(unreachable)?;
        match response.status() {
            StatusCode::NO_CONTENT => number(&response).map(Put::Saved),
            StatusCode::CONFLICT => number(&response).map(|_| Put::Behind),
            status => Err(refusal(status)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn a_server_address_is_encrypted_unless_it_is_this_machine() {
        let good = [
            ("nas.tail1234.ts.net", "https://nas.tail1234.ts.net"),
            (" https://sync.exemple.fr/ ", "https://sync.exemple.fr"),
            (
                "https://exemple.fr:8443/roselet/",
                "https://exemple.fr:8443/roselet",
            ),
            ("nas:8470", "https://nas:8470"),
            ("http://127.0.0.1:8470", "http://127.0.0.1:8470"),
            ("http://localhost:8470", "http://localhost:8470"),
            ("http://[::1]:8470", "http://[::1]:8470"),
        ];
        for (text, expected) in good {
            assert_eq!(check_url(text).as_deref(), Ok(expected), "{text}");
        }
        for text in [
            "http://nas:8470",
            "http://100.64.0.1:8470",
            "http://127.0.0.1.exemple.fr",
            "http://localhost.exemple.fr",
        ] {
            assert_eq!(check_url(text), Err(UrlProblem::NotEncrypted), "{text}");
        }
        for text in [
            "",
            "https://",
            "ftp://nas",
            "https://moi:secret@nas",
            "http://127.0.0.1@exemple.fr",
            "https://nas/?a=1",
            "https://nas/#a",
            "deux mots",
        ] {
            assert_eq!(check_url(text), Err(UrlProblem::Invalid), "{text}");
        }
    }

    /// Répond toujours la même chose, et rend ce qui lui a été demandé.
    fn answer(text: &'static str) -> (Client, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let (mut request, mut buffer) = (Vec::new(), [0; 4096]);
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                let count = stream.read(&mut buffer).unwrap();
                request.extend_from_slice(&buffer[..count]);
            }
            stream.write_all(text.as_bytes()).unwrap();
            String::from_utf8_lossy(&request).to_lowercase()
        });
        (Client::new(&url, " roselet_ab\n").unwrap(), thread)
    }

    #[test]
    fn answers_are_not_trusted() {
        let empty = "Content-Length: 0\r\nConnection: close\r\n\r\n";
        let cases: [(&str, ServerError); 6] = [
            ("HTTP/1.1 401 X\r\n", ServerError::Refused),
            ("HTTP/1.1 503 X\r\n", ServerError::Busy),
            ("HTTP/1.1 500 X\r\n", ServerError::Failed(500)),
            // Page d'un autre serveur.
            ("HTTP/1.1 200 OK\r\n", ServerError::NotRoselet),
            ("HTTP/1.1 404 X\r\n", ServerError::NotRoselet),
            (
                "HTTP/1.1 302 X\r\nLocation: http://127.0.0.1:1/\r\n",
                ServerError::NotRoselet,
            ),
        ];
        for (head, expected) in cases {
            let (client, thread) = answer(Box::leak(format!("{head}{empty}").into_boxed_str()));
            assert_eq!(client.get(None), Err(expected), "{head}");
            let request = thread.join().unwrap();
            assert!(request.starts_with("get /v1/data http/1.1"));
            assert!(request.contains("authorization: bearer roselet_ab\r\n"));
        }

        let list = "HTTP/1.1 200 OK\r\nContent-Length: 53\r\n\r\n[{\"version\":3,\"machine\":\"pc\",\"size\":22,\"at\":1798428}]";
        let (client, thread) = answer(list);
        let versions = client.versions().unwrap();
        assert_eq!((versions[0].version, versions[0].at), (3, 1_798_428));
        thread.join().unwrap();

        let huge = "HTTP/1.1 200 OK\r\nroselet-version: 1\r\nContent-Length: 99999999\r\n\r\nage";
        let (client, thread) = answer(huge);
        assert!(client.get(None).is_err());
        thread.join().unwrap();

        // Plus personne n'écoute.
        assert!(matches!(
            client.versions(),
            Err(ServerError::Unreachable(_))
        ));
    }
}
