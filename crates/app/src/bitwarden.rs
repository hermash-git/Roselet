//! Coffre Bitwarden ou Vaultwarden (étape 44), lu par la commande officielle `bw`.
//!
//! Lecture seule : Roselet ne lance que `status`, `unlock`, `sync`, `list items`, `get item` et
//! `lock`, avec des arguments fixes et un identifiant d'élément vérifié. Le chiffrement et la
//! connexion au compte restent l'affaire de `bw`.
//!
//! Le mot de passe maître et la clé de session passent à `bw` par SON environnement, jamais en
//! argument (visible de tous les comptes de la machine). Fonctions bloquantes (`bw` met une à
//! plusieurs secondes) : à appeler dans `spawn_blocking`.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use roselet_core::{BitwardenKind, Zeroizing};
use serde::Deserialize;

/// Sortie lue au plus : `list items` donne tout le coffre.
const MAX_OUTPUT: usize = 64 * 1024 * 1024;
const MAX_ERROR: usize = 64 * 1024;
const TIMEOUT: Duration = Duration::from_secs(60);
const MAX_TEXT: usize = 200;
/// Variable qui porte le mot de passe maître, dans l'environnement de `bw unlock` seulement.
const MASTER_ENV: &str = "ROSELET_BW_MASTER";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BwError {
    NotInstalled,
    /// `bw login` n'a jamais été fait sur cette machine.
    LoggedOut,
    WrongPassword,
    /// Session fermée : coffre verrouillé, ou rouvert ailleurs (ce qui annule notre session).
    Locked,
    NotFound,
    /// L'élément demande le mot de passe maître à chaque lecture.
    Reprompt,
    /// L'élément n'a pas de mot de passe, ou pas de clé.
    Empty,
    /// Clé SSH illisible (détail technique, sans la clé).
    BadKey(String),
    TimedOut,
    Invalid,
    /// Autre échec : dernière ligne donnée par `bw`.
    Failed(String),
}

/// Clé de session de `bw`, en mémoire seulement.
#[derive(Clone)]
pub struct Session(Arc<Zeroizing<String>>);

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session(***)")
    }
}

/// Élément utilisable pour une connexion, sans son secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub name: String,
    /// Nom d'utilisateur de l'identifiant ; vide pour une clé SSH.
    pub user: String,
    pub kind: BitwardenKind,
    pub reprompt: bool,
}

/// Compte auquel `bw` est connecté sur cette machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub server: String,
    pub email: String,
}

/// Commande `bw` : `ROSELET_BW` (essais), puis le `PATH`, puis les emplacements où les
/// installateurs la mettent et que le `PATH` d'une application graphique peut ignorer.
pub fn find() -> Option<PathBuf> {
    if let Some(path) = crate::env::var_os("ROSELET_BW") {
        return Some(PathBuf::from(path));
    }
    // npm installe un `.cmd`, winget et le site un `.exe`.
    let names: &[&str] = if cfg!(windows) {
        &["bw.exe", "bw.cmd"]
    } else {
        &["bw"]
    };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).collect())
        .unwrap_or_default();
    if cfg!(windows) {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local).join(r"Microsoft\WinGet\Links"));
        }
    } else {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/snap/bin"].map(PathBuf::from));
    }
    first_in(&dirs, names)
}

/// Dossiers absolus seulement : un `.` dans le `PATH` donnerait le mot de passe maître au `bw`
/// du dossier courant.
fn first_in(dirs: &[PathBuf], names: &[&str]) -> Option<PathBuf> {
    dirs.iter()
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|path| path.is_file())
}

/// Compte connecté ; [`BwError::LoggedOut`] s'il n'y en a pas.
pub fn account() -> Result<Account, BwError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Status {
        server_url: Option<String>,
        user_email: Option<String>,
        status: String,
    }
    let out = run(&program()?, &["status"], &[])?;
    let status: Status = json(&out, b'{')?;
    if status.status == "unauthenticated" {
        return Err(BwError::LoggedOut);
    }
    Ok(Account {
        // `bw` ne donne pas d'adresse pour le serveur officiel.
        server: clip(
            status
                .server_url
                .as_deref()
                .unwrap_or("https://bitwarden.com"),
        ),
        email: clip(status.user_email.as_deref().unwrap_or_default()),
    })
}

