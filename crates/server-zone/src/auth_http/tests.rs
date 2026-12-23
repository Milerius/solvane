mod accounts;
mod altars;
mod boundaries;
mod cache;
mod chronicle;
mod combat;
mod discovery;
mod guests;
mod inventory;
mod loadout;
mod maps;
mod mounts;
mod prestige;
mod social;
mod world;

use super::*;
use auth::SessionSigner;
use auth::dye_catalog::default_appearance;
use axum::http::Method;
use axum::serve::Listener;
use kernel::{CharId, ClassId};
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(crate) struct TestDir(pub(crate) PathBuf);

impl TestDir {
    pub(crate) fn create() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = env::var_os("CARGO_TARGET_DIR").map_or_else(env::temp_dir, PathBuf::from);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = root.join(format!("auth-http-{}-{n}", std::process::id()));
        fs::create_dir(&dir)?;
        Ok(Self(dir))
    }

    pub(crate) fn db(&self) -> io::Result<DbReactor> {
        DbReactor::open(
            self.0.join("data/solvane.db"),
            Some(self.0.join("data/accounts.json")),
        )
    }

    pub(crate) fn connection(&self) -> rusqlite::Result<rusqlite::Connection> {
        rusqlite::Connection::open(self.0.join("data/solvane.db"))
    }

    fn app(&self) -> io::Result<Router> {
        Ok(crate::routes_with_auth(Arc::new(Auth::new(
            self.db()?,
            b"test",
            None,
        ))))
    }

    // Force a real SQLite statement failure within the command savepoint.
    pub(crate) fn fail_inserts(&self, table: &str) -> TestResult {
        self.connection()?.execute_batch(&format!(
            "CREATE TRIGGER reject_write BEFORE INSERT ON {table}
             BEGIN SELECT RAISE(ABORT, 'injected failure'); END;"
        ))?;
        Ok(())
    }

    pub(crate) fn restore_writes(&self) -> TestResult {
        self.connection()?
            .execute_batch("DROP TRIGGER reject_write")?;
        Ok(())
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Loopback(Option<DuplexStream>);

impl Listener for Loopback {
    type Io = DuplexStream;
    type Addr = ();

    async fn accept(&mut self) -> (Self::Io, ()) {
        match self.0.take() {
            Some(stream) => (stream, ()),
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) struct Reply {
    pub(crate) body: Value,
    cookie: String,
}

impl Reply {
    pub(crate) fn authorization(&self) -> TestResult<String> {
        let token = self.body["session_token"]
            .as_str()
            .ok_or("missing session")?;
        Ok(format!("Authorization: Bearer {token}\r\n"))
    }
}

pub(crate) struct Wire {
    pub(crate) head: String,
    pub(crate) body: Vec<u8>,
}

impl Wire {
    pub(crate) fn tag(&self) -> &str {
        let tag = self
            .head
            .lines()
            .find_map(|line| line.strip_prefix("etag: "))
            .unwrap_or_default();
        assert!(tag.starts_with('"') && tag.ends_with('"'));
        tag
    }
}

pub(crate) async fn wire(
    app: &Router,
    route: &str,
    headers: &str,
    body: &Value,
    status: u16,
) -> TestResult<Wire> {
    let (mut client, server) = duplex(8192);
    let app = app.clone();
    let listener = tokio::spawn(async move { axum::serve(Loopback(Some(server)), app).await });
    let data = if body.is_null() {
        String::new()
    } else {
        body.to_string()
    };
    let request = format!(
        "{route} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n{headers}\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{data}",
        data.len(),
    );
    client.write_all(request.as_bytes()).await?;
    let mut reply = Vec::new();
    client.read_to_end(&mut reply).await?;
    listener.abort();
    let split = reply
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("missing response body")?;
    let head = std::str::from_utf8(&reply[..split])?.to_owned();
    assert!(
        head.starts_with(&format!("HTTP/1.1 {status} ")),
        "{route}: {head}"
    );
    Ok(Wire {
        head,
        body: reply.split_off(split + 4),
    })
}

pub(crate) async fn request(
    app: &Router,
    route: &str,
    headers: &str,
    body: &Value,
    status: u16,
) -> TestResult<Reply> {
    let Wire { head, body } = wire(app, route, headers, body, status).await?;
    let data = std::str::from_utf8(&body)?;
    let path = route.split('?').next().unwrap_or_default();
    let personal = headers.to_ascii_lowercase().contains("authorization:");
    let public = matches!(
        path,
        "GET /api/recipes"
            | "GET /api/quests"
            | "GET /api/spells"
            | "GET /api/catalog"
            | "GET /api/encyclopedia"
    ) || path.starts_with("GET /api/zone-meta/")
        || path.starts_with("GET /api/locales/")
        || path.starts_with("GET /api/lore/pack/")
        || (!personal && matches!(path, "GET /api/realms" | "GET /api/auth/providers"));
    if status == 200 && public {
        assert!(
            head.contains("cache-control: no-cache") && head.contains("etag: "),
            "{route}: {head}"
        );
    } else {
        assert!(
            head.contains("cache-control: no-store") && !head.contains("etag: "),
            "{route}: {head}"
        );
    }
    let cookie = head
        .lines()
        .find_map(|line| line.strip_prefix("set-cookie: "))
        .unwrap_or_default()
        .to_owned();
    let body = if status == 200 {
        serde_json::from_str(data)?
    } else {
        Value::String(data.to_owned())
    };
    Ok(Reply { body, cookie })
}

const GUEST: &str = "POST /api/auth/guest";
const SESSION: &str = "GET /api/auth/session";
const CREATE: &str = "POST /api/character";
const EDIT: &str = "PUT /api/character";
const GOOGLE: &str = "GET /api/auth/google/start";
const CRAFT: &str = "POST /api/craft";
const CHAT: &str = "GET /api/chat";
const SEND: &str = "POST /api/chat";
const LOOK: [u8; 12] = [1, 0, 2, 7, 3, 15, 63, 34, 21, 1, 3, 2];

async fn bound_socket(
    app: Router,
    guest: &Reply,
) -> TestResult<(
    tokio_tungstenite::WebSocketStream<DuplexStream>,
    tokio::task::JoinHandle<io::Result<()>>,
)> {
    use tokio_tungstenite::{client_async, tungstenite::client::IntoClientRequest};
    let token = guest.body["session_token"]
        .as_str()
        .ok_or("missing token")?;
    let (client, server) = duplex(8192);
    let listener = tokio::spawn(async move { axum::serve(Loopback(Some(server)), app).await });
    let mut req = "ws://localhost/ws/world".into_client_request()?;
    req.headers_mut().insert(
        header::SEC_WEBSOCKET_PROTOCOL,
        format!("{}, session.{token}", proto::WORLD_SUBPROTOCOL).parse()?,
    );
    let (socket, response) = client_async(req, client).await?;
    assert_eq!(
        response.headers()[header::SEC_WEBSOCKET_PROTOCOL],
        proto::WORLD_SUBPROTOCOL
    );
    Ok((socket, listener))
}

fn world_message(
    seq: u64,
    intent: proto::WorldClientIntent,
) -> Result<tokio_tungstenite::tungstenite::Message, proto::WireError> {
    proto::encode_world_client(&proto::WorldClientEnvelope {
        version: proto::WORLD_PROTOCOL_VERSION,
        seq,
        intent,
    })
    .map(|bytes| tokio_tungstenite::tungstenite::Message::Binary(bytes.into()))
}

async fn verify_saved_join(
    socket: &mut tokio_tungstenite::WebSocketStream<DuplexStream>,
    name: &str,
    expected: [u8; 4],
) -> TestResult {
    use futures_util::{SinkExt, StreamExt};
    use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
    socket
        .send(world_message(
            1,
            Intent::Join {
                name: "Ignored".into(),
                class: ClassId::RIFTWEAVER,
                appearance: LOOK,
                equipment: Some([2, 0, 2, 1]),
                locale: i18n::Locale::En,
            },
        )?)
        .await?;
    let welcome = socket.next().await.ok_or("closed")??;
    let Frame::Welcome {
        char_id,
        equipment,
        players,
        ..
    } = proto::decode_world_server(&welcome.into_data())?
    else {
        return Err("missing welcome".into());
    };
    assert_eq!(char_id, CharId(1));
    assert_eq!(players[0].name, name);
    assert_eq!(equipment, expected);
    assert_eq!(players[0].equipment, equipment);
    Ok(())
}

pub(crate) fn app_with_db(db: DbReactor) -> Router {
    crate::routes_with_auth(Arc::new(Auth::new(db, b"test", None)))
}
