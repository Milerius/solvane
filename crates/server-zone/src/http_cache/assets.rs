//! Keep `ServeDir`'s path checks, MIME, byte ranges and streaming. Cache only the
//! digest, keyed by file identity rather than the URL (including cache busters).

use super::{REVALIDATE, validator};
use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, Uri, header},
    middleware::{self, Next},
    response::Response,
};
use std::{
    collections::HashMap,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};
use tower_http::services::ServeDir;

const DAY: HeaderValue = HeaderValue::from_static("public, max-age=86400");
const VERSIONED: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");
const PBR: &str = "/textures/pbr_4k/";

fn file_tag(path: &Path, root: &Path, bytes: &[u8]) -> Option<HeaderValue> {
    if !path.starts_with(root.join("textures/pbr_4k")) {
        return validator(bytes);
    }
    let mut tag = String::with_capacity(66);
    tag.push('"');
    for octet in auth::crypto::sha256(bytes) {
        write!(&mut tag, "{octet:02x}").ok()?;
    }
    tag.push('"');
    HeaderValue::try_from(tag).ok()
}

#[derive(Clone, PartialEq, Eq)]
struct Stamp {
    len: u64,
    modified: SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
}

impl Stamp {
    fn read(path: &Path) -> Option<Self> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        let file = fs::metadata(path).ok()?;
        file.is_file().then_some(Self {
            len: file.len(),
            modified: file.modified().ok()?,
            #[cfg(unix)]
            identity: (file.dev(), file.ino(), file.ctime(), file.ctime_nsec()),
        })
    }
}

struct Files {
    root: PathBuf,
    tags: Mutex<HashMap<PathBuf, (Stamp, HeaderValue)>>,
}

impl Files {
    fn lookup(&self, path: PathBuf, stamp: Stamp) -> Option<HeaderValue> {
        // ServeDir owns the open descriptor. A rename during open can leave it
        // serving the preceding deployment even when the new size is identical.
        if Stamp::read(&path)? != stamp {
            return None;
        }
        if let Some((old, tag)) = self.tags.lock().ok()?.get(&path)
            && old == &stamp
        {
            return Some(tag.clone());
        }
        let bytes = fs::read(&path).ok()?;
        if Stamp::read(&path)? != stamp {
            return None;
        }
        let tag = file_tag(&path, &self.root, &bytes)?;
        let mut tags = self.tags.lock().ok()?;
        // Bound retired filenames across rolling deployments.
        if tags.len() >= 4096 {
            tags.clear();
        }
        tags.insert(path, (stamp, tag.clone()));
        Some(tag)
    }
}

fn file_path(root: &Path, uri: &Uri) -> Option<PathBuf> {
    let mut path = root.to_owned();
    for part in uri.path().split('/').filter(|part| !part.is_empty()) {
        if matches!(part, "." | "..") || part.contains(['%', '\\', ':']) {
            return None;
        }
        path.push(part);
    }
    if uri.path().ends_with('/') {
        path.push("index.html");
    }
    Some(path)
}

fn lifetime(uri: &Uri) -> HeaderValue {
    if let Some(path) = uri.path().strip_prefix(PBR) {
        return if path.split_once('/').is_some_and(|(revision, _)| {
            revision.len() == 64
                && revision
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        }) {
            HeaderValue::from_static("public, max-age=31536000, immutable, no-transform")
        } else {
            REVALIDATE
        };
    }
    let versioned = uri.query().is_some_and(|query| {
        query
            .split('&')
            .any(|part| part.strip_prefix("v=").is_some_and(|v| !v.is_empty()))
    });
    match uri.path().rsplit_once('.').map(|(_, ext)| ext) {
        Some("js" | "mjs" | "css") if versioned => VERSIONED,
        Some("glb" | "png" | "webp" | "ogg" | "m4a" | "wasm" | "bin") => DAY,
        _ => REVALIDATE,
    }
}

async fn headers(State(files): State<Arc<Files>>, mut req: Request, next: Next) -> Response {
    if !matches!(*req.method(), Method::GET | Method::HEAD) || req.uri().path().starts_with("/api/")
    {
        return next.run(req).await;
    }
    let uri = req.uri().clone();
    let observed = if let Some(path) = file_path(&files.root, &uri) {
        tokio::task::spawn_blocking(move || Stamp::read(&path).map(|stamp| (path, stamp)))
            .await
            .ok()
            .flatten()
    } else {
        None
    };
    // ServeDir handles byte ranges but cannot compare our strong If-Range tag.
    // On a miss return the whole object. Never splice two releases together.
    if uri.path().starts_with(PBR)
        && let Some(condition) = req.headers_mut().remove(header::IF_RANGE)
    {
        let same = if let Some((path, stamp)) = observed.clone() {
            let cache = files.clone();
            tokio::task::spawn_blocking(move || cache.lookup(path, stamp))
                .await
                .is_ok_and(|tag| tag.as_ref() == Some(&condition))
        } else {
            false
        };
        if !same {
            req.headers_mut().remove(header::RANGE);
        }
    }
    let mut res = next.run(req).await;
    if matches!(
        res.status(),
        StatusCode::OK | StatusCode::PARTIAL_CONTENT | StatusCode::NOT_MODIFIED
    ) {
        let headers = res.headers_mut();
        headers.insert(header::CACHE_CONTROL, REVALIDATE);
        if uri.path().starts_with(PBR) {
            headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
            if std::path::Path::new(uri.path())
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ktx2"))
            {
                headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/ktx2"));
            }
        }
        if let Some((path, stamp)) = observed
            && let Ok(Some(tag)) =
                tokio::task::spawn_blocking(move || files.lookup(path, stamp)).await
        {
            headers.insert(header::ETAG, tag);
            headers.insert(header::CACHE_CONTROL, lifetime(&uri));
        }
    }
    res
}

pub(crate) fn assets(root: impl Into<PathBuf>) -> Router {
    let root = root.into();
    let service = ServeDir::new(&root);
    let files = Arc::new(Files {
        root,
        tags: Mutex::default(),
    });
    Router::new()
        .fallback_service(service)
        .layer(middleware::from_fn_with_state(files, headers))
}

#[cfg(test)]
#[tokio::test]
async fn deployment_between_open_and_tag_cannot_validate_another_file()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::auth_http::tests::{TestDir, wire};

    let dir = TestDir::create()?;
    let root = dir.0.clone();
    fs::write(root.join("a.bin"), b"old")?;
    fs::write(root.join("next"), b"new")?;
    let files = Arc::new(Files {
        root: root.clone(),
        tags: Mutex::default(),
    });
    // ServeDir has already opened the old file descriptor when the deployment
    // publishes a different file of exactly the same length.
    let app = Router::new()
        .fallback_service(ServeDir::new(&root))
        .layer(middleware::from_fn(move |req: Request, next: Next| {
            let root = root.clone();
            async move {
                let response = next.run(req).await;
                fs::rename(root.join("next"), root.join("a.bin"))
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                Ok::<_, StatusCode>(response)
            }
        }))
        .layer(middleware::from_fn_with_state(files, headers))
        .layer(middleware::from_fn(super::policy));
    let new = validator(b"new").ok_or("missing validator")?;
    let condition = format!("If-None-Match: {}\r\n", new.to_str()?);
    let reply = wire(
        &app,
        "GET /a.bin",
        &condition,
        &serde_json::Value::Null,
        200,
    )
    .await?;
    assert_eq!(reply.body, b"old");
    assert!(!reply.head.contains("etag: "));
    assert!(reply.head.contains("cache-control: no-cache"));
    Ok(())
}