/// Ouvre le coffre et le met à jour. Faux si le serveur n'a pas répondu : `bw` garde une copie
/// chiffrée du coffre sur la machine, qui reste lisible.
pub fn unlock(master: &str) -> Result<(Session, bool), BwError> {
    let program = program()?;
    let args = ["unlock", "--passwordenv", MASTER_ENV, "--raw"];
    let out = run(&program, &args, &[(MASTER_ENV, master)]).map_err(|e| match e {
        // Ce que `bw` répond vraiment à un mauvais mot de passe, selon sa version.
        BwError::Failed(detail)
            if detail.contains("decryption operation failed")
                || detail.to_lowercase().contains("invalid master password") =>
        {
            BwError::WrongPassword
        }
        other => other,
    })?;
    let key = std::str::from_utf8(&out).map_err(|_| BwError::Invalid)?;
    let key = key.lines().map(str::trim).rfind(|l| !l.is_empty());
    let key = key.filter(|k| k.len() >= 40 && !k.contains(char::is_whitespace));
    let session = Session(Arc::new(Zeroizing::new(
        key.ok_or(BwError::Invalid)?.to_owned(),
    )));
    let fresh = sync(&session).is_ok();
    Ok((session, fresh))
}

/// Relit le coffre sur le serveur.
pub fn sync(session: &Session) -> Result<(), BwError> {
    run(&program()?, &["sync"], &[("BW_SESSION", &session.0)]).map(drop)
}

/// Ferme le coffre : la clé de session ne sert plus à rien ensuite.
pub fn lock() -> Result<(), BwError> {
    run(&program()?, &["lock"], &[]).map(drop)
}

/// Identifiants et clés SSH du coffre, sans leurs secrets, par nom.
pub fn items(session: &Session) -> Result<Vec<Item>, BwError> {
    let out = run(
        &program()?,
        &["list", "items"],
        &[("BW_SESSION", &session.0)],
    )?;
    parse_items(&out)
}

/// Mot de passe ou clé privée d'un élément. Absent de la copie locale : le coffre est relu sur
/// le serveur une fois.
pub fn secret(
    session: &Session,
    id: &str,
    kind: BitwardenKind,
) -> Result<Zeroizing<String>, BwError> {
    // `bw get` prendrait autre chose qu'un identifiant pour une recherche.
    if !is_id(id) {
        return Err(BwError::NotFound);
    }
    let program = program()?;
    let get = || {
        run(
            &program,
            &["get", "item", id],
            &[("BW_SESSION", &session.0)],
        )
    };
    let out = match get() {
        Err(BwError::NotFound) if sync(session).is_ok() => get(),
        other => other,
    }?;
    parse_secret(&out, id, kind)
}

fn program() -> Result<PathBuf, BwError> {
    find().ok_or(BwError::NotInstalled)
}

fn is_id(id: &str) -> bool {
    id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') && !id.starts_with('-')
}

#[derive(Deserialize)]
struct RawItem {
    id: String,
    name: String,
    #[serde(rename = "type")]
    kind: u8,
    #[serde(default)]
    reprompt: u8,
    login: Option<RawLogin>,
}

/// Le mot de passe, présent dans la réponse, n'est volontairement pas lu ici.
#[derive(Deserialize)]
struct RawLogin {
    username: Option<String>,
}

fn parse_items(out: &[u8]) -> Result<Vec<Item>, BwError> {
    let raw: Vec<RawItem> = json(out, b'[')?;
    let mut items: Vec<Item> = raw
        .into_iter()
        .filter(|item| is_id(&item.id))
        .filter_map(|item| {
            let kind = match item.kind {
                1 => BitwardenKind::Password,
                5 => BitwardenKind::Key,
                _ => return None,
            };
            let user = item.login.and_then(|l| l.username).unwrap_or_default();
            Some(Item {
                id: item.id,
                name: clip(&item.name),
                user: clip(&user),
                kind,
                reprompt: item.reprompt != 0,
            })
        })
        .collect();
    items.sort_by_cached_key(|i| (i.name.to_lowercase(), i.user.to_lowercase()));
    Ok(items)
}

