use futures_util::{SinkExt, StreamExt};
use kernel::ClassId;
use proto::{WorldClientEnvelope, WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    WebSocketStream, client_async,
    tungstenite::{Message, client::IntoClientRequest},
};

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
pub type Socket = WebSocketStream<TcpStream>;

pub struct Fixture(pub PathBuf);

impl Fixture {
    pub fn new() -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "solvane-27b-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir)?;
        let fixture = Self(dir);
        let data = fixture.0.join("data/content");
        std::fs::create_dir_all(&data)?;
        for path in ["spells.toml", "monsters.toml", "drops.toml"] {
            let from = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../data/content")
                .join(path);
            std::fs::copy(from, data.join(path))?;
        }
        Ok(fixture)
    }

    pub fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_server-zone"));
        cmd.current_dir(&self.0)
            .env_clear()
            .env("BIND_ADDR", "127.0.0.1:0")
            // Test processes run in parallel. Each still uses a multithreaded
            // reactor without creating a pool the size of the whole machine.
            .env("TOKIO_WORKER_THREADS", "2")
            .env("RUST_MIN_STACK", "8388608")
            .env("DB_PATH", self.0.join("test.db"))
            .stdout(Stdio::piped());
        if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE") {
            cmd.env("LLVM_PROFILE_FILE", profile);
        }
        cmd
    }

    pub fn start(&self, production: bool) -> Result<Server> {
        self.start_with(production, &[])
    }

    pub fn start_with(&self, production: bool, settings: &[(&str, &str)]) -> Result<Server> {
        // Tests still exercise simultaneous clients, regions and real OS
        // processes. Stagger cold process launches to avoid starting dozens of
        // independent 5 ms watchdog probes in a single scheduler timeslice.
        static BOOT: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _boot = BOOT.lock().map_err(|_| "server fixture startup")?;
        let mut cmd = self.command();
        if production {
            cmd.env("SOLVANE_ENV", "prod").env(
                "SOLVANE_ED25519_SEED",
                auth::crypto::base64url_encode(&auth::crypto::sha256(b"test-fixture")),
            );
        }
        cmd.envs(settings.iter().copied());
        let mut server = Server {
            child: cmd.spawn()?,
            address: String::new(),
            client: reqwest::Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(5))
                .build()?,
        };
        let mut line = String::new();
        BufReader::new(server.child.stdout.take().ok_or("missing output")?).read_line(&mut line)?;
        let (_, address) = line
            .trim()
            .split_once("http://")
            .ok_or("server did not start")?;
        address.clone_into(&mut server.address);
        Ok(server)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub struct Server {
    pub child: Child,
    pub address: String,
    client: reqwest::Client,
}

impl Drop for Server {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(None)) {
            return;
        }
        #[cfg(unix)]
        if !self.address.is_empty()
            && Command::new("kill")
                .arg("-TERM")
                .arg(self.child.id().to_string())
                .status()
                .is_ok_and(|s| s.success())
        {
            let result = self.child.wait();
            if !std::thread::panicking() {
                assert!(
                    result.as_ref().is_ok_and(std::process::ExitStatus::success),
                    "server failed during cleanup: {result:?}"
                );
            }
            return;
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    pub async fn http(
        &self,
        route: &str,
        session: &str,
        data: Option<Value>,
    ) -> Result<reqwest::Response> {
        let url = format!("http://{}{route}", self.address);
        let mut req = match data {
            Some(data) => self
                .client
                .post(url)
                .header("content-type", "application/json")
                .body(data.to_string()),
            None => self.client.get(url),
        };
        if !session.is_empty() {
            req = req.bearer_auth(session);
        }
        Ok(req.send().await?)
    }

    pub async fn json(&self, route: &str, session: &str, data: Option<Value>) -> Result<Value> {
        let response = self.http(route, session, data).await?.error_for_status()?;
        Ok(serde_json::from_str(&response.text().await?)?)
    }

    pub async fn guest(&self) -> Result<String> {
        let body = self.json("/api/auth/guest", "", Some(json!({}))).await?;
        Ok(body["session_token"]
            .as_str()
            .ok_or("no session token")?
            .to_owned())
    }

    pub async fn socket(&self, token: &str) -> Result<Socket> {
        let mut request = format!("ws://{}/ws/world", self.address).into_client_request()?;
        request.headers_mut().insert(
            "sec-websocket-protocol",
            format!("{}, session.{token}", proto::WORLD_SUBPROTOCOL).parse()?,
        );
        request
            .headers_mut()
            .insert("origin", format!("https://{}", self.address).parse()?);
        let (socket, response) =
            client_async(request, TcpStream::connect(&self.address).await?).await?;
        assert_eq!(response.headers()["sec-websocket-protocol"], "world.v8");
        Ok(socket)
    }
}

pub async fn send(socket: &mut Socket, seq: u64, intent: Intent) -> Result {
    let bytes = proto::encode_world_client(&WorldClientEnvelope {
        version: proto::WORLD_PROTOCOL_VERSION,
        seq,
        intent,
    })?;
    socket.send(Message::Binary(bytes.into())).await?;
    Ok(())
}

pub async fn join(socket: &mut Socket) -> Result<Frame> {
    send(
        socket,
        1,
        Intent::Join {
            name: "Mira".into(),
            class: ClassId::AEGISWARDEN,
            appearance: [0; 12],
            equipment: None,
            locale: i18n::Locale::En,
        },
    )
    .await?;
    let message = timeout(Duration::from_secs(3), socket.next())
        .await?
        .ok_or("socket closed")??;
    let frame = proto::decode_world_server(&message.into_data())?;
    assert!(
        matches!(frame, Frame::Welcome { version, .. } if version == proto::WORLD_PROTOCOL_VERSION)
    );
    Ok(frame)
}

pub async fn closed(socket: &mut Socket) -> Result {
    timeout(Duration::from_secs(1), async {
        while let Some(message) = socket.next().await {
            if matches!(message?, Message::Close(_)) {
                return Ok::<_, Box<dyn std::error::Error>>(());
            }
        }
        Err("connection ended without a close frame".into())
    })
    .await?
}
