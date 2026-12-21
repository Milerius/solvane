use super::*;

#[tokio::test]
async fn guest_edits_survive_invalid_input_and_a_disk_reload() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let auth = guest.authorization()?;
    assert_eq!(guest.body["is_guest"], true);
    assert_eq!(guest.body["account_id"], 1);
    let hero = &guest.body["characters"][0];
    assert_eq!(hero["char_id"], 1);
    assert_eq!(hero["realm_id"], "orelia");
    assert_eq!(hero["name"], "Guest");
    assert_eq!(
        hero["appearance_bytes"],
        json!([0, 0, 0, 0, 0, 13, 1, 26, 21, 0, 0, 0])
    );
    assert_eq!(hero["equipment_bytes"], json!([1, 1, 0, 0]));
    assert_eq!(
        hero["equipment_items"],
        json!([
            "helm_thistledown",
            null,
            "weapon_practice_mallet",
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null
        ])
    );
    assert_eq!(
        hero["allocated_stats"],
        json!(auth::AllocatedStats::default())
    );
    assert_eq!(hero["stats"]["max_hp"], 179);
    assert_eq!(hero["milestones"], json!({}));
    assert_eq!(hero.get("last_drop_item"), Some(&Value::Null));
    assert_eq!(hero["stat_bonuses"], json!(auth::CharmBonuses::default()));
    let initial = request(&app, SESSION, &auth, &Value::Null, 200).await?;
    assert_eq!(initial.body, guest.body);

    let mut edit = json!({"request_id": 9, "name":"Sélène", "appearance_bytes": LOOK});
    let updated = request(&app, EDIT, &auth, &edit, 200).await?;
    let mut expected = hero.clone();
    expected["name"] = json!("Sélène");
    expected["appearance_bytes"] = json!(LOOK);
    expected["stats"]["lock"] = json!(15 + hero["stats"]["combat_bonus"]["lock"].as_u64().unwrap());
    expected["stats"]["dodge"] =
        json!(45 + hero["stats"]["combat_bonus"]["dodge"].as_u64().unwrap());
    expected["deck"] = json!(kernel::deck::Deck::BLANK.fill(ClassId(LOOK[0]), 1));
    expected["version"] = json!(2);
    expected["stats"]["initiative"] = json!(ClassId(LOOK[0]).initiative());
    assert_eq!(updated.body, expected);
    edit["name"] = json!("Discard");
    edit["appearance_bytes"][5] = json!(32);
    request(&app, EDIT, &auth, &edit, 400).await?;
    for invalid in [json!(&LOOK[..11]), json!(vec![0; 13]), json!(vec![256; 12])] {
        edit["appearance_bytes"] = invalid;
        request(&app, EDIT, &auth, &edit, 400).await?;
    }
    edit["appearance_bytes"] = json!(vec![0; 12]);
    for invalid in ["   ", "a\nb", "123456789012345678901"] {
        edit["name"] = json!(invalid);
        request(&app, EDIT, &auth, &edit, 400).await?;
    }
    let current = request(&app, SESSION, &auth, &Value::Null, 200).await?;
    assert_eq!(current.body["characters"], json!([updated.body]));
    drop(app);
    let reloaded = dir.app()?;
    let restored = request(&reloaded, SESSION, &auth, &Value::Null, 200).await?;
    assert_eq!(restored.body, current.body);
    let recovery = json!({"session_token": guest.body["session_token"]});
    let recovered = request(&reloaded, GUEST, "", &recovery, 200).await?;
    assert_eq!(recovered.body["account_id"], 1);
    assert_eq!(recovered.body["characters"], restored.body["characters"]);
    Ok(())
}