fn parse_secret(out: &[u8], id: &str, kind: BitwardenKind) -> Result<Zeroizing<String>, BwError> {
    #[derive(Deserialize)]
    struct Login {
        password: Option<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Key {
        private_key: Option<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Secrets {
        id: String,
        #[serde(default)]
        reprompt: u8,
        login: Option<Login>,
        ssh_key: Option<Key>,
    }
    let item: Secrets = json(out, b'{')?;
    let password = item.login.and_then(|l| l.password).map(Zeroizing::new);
    let key = item.ssh_key.and_then(|k| k.private_key).map(Zeroizing::new);
    if item.id != id {
        return Err(BwError::Invalid);
    }
    // `bw` ne fait pas respecter ce réglage : on le fait ici.
    if item.reprompt != 0 {
        return Err(BwError::Reprompt);
    }
    let secret = match kind {
        BitwardenKind::Password => password,
        BitwardenKind::Key => key,
    };
    let secret = secret.filter(|s| !s.is_empty()).ok_or(BwError::Empty)?;
    match kind {
        BitwardenKind::Password => Ok(secret),
        // Lue dès maintenant : une clé abîmée se voit avant toute connexion.
        BitwardenKind::Key => roselet_core::read_stored_key(&secret)
            .map(|key| key.private)
            .map_err(|e| BwError::BadKey(clip(&e.to_string()))),
    }
}

/// Premier texte JSON de la sortie : `bw` peut écrire des remarques avant.
fn json<'a, T: Deserialize<'a>>(out: &'a [u8], start: u8) -> Result<T, BwError> {
    let from = out
        .split_inclusive(|b| *b == b'\n')
        .scan(0, |at, line| {
            let here = *at;
            *at += line.len();
            Some((here, line))
        })
        .find(|(_, line)| line.first() == Some(&start))
        .map(|(at, _)| at)
        .ok_or(BwError::Invalid)?;
    // L'erreur de serde pourrait citer une valeur : elle est jetée.
    serde_json::from_slice(&out[from..]).map_err(|_| BwError::Invalid)
}

fn run(
    program: &Path,
    args: &[&str],
    secrets: &[(&str, &str)],
) -> Result<Zeroizing<Vec<u8>>, BwError> {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("BW_NOINTERACTION", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Réglages de l'utilisateur qui changeraient les réponses, ou autre session que la nôtre.
    for name in [
        "BW_CLEANEXIT",
        "BW_PRETTY",
        "BW_QUIET",
        "BW_RAW",
        "BW_RESPONSE",
        "BW_SESSION",
    ] {
        command.env_remove(name);
    }
    // `bw` installé par npm ou Homebrew est un script qui cherche `node` à côté de lui.
    if let Some(path) = path_with(program.parent()) {
        command.env("PATH", path);
    }
    for (name, value) in secrets {
        command.env(name, value);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW : pas de console qui s'ouvre.
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => {
            BwError::NotInstalled
        }
        _ => BwError::Failed(clip(&e.to_string())),
    })?;
    // `Command` et l'environnement de `bw` tiennent une copie des secrets que Rust ne sait pas
    // effacer : rendue au système au plus tôt.
    drop(command);
    let read = |pipe: Option<Box<dyn Read + Send>>, max: usize| {
        std::thread::spawn(move || read_all(pipe, max))
    };
    let stdout = read(child.stdout.take().map(|p| Box::new(p) as _), MAX_OUTPUT);
    let stderr = read(child.stderr.take().map(|p| Box::new(p) as _), MAX_ERROR);
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < TIMEOUT => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(BwError::TimedOut);
            }
        }
    };
    let stdout = stdout.join().unwrap_or_default();
    let stderr = stderr.join().unwrap_or_default();
    if status.success() {
        Ok(stdout)
    } else {
        Err(classify(&String::from_utf8_lossy(&stderr)))
    }
}

