use super::*;
use crate::http_cache::{assets, policy};
use axum::middleware;

const DAY: &str = "cache-control: public, max-age=86400";
const VERSIONED: &str = "cache-control: public, max-age=31536000, immutable";

async fn get(app: &Router, route: &str, headers: &str, status: u16) -> TestResult<Wire> {
    wire(app, route, headers, &Value::Null, status).await
}

#[tokio::test]
async fn static_files_keep_mime_ranges_and_strong_content_validators() -> TestResult {
    let dir = TestDir::create()?;
    let app = assets(&dir.0).layer(middleware::from_fn(policy));
    for name in [
        "a.glb", "a.png", "a.webp", "a.ogg", "a.m4a", "a.wasm", "a.bin",
    ] {
        fs::write(dir.0.join(name), [0, 0xff, 1, 2])?;
        let path = format!("GET /{name}");
        let first = get(&app, &path, "", 200).await?;
        assert!(first.head.contains(DAY));
        assert_eq!(first.body, [0, 0xff, 1, 2]);
        let weak = format!("If-None-Match: \"old\", W/{}\r\n", first.tag());
        let next = get(&app, &path, &weak, 304).await?;
        assert_eq!(next.tag(), first.tag());
        assert!(next.head.contains(DAY) && next.body.is_empty());
    }
    let head = get(&app, "HEAD /a.wasm", "", 200).await?;
    assert!(head.body.is_empty() && head.head.contains("content-type: application/wasm"));
    let range = get(&app, "GET /a.wasm", "Range: bytes=1-2\r\n", 206).await?;
    assert_eq!(range.body, [0xff, 1]);
    assert_eq!(range.tag(), head.tag());
    let condition = format!("Range: bytes=1-2\r\nIf-None-Match: {}\r\n", head.tag());
    let same = get(&app, "GET /a.wasm", &condition, 304).await?;
    assert_eq!(same.tag(), head.tag());
    assert!(same.body.is_empty() && !same.head.contains("content-range:"));
    for line in same.head.lines() {
        if let Some(len) = line.strip_prefix("content-length: ") {
            assert_eq!(len, "4");
        }
    }
    fs::write(dir.0.join("next"), [0xfe, 2, 1, 0])?;
    fs::rename(dir.0.join("next"), dir.0.join("a.wasm"))?;
    let old = format!(
        "If-None-Match: {}\r\nIf-Modified-Since: Sun, 06 Nov 2095 08:49:37 GMT\r\n",
        head.tag()
    );
    let fresh = get(&app, "GET /a.wasm", &old, 200).await?;
    assert_ne!(fresh.tag(), head.tag());
    assert_eq!(fresh.body, [0xfe, 2, 1, 0]);
    Ok(())
}

#[tokio::test]
async fn versioned_bundles_only_are_immutable_and_html_always_revalidates() -> TestResult {
    let dir = TestDir::create()?;
    let app = assets(&dir.0).layer(middleware::from_fn(policy));
    for name in ["index.html", "app.js", "app.css"] {
        fs::write(dir.0.join(name), name)?;
    }
    for path in [
        "/",
        "/index.html?v=1",
        "/app.js",
        "/app.css?v=",
        "/app.js?rev=x",
    ] {
        let reply = get(&app, &format!("GET {path}"), "", 200).await?;
        assert!(reply.head.contains("cache-control: no-cache"));
        assert_ne!(reply.tag(), "");
    }
    for path in ["/app.js?v=11", "/app.css?x=3&v=abc"] {
        let reply = get(&app, &format!("GET {path}"), "", 200).await?;
        assert!(reply.head.contains(VERSIONED));
        let next = get(&app, &format!("HEAD {path}"), "If-None-Match: *\r\n", 304).await?;
        assert_eq!(next.tag(), reply.tag());
        assert!(next.head.contains(VERSIONED) && next.body.is_empty());
    }
    let absent = get(&app, "GET /missing.bin", "If-None-Match: *\r\n", 404).await?;
    assert!(absent.head.contains("cache-control: no-store"));
    Ok(())
}

#[tokio::test]
async fn anonymous_public_etags_do_not_validate_private_or_failed_requests() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let credentials = guest.authorization()?;
    for route in ["GET /api/realms", "GET /api/auth/providers"] {
        let public = get(&app, route, "", 200).await?;
        assert!(
            public
                .head
                .to_ascii_lowercase()
                .contains("vary: authorization")
        );
        let tag = format!("If-None-Match: {}\r\n", public.tag());
        let cached = get(&app, route, &tag, 304).await?;
        assert_eq!(cached.body, [] as [u8; 0]);
        let private = get(&app, route, &format!("{credentials}{tag}"), 200).await?;
        assert!(private.head.contains("cache-control: no-store"));
        assert!(!private.head.contains("etag: "));
    }
    let error = get(&app, "GET /api/professions", "If-None-Match: *\r\n", 401).await?;
    assert!(error.head.contains("cache-control: no-store"));
    for path in [
        "quests",
        "recipes",
        "locales/en.json",
        "zone-meta/belfry",
        "zone-meta/dawnbreak",
        "zone-meta/continent",
        "zone-terrain/dawnbreak",
    ] {
        let route = format!("GET /api/{path}");
        let first = get(&app, &route, "", 200).await?;
        let cond = format!(
            "If-None-Match: \"old\"\r\nIf-None-Match: {}\r\n",
            first.tag()
        );
        let next = get(&app, &route, &cond, 304).await?;
        assert_eq!(next.tag(), first.tag());
        assert!(next.head.contains("cache-control: no-cache") && next.body.is_empty());
    }
    Ok(())
}

#[tokio::test]
async fn pbr_revalidates_its_index_and_serves_only_matching_immutable_ranges() -> TestResult {
    let dir = TestDir::create()?;
    let app = assets(&dir.0).layer(middleware::from_fn(policy));
    let path = format!("textures/pbr_4k/{}", "a".repeat(64));
    let root = dir.0.join(&path);
    fs::create_dir_all(&root)?;
    fs::write(dir.0.join("textures/pbr_4k/manifest.json"), b"{}")?;
    let index = get(&app, "GET /textures/pbr_4k/manifest.json", "", 200).await?;
    assert!(index.head.contains("cache-control: no-cache"));
    assert!(index.head.contains("content-type: application/json"));
    let condition = format!("If-None-Match: {}\r\n", index.tag());
    get(&app, "GET /textures/pbr_4k/manifest.json", &condition, 304).await?;
    let expected = "\"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\"";
    for (ext, mime) in [
        ("ktx2", "image/ktx2"),
        ("webp", "image/webp"),
        ("bin", "application/octet-stream"),
    ] {
        fs::write(root.join(format!("tile.{ext}")), b"abc")?;
        let url = format!("GET /{path}/tile.{ext}");
        let bytes = format!("If-Range: {expected}\r\nRange: bytes=0-1\r\n");
        let range = get(&app, &url, &bytes, 206).await?;
        assert_eq!(range.tag(), expected);
        assert!(range.head.contains(&format!("content-type: {mime}")));
        assert!(range.head.contains("content-length: 2"));
        assert!(range.head.contains("content-range: bytes 0-1/3"));
        assert!(range.head.contains("accept-ranges: bytes"));
        assert!(range.head.contains(VERSIONED) && range.head.contains("no-transform"));
        assert_eq!(range.body, b"ab");
        let stale = "If-Range: \"old\"\r\nRange: bytes=2-\r\n";
        assert_eq!(get(&app, &url, stale, 200).await?.body, b"abc");
    }
    Ok(())
}