#[tokio::test]
async fn equipment_only_edits_validate_before_commit_and_survive_legacy_puts() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let auth = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let mut edit =
        json!({"request_id":17,"name":"Mira","appearance_bytes":LOOK,"equipment_bytes":[1,2,0,1]});
    let created = request(&app, CREATE, &auth, &edit, 200).await?;
    assert_eq!(created.body["equipment_bytes"], json!([1, 2, 2, 0]));
    edit["char_id"] = created.body["char_id"].clone();
    edit["equipment_bytes"] = json!([1, 0, 2, 0]);
    let updated = request(&app, EDIT, &auth, &edit, 200).await?;
    assert_eq!(updated.body["equipment_bytes"], json!([1, 0, 2, 0]));
    edit.as_object_mut()
        .ok_or("invalid edit")?
        .remove("equipment_bytes");
    assert_eq!(
        request(&app, EDIT, &auth, &edit, 200).await?.body,
        updated.body
    );
    edit["name"] = json!("Discard");
    for bad in [
        json!([0, 4, 0, 0]),
        json!([0, 0, 0]),
        json!([0, 0, 0, 0, 0]),
        json!([0, 0, 0, 256]),
        Value::Null,
    ] {
        edit["equipment_bytes"] = bad;
        request(&app, EDIT, &auth, &edit, 400).await?;
    }
    let restored = request(&dir.app()?, SESSION, &auth, &Value::Null, 200).await?;
    assert_eq!(restored.body["characters"][1], updated.body);
    Ok(())
}

#[tokio::test]
async fn creation_retries_are_account_scoped_and_preserve_the_active_edit() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let a = request(&app, GUEST, "", &json!({"request_id":17}), 200)
        .await?
        .authorization()?;
    let b = request(&app, GUEST, "", &json!({}), 200)
        .await?
        .authorization()?;
    let create = json!({"request_id": 17, "name": "Mira", "appearance_bytes": LOOK});
    let first = request(&app, CREATE, &a, &create, 200).await?;
    assert_eq!(first.body["name"], "Mira");
    assert_eq!(first.body["appearance_bytes"], json!(LOOK));
    let other = request(&app, CREATE, &b, &create, 200).await?;
    assert_ne!(first.body["char_id"], other.body["char_id"]);
    let edit =
        json!({"name":"Lune", "appearance_bytes": default_appearance(ClassId(7)).to_bytes()});
    let changed = request(&app, EDIT, &a, &edit, 200).await?;
    assert_eq!(changed.body["char_id"], first.body["char_id"]);
    assert_eq!(changed.body["name"], "Lune");
    let mut foreign = create.clone();
    foreign["char_id"] = first.body["char_id"].clone();
    request(&app, EDIT, &b, &foreign, 404).await?;
    drop(app);
    let reloaded = dir.app()?;
    let retry = request(&reloaded, CREATE, &a, &create, 200).await?;
    assert_eq!(retry.body, changed.body);
    let roster = request(&reloaded, SESSION, &a, &Value::Null, 200).await?;
    assert_eq!(roster.body["characters"].as_array().map(Vec::len), Some(2));
    Ok(())
}

#[tokio::test]
async fn guest_retries_require_browser_proof_and_bearer_routes_reject_forgery() -> TestResult {
    let app = crate::routes();
    let body = json!({"request_id": 42});
    let first = request(&app, GUEST, "", &body, 200).await?;
    let (cookie, _) = first.cookie.split_once(';').ok_or("no retry cookie")?;
    let headers = format!("Cookie: {cookie}\r\n");
    let retry = request(&app, GUEST, &headers, &body, 200).await?;
    assert_eq!(retry.body["account_id"], first.body["account_id"]);
    let other = request(&app, GUEST, "", &body, 200).await?;
    assert_ne!(other.body["account_id"], first.body["account_id"]);
    let proof = cookie.strip_prefix("guest_retry=").ok_or("wrong cookie")?;
    for headers in [
        "",
        "Authorization: Bearer bogus\r\n",
        &format!("Authorization: Bearer {proof}\r\n"),
    ] {
        for route in [SESSION, EDIT, CREATE] {
            request(&app, route, headers, &json!({}), 401).await?;
        }
    }
    request(&app, CREATE, "", &Value::Null, 401).await?;
    request(&app, GUEST, "", &json!({"session_token":"tampered"}), 401).await?;
    Ok(())
}

#[tokio::test]
async fn save_failure_does_not_publish_an_edit_and_corrupt_files_fail_closed() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let first = request(&app, GUEST, "", &Value::Null, 200).await?;
    let auth = first.authorization()?;
    dir.fail_inserts("characters")?;
    let edit = json!({"request_id": 6, "name": "Lost", "appearance_bytes": LOOK});
    request(&app, EDIT, &auth, &edit, 503).await?;
    let current = request(&app, SESSION, &auth, &Value::Null, 200).await?;
    assert_eq!(current.body, first.body);
    let dir = TestDir::create()?;
    let path = dir.0.join("solvane.db");
    fs::write(&path, b"broken")?;
    assert!(DbReactor::open(path.clone(), None).is_err());
    assert_eq!(fs::read(path)?, b"broken");
    Ok(())
}

