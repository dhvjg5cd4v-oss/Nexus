use crate::{
    automation::{local, Engine, ACCEPT},
    skins,
    storage::Store,
    Config, Status,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio_tungstenite::{
    tungstenite::{client::IntoClientRequest, Message},
    Connector,
};
const CA: &[u8] = include_bytes!("../riot.pem");
const SESSION: &str = "/lol-champ-select/v1/session";
pub struct State {
    pub paused: bool,
    pub db: Store,
    pub config: Config,
    pub status: Status,
    pub apply: Option<(u64, u32, u32)>,
}
pub type Shared = Arc<Mutex<State>>;
mod discovery;
mod version;
use version::parse as valid_version;
type Result<T> = std::result::Result<T, String>;
type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;
const PHASE: &str = "/lol-gameflow/v1/gameflow-phase";
const VERSION: &str = "/lol-patch/v1/game-version";

fn parse(raw: &str) -> Option<(u16, &str)> {
    let fields: Vec<_> = raw
        .trim()
        .trim_start_matches('\u{feff}')
        .split(':')
        .collect();
    if fields.len() != 5
        || !matches!(
            fields[0].to_ascii_lowercase().as_str(),
            "leagueclient" | "leagueclientux" | "leagueclient.exe" | "leagueclientux.exe"
        )
        || fields[1].parse::<u32>().ok()? == 0
        || !fields[4].eq_ignore_ascii_case("https")
        || fields[3].is_empty()
    {
        return None;
    }
    let port = fields[2].parse().ok()?;
    (port != 0).then_some((port, fields[3]))
}

fn scalar(body: &str) -> Option<String> {
    let body = body.trim().trim_start_matches('\u{feff}').trim();
    let value = serde_json::from_str::<String>(body).unwrap_or_else(|_| body.into());
    (!value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_+".contains(&b)))
    .then_some(value)
}
fn transport_error(e: reqwest::Error) -> String {
    use std::error::Error;
    if e.is_timeout() {
        return "A LCU não respondeu dentro de 3 s".into();
    }
    let mut cause = e.source();
    while let Some(err) = cause {
        if let Some(io) = err.downcast_ref::<std::io::Error>() {
            if io.kind() == std::io::ErrorKind::ConnectionRefused {
                return "Porta local fechada. Aguardando o cliente iniciar".into();
            }
            if let Some(code) = io.raw_os_error() {
                return format!("Conexão local ou certificado TLS recusado (código {code})");
            }
        }
        cause = err.source()
    }
    "Não foi possível estabelecer HTTPS local com o certificado da Riot".into()
}
struct Client {
    http: reqwest::Client,
    url: String,
}
impl Client {
    fn new(port: u16, auth: reqwest::header::HeaderValue, host: &str) -> Result<Self> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("authorization", auth);
        headers.insert(
            "accept",
            reqwest::header::HeaderValue::from_static("application/json"),
        );
        let http = reqwest::Client::builder()
            .no_proxy()
            .https_only(true)
            .resolve("localhost", ([127, 0, 0, 1], port).into())
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .tls_built_in_root_certs(false)
            .add_root_certificate(
                reqwest::Certificate::from_pem(CA).map_err(|_| "Certificado da Riot ilegível")?,
            )
            .default_headers(headers)
            .build()
            .map_err(|_| "Não foi possível inicializar TLS")?;
        Ok(Self {
            http,
            url: format!("https://{host}:{port}"),
        })
    }
    async fn read(&self, path: &str) -> Result<String> {
        let response = self
            .http
            .get(format!("{}{path}", self.url))
            .send()
            .await
            .map_err(transport_error)?;
        let status = response.status();
        if !status.is_success() {
            return Err(match status.as_u16() {
                401 | 403 => format!("Autenticação local recusada (HTTP {status})"),
                _ => format!("LCU respondeu HTTP {status}"),
            });
        }
        response
            .text()
            .await
            .map_err(|_| "Resposta local incompleta".into())
    }
    async fn phase(&self) -> Result<String> {
        scalar(&self.read(PHASE).await?).ok_or("Fase da partida em formato desconhecido".into())
    }
    async fn get(&self, path: &str) -> Option<Value> {
        serde_json::from_str(&self.read(path).await.ok()?).ok()
    }
    async fn write(&self, path: &str, data: Value) -> Result<()> {
        let url = format!("{}{path}", self.url);
        let req = if path == ACCEPT {
            self.http.post(url)
        } else {
            self.http.patch(url).json(&data)
        };
        let status = req.send().await.map_err(transport_error)?.status();
        if status.is_success() {
            Ok(())
        } else {
            Err(format!("HTTP {}", status.as_u16()))
        }
    }
}
fn publish(shared: &Shared, s: Status) {
    let mut state = shared.lock().unwrap();
    let old = &state.status;
    if old.phase != s.phase
        || old.diagnostic != s.diagnostic
        || old.champion != s.champion
        || old.skin_note != s.skin_note
        || old.skin != s.skin
    {
        let msg = format!(
            "{} {} · campeão {} · skin {}",
            s.diagnostic, s.phase, s.champion, s.skin
        );
        let _ = state.db.log(&msg);
        if old.skin_note != s.skin_note && !s.skin_note.is_empty() {
            let _ = state.db.log(&s.skin_note);
        }
    }
    state.status = s;
}
pub async fn monitor(shared: Shared) {
    let mut engine = Engine::default();
    let mut tracker = skins::Tracker::default();
    loop {
        if shared.lock().unwrap().paused {
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        let dir = shared.lock().unwrap().config.folder.clone();
        let found = discovery::discover(&dir);
        let mut s = Status {
            installed: found.path.is_some(),
            detected: found.running,
            ..Default::default()
        };
        s.diagnostic = match found.path {
            None => "Pasta não localizada. Informe a instalação em Configurações".into(),
            Some(p) => match std::fs::read_to_string(p.join("lockfile")) {
                Ok(raw) => {
                    s.detected = true;
                    run(&shared, &raw, &mut engine, &dir, &p, &mut tracker)
                        .await
                        .err()
                        .unwrap_or_else(|| "Atualizando conexão".into())
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => if found.running {
                    "Cliente iniciando. Aguardando arquivo de conexão"
                } else {
                    "Abra o League of Legends para conectar"
                }
                .into(),
                Err(_) => "Sem acesso ao arquivo de conexão. Confira as permissões da pasta".into(),
            },
        };
        shared.lock().unwrap().apply = None;
        publish(&shared, s);
        tokio::time::sleep(Duration::from_secs(4)).await
    }
}

async fn subscribe(port: u16, host: &str, auth: reqwest::header::HeaderValue) -> Option<Socket> {
    // Even with the localhost certificate name, never resolve the target via DNS.
    let tcp = tokio::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port))
        .await
        .ok()?;
    let mut req = format!("wss://{host}:{port}/").into_client_request().ok()?;
    req.headers_mut().insert("authorization", auth);
    let tls = native_tls::TlsConnector::builder()
        .disable_built_in_roots(true)
        .add_root_certificate(native_tls::Certificate::from_pem(CA).ok()?)
        .build()
        .ok()?;
    let (mut ws, _) = tokio_tungstenite::client_async_tls_with_config(
        req,
        tcp,
        None,
        Some(Connector::NativeTls(tls)),
    )
    .await
    .ok()?;
    ws.send(Message::Text(r#"[5,"OnJsonApiEvent"]"#.into()))
        .await
        .ok()?;
    Some(ws)
}

async fn run(
    shared: &Shared,
    raw: &str,
    engine: &mut Engine,
    dir: &str,
    installation: &std::path::Path,
    tracker: &mut skins::Tracker,
) -> Result<()> {
    let (port, key) = parse(raw).ok_or("Arquivo de conexão vazio ou incompatível")?;
    let mut auth: reqwest::header::HeaderValue =
        format!("Basic {}", STANDARD.encode(format!("riot:{key}")))
            .parse()
            .map_err(|_| "Credencial local inválida")?;
    auth.set_sensitive(true);
    let mut host = "127.0.0.1";
    let mut client = Client::new(port, auth.clone(), host)?;
    let mut phase = match client.phase().await {
        Ok(v) => v,
        Err(e) if e.contains("TLS") || e.contains("HTTPS") => {
            host = "localhost";
            client = Client::new(port, auth.clone(), host)?;
            client.phase().await.map_err(|_| e)?
        }
        Err(e) => return Err(e),
    };
    let mut version = String::new();
    let mut last_pick = None;
    let mut ws = None;
    let mut retry_ws = Instant::now();
    let mut retry_version = Instant::now();
    let mut version_issue = String::new();
    let mut from_file = false;
    loop {
        let c = shared.lock().unwrap().config.clone();
        if shared.lock().unwrap().paused || c.folder != dir {
            return Ok(());
        }
        if version.is_empty() && Instant::now() >= retry_version {
            match client.read(VERSION).await {
                Ok(body) => match valid_version(&body) {
                    Some(v) => version = v,
                    None => version_issue = "Formato de versão desconhecido".into(),
                },
                Err(e) => version_issue = e,
            }
            if version.is_empty() {
                if let Some(build) = version::installed(installation) {
                    version = build;
                    from_file = true;
                }
            }
            retry_version = Instant::now() + Duration::from_secs(15);
        }
        let allowed = !version.is_empty() && c.reviewed == version;
        let mut s = Status {
            installed: true,
            detected: true,
            online: true,
            version: version.clone(),
            phase: phase.clone(),
            diagnostic: if version.is_empty() {
                format!("Somente leitura • versão indisponível • {version_issue}")
            } else if !allowed {
                "Versão pendente de revisão".into()
            } else {
                "LCU conectada".into()
            },
            ..Default::default()
        };
        if from_file {
            s.diagnostic.push_str(" • versão do executável local")
        }
        if ws.is_none() {
            s.diagnostic.push_str(" • monitoramento por HTTPS")
        }
        let pending = allowed
            && c.accept
            && phase == "ReadyCheck"
            && client
                .get("/lol-matchmaking/v1/ready-check")
                .await
                .is_some_and(|v| v["playerResponse"] == "None" && v["state"] == "InProgress");
        let mut command = None;
        if allowed && engine.accept(&c, &phase, pending, Instant::now()) {
            command = Some((ACCEPT.into(), Value::Null))
        }
        let apply = shared.lock().unwrap().apply.take();
        if phase == "ChampSelect" {
            command = draft(&client, engine, &c, &mut s, allowed, apply, tracker).await;
            if s.game.is_some() {
                last_pick = Some((s.champion, s.skin, s.role.clone()));
            }
        } else if matches!(phase.as_str(), "GameStart" | "InProgress" | "Reconnect") {
            if let Some((champ, skin, role)) = &last_pick {
                s.champion = *champ;
                s.skin = *skin;
                s.role = role.clone();
                s.skin_note =
                    "Última seleção observada antes da partida. Trocas encerradas.".into();
            }
        } else {
            last_pick = None;
            *tracker = skins::Tracker::default();
        }
        if let Some((path, data)) = command {
            let valid = {
                let state = shared.lock().unwrap();
                !state.paused && state.config == c && allowed
            };
            if valid {
                let target = data["selectedSkinId"].as_u64();
                let result = client.write(&path, data).await;
                if let Some(id) = target {
                    match result {
                        Ok(()) => tracker.sent(id as u32),
                        Err(e) => {
                            tracker.stop(&format!("Troca da skin #{id} não confirmada • {e}"))
                        }
                    }
                } else {
                    let _ = shared.lock().unwrap().db.log(&format!(
                        "{} · {}",
                        path,
                        result.err().unwrap_or_else(|| "aceito".into())
                    ));
                }
            }
        }
        if phase == "ChampSelect" {
            s.skin_note = tracker.note.clone();
        }
        publish(shared, s);
        if ws.is_none()
            && Instant::now() >= retry_ws
            && phase != "ReadyCheck"
            && phase != "ChampSelect"
        {
            ws = tokio::time::timeout(Duration::from_secs(2), subscribe(port, host, auth.clone()))
                .await
                .ok()
                .flatten();
            retry_ws = Instant::now() + Duration::from_secs(30);
            if ws.is_some() {
                phase = client.phase().await?;
                continue;
            }
        }
        let ms = match phase.as_str() {
            "ReadyCheck" => 250,
            "ChampSelect" => 1200,
            "Matchmaking" => 1500,
            _ if ws.is_none() => 3000,
            _ => 15000,
        };
        if let Some(socket) = ws.as_mut() {
            let deadline = tokio::time::sleep(Duration::from_millis(ms));
            tokio::pin!(deadline);
            loop {
                tokio::select! {
                    _=&mut deadline=>break,
                    msg=socket.next()=>match msg{
                        None|Some(Err(_))|Some(Ok(Message::Close(_)))=>{ws=None;break},
                        Some(Ok(Message::Text(t))) if t.contains("gameflow-phase")||t.contains("champ-select/v1/session")||t.contains("ready-check")=>{tokio::time::sleep(Duration::from_millis(120)).await;break},
                        _=>{}
                    }
                }
            }
        } else {
            tokio::time::sleep(Duration::from_millis(ms)).await
        }
        phase = client.phase().await?;
    }
}

const MY_SELECTION: &str = "/lol-champ-select/v1/session/my-selection";
const PICKABLE_SKINS: &str = "/lol-champ-select/v1/pickable-skin-ids";
const CAROUSEL: &str = "/lol-champ-select/v1/skin-carousel-skins";
fn locked(session: &Value, player: &Value) -> bool {
    session["timer"]["phase"] == "FINALIZATION"
        || session["actions"].as_array().is_some_and(|rounds| {
            rounds
                .iter()
                .filter_map(Value::as_array)
                .flatten()
                .any(|a| {
                    a["actorCellId"] == player["cellId"]
                        && a["type"] == "pick"
                        && a["completed"] == true
                })
        })
}

fn still_current(session: &Value, s: &Status) -> bool {
    s.game.is_some()
        && session["gameId"].as_u64() == s.game
        && session["allowSkinSelection"] == true
        && local(session).is_some_and(|p| {
            p["championId"] == s.champion && p["selectedSkinId"] == s.skin && locked(session, p)
        })
}

async fn draft(
    client: &Client,
    engine: &mut Engine,
    c: &Config,
    s: &mut Status,
    allowed: bool,
    apply: Option<(u64, u32, u32)>,
    tracker: &mut skins::Tracker,
) -> Option<(String, Value)> {
    let session = client.get(SESSION).await?;
    let me = local(&session)?;
    s.game = session["gameId"].as_u64();
    s.role = me["assignedPosition"].as_str().unwrap_or_default().into();
    s.champion = u32::try_from(me["championId"].as_u64()?).ok()?;
    s.skin = me["selectedSkinId"]
        .as_u64()
        .and_then(|id| u32::try_from(id).ok())
        .unwrap_or_default();
    tracker.observe(s);
    if !allowed {
        return None;
    }
    if s.champion != 0 && locked(&session, me) {
        let id = if let Some((game, champ, id)) = apply {
            if Some(game) != s.game || champ != s.champion {
                tracker.stop("O campeão ou a partida mudou. Pedido cancelado.");
                return None;
            }
            id
        } else if c.auto_skin {
            tracker.auto(*c.preferred.get(&s.champion)?)?
        } else {
            return None;
        };
        if id == s.skin {
            tracker.stop("Skin já selecionada no cliente");
            return None;
        }
        if session["allowSkinSelection"] != true || s.skin == 0 {
            tracker.wait("O cliente ainda não liberou a troca de skin.");
            return None;
        }
        let Some(list) = client.get(CAROUSEL).await else {
            tracker.wait("O cliente não retornou a lista de skins. Tente novamente.");
            return None;
        };
        if !list
            .as_array()
            .is_some_and(|skins| skins.iter().any(|x| x["championId"] == s.champion))
        {
            tracker.wait("Aguardando o catálogo do campeão no cliente.");
            return None;
        }
        let body = if let Some(owned) = skins::selection(&list, s.champion, id) {
            owned
        } else if skins::active_rental(&list, s.champion, id) {
            let Some(pickable) = client.get(PICKABLE_SKINS).await else {
                tracker.wait("Não foi possível conferir a disponibilidade do aluguel no LoL.");
                return None;
            };
            let Some(rented) = skins::rental_selection(&list, &pickable, s.champion, id) else {
                tracker.stop(&format!(
                    "O LoL não liberou a skin alugada #{id} nesta seleção."
                ));
                return None;
            };
            rented
        } else {
            tracker.stop(&format!("Skin #{id} sem acesso confirmado no LoL. A preferência continua salva e nenhuma troca foi enviada."));
            return None;
        };
        // A trade, a manual skin change or the end of selection can occur
        // while waiting for inventory. Reject a stale selection.
        if !client
            .get(SESSION)
            .await
            .is_some_and(|v| still_current(&v, s))
            || client.phase().await.as_deref() != Ok("ChampSelect")
        {
            tracker.stop("A seleção mudou ou terminou. Pedido cancelado.");
            return None;
        }
        return Some((MY_SELECTION.into(), body));
    }
    if apply.is_some() {
        tracker.wait("Confirme o campeão no LoL antes de aplicar a skin.")
    }
    if c.pick || c.lock {
        let ids = client
            .get("/lol-champ-select/v1/pickable-champion-ids")
            .await?;
        let ids: Vec<u32> = serde_json::from_value(ids).ok()?;
        let fresh = client.get(SESSION).await?;
        return engine.draft(c, &fresh, &ids);
    }
    None
}
#[test]
fn lock_formats() {
    assert_eq!(
        parse("\u{feff}LeagueClientUx.exe:2:9000:test:https\r\n"),
        Some((9000, "test"))
    );
    assert!(parse("LeagueClient:1:0:x:https").is_none());
    assert!(parse("LeagueClient:1:8888:x:http").is_none());
    assert!(parse("LeagueClient:1:8888::https").is_none());
    assert_eq!(parse("LeagueClient:1:123:x:https"), Some((123, "x")))
}
#[test]
fn scalar_formats() {
    assert_eq!(scalar("None").unwrap(), "None");
    assert_eq!(scalar("\"Lobby\"").unwrap(), "Lobby");
    assert_eq!(valid_version("\"16.24.123.456\"").unwrap(), "16.24.123.456");
    assert_eq!(valid_version(" 16.24.123.456\n").unwrap(), "16.24.123.456");
    for bad in ["", "null", "0", "{}", "internal error"] {
        assert!(valid_version(bad).is_none())
    }
}
#[test]
fn late_skin_requests_are_discarded() {
    let s = Status {
        game: Some(90),
        champion: 50,
        skin: 50000,
        ..Default::default()
    };
    let mut v = serde_json::json!({"gameId":90,"allowSkinSelection":true,"localPlayerCellId":2,"myTeam":[{"cellId":2,"championId":50,"selectedSkinId":50000}],"actions":[[{"type":"pick","actorCellId":2,"completed":false}]]});
    assert!(!still_current(&v, &s));
    v["actions"][0][0]["completed"] = true.into();
    assert!(still_current(&v, &s));
    for (key, value) in [("gameId", 91.into()), ("allowSkinSelection", false.into())] {
        let mut changed = v.clone();
        changed[key] = value;
        assert!(!still_current(&changed, &s));
    }
    v["myTeam"][0]["selectedSkinId"] = 50012.into();
    assert!(!still_current(&v, &s));
}
