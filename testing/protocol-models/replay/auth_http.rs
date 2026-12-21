//! Loaded under auth_http::tests in the isolated server-zone test build.
use super::*;
use futures_util::StreamExt;
use kernel::AccountId;
use tokio::time::{Duration, timeout};
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};

type Socket = WebSocketStream<DuplexStream>;

async fn closed(socket: &mut Socket) -> TestResult {
    timeout(Duration::from_secs(3), async {
        while let Some(frame) = socket.next().await {
            if matches!(frame?, Message::Close(_)) {
                return Ok(());
            }
        }
        Err("transport disappeared without a close frame".into())
    })
    .await?
}

#[tokio::test]
async fn all_epoch_changes_close_both_sockets() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let db = auth.accounts.db.clone();
    let mut notices = db.revocations();
    let owner = AccountId(1);
    let mut session = request(&app, GUEST, "", &Value::Null, 200).await?;
    let signup = json!({"username":"Warden","password":"testing-only-1"});
    let reset = json!({"current_password":"testing-only-1", "new_password":"testing-only-2"});
    let routes = [
        ("POST /api/auth/register", signup),
        ("POST /api/auth/reset-password", reset),
        ("POST /api/auth/logout", Value::Null),
    ];
    for (epoch, (route, body)) in (0..).zip(routes) {
        let header = session.authorization()?;
        let token = session.body["session_token"]
            .as_str()
            .ok_or("missing session")?;
        let claims = auth.claims(token).map_err(|_| "invalid proof")?;
        assert_eq!((claims.account_id, claims.session_epoch), (owner, epoch));
        let (mut joined, listener) = bound_socket(app.clone(), &session).await?;
        verify_saved_join(&mut joined, "Guest", [1, 1, 0, 0]).await?;
        let (mut waiting, second) = bound_socket(app.clone(), &session).await?;
        let pending = db.for_session(owner, epoch);
        session = request(&app, route, &header, &body, 200).await?;
        assert_eq!(notices.try_recv()?, (owner, epoch + 1));
        assert_eq!(db.session_epoch(owner).await?, epoch + 1);
        tokio::try_join!(closed(&mut joined), closed(&mut waiting))?;
        listener.abort();
        second.abort();

        // A new HTTP mutation and an already-scoped actor write both fail.
        let edit = json!({"char_id":1,"name":"Stale","appearance_bytes":LOOK});
        request(&app, EDIT, &header, &edit, 401).await?;
        let marker = pending
            .record_milestone(owner, CharId(1), "late".into(), 1)
            .await;
        assert!(matches!(marker, Err(StoreError::UnknownAccount)));
        let saved = db.character_sheet(owner, CharId(1)).await?;
        assert_eq!(saved.name, "Guest");
        assert!(!saved.milestones.contains_key("late"));
    }
    let login = json!({"identifier":"Warden","password":"testing-only-2"});
    let fresh = request(&app, "POST /api/auth/login", "", &login, 200).await?;
    let edit = json!({"char_id":1,"name":"Fresh","appearance_bytes":LOOK});
    request(&app, EDIT, &fresh.authorization()?, &edit, 200).await?;
    assert_eq!(db.active_character(owner).await?.name, "Fresh");
    db.close().await?;
    Ok(())
}