#[tokio::test]
async fn google_start_handles_unset_or_incomplete_environment() -> TestResult {
    for (client, redirect) in [
        (None, None),
        (Some("client".into()), None),
        (None, Some("https://example.test/".into())),
        (Some(" ".into()), Some("https://example.test/".into())),
    ] {
        let google = Google::configured(client, redirect);
        let auth = Auth::new(DbReactor::in_memory().unwrap(), b"test", google);
        let app = crate::routes_with_auth(Arc::new(auth));
        let reply = request(&app, GOOGLE, "", &Value::Null, 200).await?;
        assert_eq!(
            reply.body,
            json!({"configured":false, "reason":"google_oauth_unconfigured"})
        );
        assert_eq!(reply.cookie, "");
    }
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn configured_google_url_matches_the_browser_bound_pkce_verifier() -> TestResult {
    use auth::{crypto::base64url_decode, oauth::pkce_s256};

    let google = Google::configured(
        Some("test.apps.googleusercontent.com".into()),
        Some("https://example.test/callback".into()),
    );
    let auth = Arc::new(Auth::new(DbReactor::in_memory().unwrap(), b"test", google));
    let app = crate::routes_with_auth(auth.clone());
    let reply = request(&app, GOOGLE, "", &Value::Null, 200).await?;
    assert_eq!(reply.body["configured"], true);
    let url = reply.body["auth_url"].as_str().ok_or("missing auth_url")?;
    assert!(url.starts_with(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id=test.apps.googleusercontent.com&"
    ));
    assert!(url.contains("&redirect_uri=https%3A%2F%2Fexample.test%2Fcallback&"));
    assert!(url.contains("&response_type=code&"));
    assert!(url.contains("&code_challenge_method=S256"));
    assert!(!url.contains("code_verifier"));
    let state = url
        .split('&')
        .find_map(|s| s.strip_prefix("state="))
        .ok_or("missing state")?;
    let (cookie, flags) = reply.cookie.split_once(';').ok_or("missing cookie")?;
    assert!(
        flags.contains("Secure") && flags.contains("HttpOnly") && flags.contains("SameSite=Lax")
    );
    let encoded = cookie
        .strip_prefix("__Host-google_binding=")
        .ok_or("missing binding")?;
    assert!(!url.contains(encoded));
    let binding = base64url_decode(encoded)
        .ok_or("bad encoding")?
        .try_into()
        .map_err(|_| "bad binding length")?;
    let google = auth.google.as_ref().ok_or("missing config")?;
    let mut pending = google.pending.lock().await;
    let time = now().map_err(|_| "no clock")?;
    let callback = pending.consume(state, &binding, time)?;
    let challenge = pkce_s256(callback.code_verifier());
    assert!(url.contains(&format!("&code_challenge={challenge}&")));
    assert!(pending.consume(state, &binding, time).is_err());
    Ok(())
}

#[tokio::test]
async fn an_exhausted_network_cannot_mint_rosters_but_its_existing_guests_return() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let address = std::net::Ipv4Addr::new(198, 51, 100, 7);
    let socket = axum::extract::ConnectInfo(std::net::SocketAddr::from((address, 9)));
    let app = crate::routes_with_auth(auth.clone()).layer(axum::Extension(socket));
    let body = json!({"request_id": 9});
    let first = request(&app, GUEST, "", &body, 200).await?;
    let (cookie, _) = first.cookie.split_once(';').ok_or("no retry cookie")?;
    let headers = format!("Cookie: {cookie}\r\n");
    let network = crate::limits::Peer(address.into());
    while auth.accounts.runtime.guest(network).is_ok() {}
    let refused = request(&app, GUEST, "", &body, 429).await?;
    assert_eq!(refused.body, "rate_limited");
    let resumed = json!({"session_token": first.body["session_token"]});
    for (headers, body) in [(headers.as_str(), &body), ("", &resumed)] {
        let again = request(&app, GUEST, headers, body, 200).await?;
        assert_eq!(again.body["account_id"], first.body["account_id"]);
    }
    Ok(())
}