fn classify(stderr: &str) -> BwError {
    let last = stderr.lines().map(str::trim).rfind(|l| !l.is_empty());
    let last = last.unwrap_or_default();
    let text = last.to_lowercase();
    if text.contains("vault is locked") {
        BwError::Locked
    } else if text.contains("not logged in") {
        BwError::LoggedOut
    } else if text.starts_with("not found") {
        BwError::NotFound
    } else {
        BwError::Failed(clip(last))
    }
}

/// Lit tout (jusqu'à `max`) sans laisser de copie : un tampon qui grandit est recopié, et
/// l'ancien effacé.
fn read_all(pipe: Option<Box<dyn Read + Send>>, max: usize) -> Zeroizing<Vec<u8>> {
    let mut out = Zeroizing::new(Vec::with_capacity(64 * 1024));
    let mut chunk = Zeroizing::new([0u8; 8192]);
    let Some(mut pipe) = pipe else {
        return out;
    };
    while out.len() < max {
        match pipe.read(chunk.as_mut_slice()) {
            Ok(0) => break,
            Ok(n) => {
                if out.len() + n > out.capacity() {
                    let mut bigger = Zeroizing::new(Vec::with_capacity(out.capacity() * 2));
                    bigger.extend_from_slice(&out);
                    out = bigger;
                }
                out.extend_from_slice(&chunk[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    out
}

fn path_with(dir: Option<&Path>) -> Option<OsString> {
    let dir = dir.filter(|d| !d.as_os_str().is_empty())?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::env::split_paths(&path).chain([dir.to_owned()])).ok()
}

/// Texte affichable et borné.
fn clip(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(MAX_TEXT)
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const LOGIN: &str = "aa698e62-7734-4524-8e4e-0238e92e57de";
    pub(crate) const KEY: &str = "29fa07be-c105-4719-b7d0-640fcf3db90f";

    /// Forme de `bw list items` (2026.11.2), valeurs inventées.
    fn list() -> String {
        format!(
            r#"[{{"type":1,"reprompt":0,"id":"{LOGIN}","object":"item","name":"web\u001b","fields":[],
            "login":{{"uris":[],"username":"admin","password":"hunter2","totp":null}},"notes":null}},
            {{"type":5,"reprompt":1,"id":"{KEY}","name":"Clé du Pi","sshKey":{{"privateKey":"hunter2"}}}},
            {{"type":3,"id":"{LOGIN}","name":"Carte","card":{{"number":"1"}}}},
            {{"type":1,"id":"--search","name":"piège","login":null}}]"#
        )
    }

    pub(crate) fn session() -> Session {
        Session(Arc::new(Zeroizing::new("session".to_owned())))
    }

    #[test]
    fn the_list_keeps_logins_and_keys_without_their_secrets() {
        let text = format!("Could not find data file\n{}", list().replace('\n', " "));
        let items = parse_items(text.as_bytes()).unwrap();
        assert_eq!(items.len(), 2, "ni carte, ni identifiant piégé");
        assert_eq!(
            (items[0].name.as_str(), items[0].kind),
            ("Clé du Pi", BitwardenKind::Key)
        );
        assert!(items[0].reprompt && !items[1].reprompt);
        assert_eq!(
            (items[1].name.as_str(), items[1].user.as_str()),
            ("web", "admin")
        );
        assert!(!format!("{items:?}").contains("hunter2"));
        assert_eq!(parse_items(b"hunter2"), Err(BwError::Invalid));
    }

    #[test]
    fn a_secret_is_read_only_from_the_item_asked_for() {
        let item = |reprompt: u8, password: &str| {
            format!(
                r#"{{"type":1,"reprompt":{reprompt},"id":"{LOGIN}","name":"web","login":{{"password":{password}}}}}"#
            )
        };
        let read = |text: &str, id, kind| parse_secret(text.as_bytes(), id, kind);
        let ok = item(0, "\"mot\\\"de passe\"");
        assert_eq!(
            read(&ok, LOGIN, BitwardenKind::Password).unwrap().as_str(),
            "mot\"de passe"
        );
        assert_eq!(
            read(&ok, KEY, BitwardenKind::Password),
            Err(BwError::Invalid)
        );
        assert_eq!(read(&ok, LOGIN, BitwardenKind::Key), Err(BwError::Empty));
        assert_eq!(
            read(&item(0, "null"), LOGIN, BitwardenKind::Password),
            Err(BwError::Empty)
        );
        assert_eq!(
            read(&item(1, "\"hunter2\""), LOGIN, BitwardenKind::Password),
            Err(BwError::Reprompt)
        );
        let bad = format!(r#"{{"id":"{KEY}","sshKey":{{"privateKey":"hunter2"}}}}"#);
        let error = read(&bad, KEY, BitwardenKind::Key).unwrap_err();
        assert!(matches!(error, BwError::BadKey(_)) && !format!("{error:?}").contains("hunter2"));
    }

    #[test]
    fn failures_of_the_command_are_recognised() {
        assert_eq!(classify("Vault is locked."), BwError::Locked);
        assert_eq!(classify("You are not logged in."), BwError::LoggedOut);
        assert_eq!(classify("remarque\nNot found.\n"), BwError::NotFound);
        assert_eq!(classify("\nboom\u{1b}\n\n"), BwError::Failed("boom".into()));
        for id in [
            "",
            "web",
            "--search",
            "-a698e62-7734-4524-8e4e-0238e92e57de",
        ] {
            assert!(!is_id(id), "{id}");
        }
        assert!(is_id(LOGIN));
    }

    /// Le mot de passe passe par l'environnement, jamais en argument ; la session de
    /// l'utilisateur et ses réglages ne passent pas.
    #[cfg(unix)]
    #[test]
    fn secrets_go_through_the_environment_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::plugins::tests::temp_dir();
        let path = dir.join("bw");
        std::fs::write(
            &path,
            "#!/bin/sh\necho \"$*|$ROSELET_BW_MASTER|$BW_SESSION|$BW_NOINTERACTION\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            first_in(&[".".into(), dir.clone()], &["bw"]),
            Some(path.clone())
        );
        // Présent dans le dossier courant des tests, mais jamais suivi.
        assert!(Path::new("./Cargo.toml").is_file());
        assert_eq!(first_in(&[".".into(), "".into()], &["Cargo.toml"]), None);
        let out = run(&path, &["unlock", "--raw"], &[(MASTER_ENV, "hunter2")]).unwrap();
        assert_eq!(out.as_slice(), b"unlock --raw|hunter2||true\n");
        assert_eq!(
            run(&dir.join("absent"), &[], &[]).unwrap_err(),
            BwError::NotInstalled
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Contre le vrai `bw` et un Vaultwarden local jetable (`~/sshtest/bw`).
    #[test]
    #[ignore = "demande le vrai bw et un Vaultwarden local"]
    fn the_real_command_opens_lists_reads_and_locks() {
        let account = account().unwrap();
        assert_eq!(account.email, "test@roselet.test");
        assert_eq!(unlock("faux").unwrap_err(), BwError::WrongPassword);
        let (session, fresh) = unlock("roselet-test-master").unwrap();
        println!("à jour : {fresh}");
        let items = items(&session).unwrap();
        let find = |name: &str| items.iter().find(|i| i.name == name).unwrap();
        let web = find("Serveur web");
        assert_eq!(
            (web.user.as_str(), web.kind),
            ("test", BitwardenKind::Password)
        );
        assert_eq!(
            secret(&session, &web.id, web.kind).unwrap().as_str(),
            "sshrust-test"
        );
        let key = find("Clé du Pi");
        let private = secret(&session, &key.id, key.kind).unwrap();
        assert!(private.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----"));
        assert_eq!(
            secret(&session, KEY.replace('2', "3").as_str(), key.kind),
            Err(BwError::NotFound)
        );
        lock().unwrap();
        assert_eq!(secret(&session, &web.id, web.kind), Err(BwError::Locked));
    }
}
