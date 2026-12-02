//! The panel in process, through the same router the two listeners serve. Ports of
//! `PagesTest`, `TokenDoorTest`, `LightAwayTest`, and the non-socket cases of
//! `tools/tests/test_h7020_panel.py`. The contract (`tools/tests/panel_contract.py`)
//! covers the same routes over real sockets.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderMap, Request};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

use super::access::{
    authenticate, cookie_value, load_agents, secret_eq, session_token, testing::write_agents,
    Channel,
};
use super::light::PHONE_HOME;
use super::routes;
use super::{offline_light, preview_light, Panel};
use crate::cams::{Book, Cam, Hubs, Tuning};
use crate::library::testing::TempDir;
use crate::library::Library;

const PASSWORD: &str = "secret";
const ALL: &[&str] = &["read", "control", "library", "schedule"];
const READ_ONLY: &[&str] = &["read"];
const HERMES: &str = "hermes-token-for-tests";
const READER: &str = "reader-token-for-tests";

fn browser() -> String {
    session_token(PASSWORD)
}

/// A panel whose files live in `dir`. The cams come from `cams_file` when it is given,
/// and from `cams` otherwise.
fn panel_in(
    dir: &TempDir,
    cams: Vec<Cam>,
    cams_file: Option<PathBuf>,
    preview: bool,
) -> Arc<Panel> {
    let root = dir.path();
    let library = Library::new(root.join("data"));
    let light = if preview {
        preview_light(library.clone())
    } else {
        offline_light(library.clone())
    };
    let book = match &cams_file {
        Some(path) => Book::new(Some(path.clone()), Vec::new()),
        None => Book::new(None, cams),
    };
    Arc::new(
        Panel::new(
            PASSWORD,
            light,
            library,
            root.join("agents.json"),
            cams_file,
            book,
            Hubs::new(Tuning::default()),
        )
        .with_map(root.join("mesh-map.json")),
    )
}

/// One request through the router for `channel`. `cookie` is the browser's token.
async fn send(
    panel: &Arc<Panel>,
    method: &str,
    path: &str,
    channel: Channel,
    bearer: Option<&str>,
    cookie: Option<&str>,
    body: &[u8],
) -> (u16, HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(path);
    if let Some(bearer) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {bearer}"));
    }
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, format!("tallow_panel={cookie}"));
    }
    if !body.is_empty() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    let request = builder
        .body(Body::from(body.to_vec()))
        .expect("a valid request");
    let app = routes::router(panel.clone(), channel);
    let response = app
        .oneshot(request)
        .await
        .expect("the router does not fail");
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a finished body");
    (status, headers, bytes.to_vec())
}

fn text(body: &[u8]) -> String {
    String::from_utf8_lossy(body).into_owned()
}

fn json_body(body: &[u8]) -> Value {
    serde_json::from_slice(body).expect("a JSON body")
}

fn write_cams(path: &Path, cams: &Value) {
    std::fs::write(path, cams.to_string()).expect("write the cams file");
}

#[tokio::test]
async fn the_mesh_map_carries_the_host_status_only_when_the_panel_keeps_a_mesh_host() {
    let dir = TempDir::new("devices-host");
    let mut panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (_, _, body) = send(
        &panel,
        "GET",
        "/api/mesh/map",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert!(
        json_body(&body).get("host").is_none(),
        "no host for a preview"
    );
    Arc::get_mut(&mut panel).expect("one owner").mesh_host =
        Some(Arc::new(super::mesh_host::Status::new()));
    let (_, _, body) = send(
        &panel,
        "GET",
        "/api/mesh/map",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    let doc = json_body(&body);
    assert_eq!(doc["reason"], json!("missing"));
    assert_eq!(
        doc["host"],
        json!({"state": "starting", "port": null, "restarts": 0, "last_exit": null})
    );
}

#[tokio::test]
async fn the_devices_page_and_the_mesh_map_are_lan_only_read_only_and_cookie_gated() {
    let dir = TempDir::new("devices-routes");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    for path in ["/devices", "/api/mesh/map"] {
        let (status, _, body) =
            send(&panel, "GET", path, Channel::Agent, Some(HERMES), None, b"").await;
        assert_eq!(status, 404, "{path} on the socket");
        assert_eq!(text(&body), r#"{"detail":"not found"}"#);
    }
    let (status, headers, _) = send(&panel, "GET", "/devices", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 303);
    assert_eq!(
        headers.get(header::LOCATION).and_then(|v| v.to_str().ok()),
        Some("/login")
    );
    let (status, _, _) = send(
        &panel,
        "GET",
        "/api/mesh/map",
        Channel::Lan,
        None,
        None,
        b"",
    )
    .await;
    assert_eq!(status, 401);
    let (status, _, _) = send(
        &panel,
        "GET",
        "/api/mesh/map",
        Channel::Lan,
        Some(HERMES),
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(
        status, 401,
        "a bearer beside the cookie is refused on the LAN"
    );
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/mesh/map",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let doc = json_body(&body);
    assert_eq!(doc["stale"], json!(true));
    assert_eq!(doc["reason"], json!("missing"));
    let (status, _, body) = send(
        &panel,
        "GET",
        "/devices",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(text(&body).contains("The map is not running."));
    let (status, _, _) = send(
        &panel,
        "POST",
        "/api/mesh/map",
        Channel::Lan,
        None,
        Some(&cookie),
        b"{}",
    )
    .await;
    assert_eq!(status, 405, "the map takes no writes");
}

#[tokio::test]
async fn the_traffic_page_is_lan_only_and_reads_the_log_beside_the_map() {
    let dir = TempDir::new("traffic-routes");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/traffic",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(text(&body), r#"{"detail":"not found"}"#);
    let (status, headers, _) = send(&panel, "GET", "/traffic", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 303);
    assert_eq!(
        headers
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/login")
    );
    let (status, _, _) = send(&panel, "GET", "/api/traffic", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 401);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic?window=nope",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(
        json_body(&body)["detail"],
        json!("window must be live, hour, or day")
    );
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(json_body(&body)["tracks"].as_array().unwrap().len(), 0);
    let (status, _, _) = send(
        &panel,
        "POST",
        "/api/traffic",
        Channel::Lan,
        None,
        Some(&cookie),
        b"{}",
    )
    .await;
    assert_eq!(status, 405);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/traffic/layout",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"nodes":{"aaaaaaaa":{"x":2,"y":0}}}"#,
    )
    .await;
    assert_eq!(status, 400);
    assert!(text(&body).contains("x must be from 0 to 1"));
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/traffic/layout",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"nodes":{"aaaaaaaa":{"x":0.25,"y":0.5}}}"#,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(json_body(&body)["ok"], json!(true));
    let db = dir.path().join("traffic.db");
    let mut journal = crate::traffic::Journal::open(&db).unwrap();
    let now = crate::link::unix_now();
    let addr = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x10];
    journal
        .note_batch(&heard("aaaaaaaa", addr, -60), now - 20.0)
        .unwrap();
    journal
        .note_batch(&heard("bbbbbbbb", addr, -40), now)
        .unwrap();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic?window=day",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let doc = json_body(&body);
    assert_eq!(doc["tracks"][0]["class"], json!("move"));
    let placed = doc["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["id"] == "aaaaaaaa")
        .unwrap();
    assert_eq!(placed["x"], json!(0.25));
    let (status, _, _) = send(
        &panel,
        "POST",
        "/api/traffic/clear",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic?window=day",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(json_body(&body)["tracks"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn the_agent_reads_a_compact_traffic_summary_and_the_lan_does_not() {
    let dir = TempDir::new("traffic-agent");
    write_agents(
        &dir.path().join("agents.json"),
        &[
            ("hermes", HERMES, &["read", "control"]),
            ("watcher", READER, &["traffic"]),
        ],
    );
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    for path in [
        "/api/traffic/live",
        "/api/traffic/hour",
        "/api/traffic/day",
        "/api/traffic/week",
    ] {
        let (status, _, body) =
            send(&panel, "GET", path, Channel::Lan, None, Some(&cookie), b"").await;
        assert_eq!(status, 404, "{path} on the LAN");
        assert_eq!(text(&body), r#"{"detail":"not found"}"#, "{path}");
    }
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic/live",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 403);
    assert_eq!(text(&body), r#"{"detail":"missing scope"}"#);

    let db = dir.path().join("traffic.db");
    let mut journal = crate::traffic::Journal::open(&db).unwrap();
    let now = crate::link::unix_now();
    let addr = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x10];
    journal
        .note_batch(&heard("aaaaaaaa", addr, -60), now - 20.0)
        .unwrap();
    journal
        .note_batch(&heard("bbbbbbbb", addr, -40), now)
        .unwrap();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic/live",
        Channel::Agent,
        Some(READER),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let doc = json_body(&body);
    let rendered = text(&body);
    assert!(!rendered.contains("samples"), "{rendered}");
    assert!(!rendered.contains("AA:BB:CC:DD:EE:10"), "{rendered}");
    assert!(doc.get("samples").is_none());
    let track = &doc["tracks"][0];
    assert_eq!(track["class"], json!("move"));
    assert!(track.get("addr").is_none());
    assert!(track.get("id").is_none());
    assert!(track["stay_count"].as_u64().unwrap() >= 1);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic/week",
        Channel::Agent,
        Some(READER),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(!text(&body).contains("samples"));

    for (method, path) in [
        ("GET", "/api/traffic"),
        ("GET", "/traffic"),
        ("POST", "/api/traffic/clear"),
        ("POST", "/api/traffic/layout"),
    ] {
        let (status, _, body) = send(
            &panel,
            method,
            path,
            Channel::Agent,
            Some(READER),
            None,
            b"{}",
        )
        .await;
        assert_eq!(status, 404, "{method} {path}");
        assert_eq!(text(&body), r#"{"detail":"not found"}"#, "{method} {path}");
    }
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/manifest",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let manifest = text(&body);
    assert!(!manifest.contains("/api/traffic/"));
    assert_eq!(
        json_body(&body)["scopes"],
        json!(["read", "control", "library", "schedule"])
    );
    let audit = std::fs::read_to_string(dir.path().join("data").join("audit.jsonl"))
        .expect("the audit log");
    assert!(audit.contains("watcher"));
    assert!(audit.contains("/api/traffic/live"));
    assert!(!audit.contains(READER));
}

#[tokio::test]
async fn the_agent_reads_the_addresses_behind_one_alias_and_the_lan_does_not() {
    let dir = TempDir::new("traffic-alias");
    write_agents(
        &dir.path().join("agents.json"),
        &[
            ("hermes", HERMES, &["read", "control"]),
            ("watcher", READER, &["traffic"]),
        ],
    );
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let alias = crate::cluster::cute_name("AA:BB:CC:DD:EE:10");
    let payload = serde_json::to_vec(&json!({"alias": alias})).unwrap();
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/traffic/alias",
        Channel::Lan,
        None,
        Some(&cookie),
        &payload,
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(text(&body), r#"{"detail":"not found"}"#);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/traffic/alias",
        Channel::Agent,
        Some(HERMES),
        None,
        &payload,
    )
    .await;
    assert_eq!(status, 403);
    assert_eq!(text(&body), r#"{"detail":"missing scope"}"#);

    let db = dir.path().join("traffic.db");
    let mut journal = crate::traffic::Journal::open(&db).unwrap();
    journal
        .note_batch(
            &heard("aaaaaaaa", [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x10], -50),
            1_700_000_000.0,
        )
        .unwrap();
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/traffic/alias",
        Channel::Agent,
        Some(READER),
        None,
        &payload,
    )
    .await;
    assert_eq!(status, 200);
    let doc = json_body(&body);
    assert_eq!(doc["addrs"], json!(["AA:BB:CC:DD:EE:10"]));
    assert_eq!(doc["truncated"], json!(false));
    let folded = serde_json::to_vec(&json!({"alias": format!("  {alias}  ")})).unwrap();
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/traffic/alias",
        Channel::Agent,
        Some(READER),
        None,
        &folded,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(json_body(&body)["addrs"], json!(["AA:BB:CC:DD:EE:10"]));
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/traffic/alias",
        Channel::Agent,
        Some(READER),
        None,
        br#"{"alias":"No such alias"}"#,
    )
    .await;
    assert_eq!(status, 200);
    assert!(json_body(&body)["addrs"].as_array().unwrap().is_empty());
    for (bytes, detail) in [
        (br#"{"alias":""}"#.as_slice(), "alias must be a short name"),
        (
            br#"{"alias":"x","extra":1}"#.as_slice(),
            "unknown fields: extra",
        ),
        (br#"{"alias":1}"#.as_slice(), "alias must be a string"),
    ] {
        let (status, _, body) = send(
            &panel,
            "POST",
            "/api/traffic/alias",
            Channel::Agent,
            Some(READER),
            None,
            bytes,
        )
        .await;
        assert_eq!(status, 400, "{}", text(&body));
        assert!(text(&body).contains(detail), "{}", text(&body));
    }
    let audit = std::fs::read_to_string(dir.path().join("data").join("audit.jsonl"))
        .expect("the audit log");
    assert!(audit.contains("watcher"));
    assert!(audit.contains("/api/traffic/alias"));
    assert!(!audit.contains(READER));
    assert!(!audit.contains("AA:BB:CC:DD:EE:10"));
}

fn heard(node: &str, addr: [u8; 6], rssi: i8) -> crate::local::Batch {
    crate::local::Batch {
        node: node.to_string(),
        uptime_s: 0,
        sightings: vec![crate::decode::Sighting {
            addr,
            kind: Some(tallow_mesh_core::sightings::Kind::BlePublic),
            rssi,
            count: 1,
            age_s: 0,
        }],
        names: Vec::new(),
    }
}

// PagesTest

#[tokio::test]
async fn the_menu_leads_to_the_lights_the_cams_and_settings() {
    let dir = TempDir::new("pages-menu");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, body) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains(r#"href="/lights""#));
    assert!(page.contains(r#"href="/cams""#));
    assert!(page.contains(r#"href="/exterior""#));
    assert!(page.contains("<strong>Exterior</strong>"));
    assert!(page.contains(r#"href="/printer""#));
    assert!(page.contains("<strong>Printer</strong>"));
    assert!(page.contains(r#"href="/agent""#));
    assert!(page.contains(r#"href="/settings""#));
    assert!(page.contains("<strong>Cameras</strong>"));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/lights",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(text(&body).contains("phones home"));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/cams",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains("Nothing is saved"));
    assert!(page.contains("<h1>Cameras</h1>"));
    assert!(page.contains("data-place=\"\""));
    assert!(!page.contains("__CAM_PLACE__"));
    assert!(page.contains(r#"href="/settings""#));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/exterior",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains("<h1>Exterior</h1>"));
    assert!(page.contains("Nothing is saved"));
    assert!(page.contains("data-place=\"exterior\""));
    assert!(!page.contains("__CAM_PLACE__"));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/printer",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains("<h1>Printer</h1>"));
    assert!(page.contains("Nothing is saved"));
    assert!(page.contains("data-place=\"printer\""));
    assert!(!page.contains("__CAM_PLACE__"));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/settings",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains("Log out"));
    assert!(page.contains("<h2>Exterior</h2>"));
    assert!(page.contains("10.87.0.0/24"));
    assert!(!page.contains("__IOT_NET__"));
    assert!(!page.contains("__CAMS_TITLE__"));
}

#[tokio::test]
async fn without_the_cookie_pages_go_to_login() {
    let dir = TempDir::new("pages-login");
    let cam = Cam::new("den", "Den", "10.87.0.21");
    let panel = panel_in(&dir, vec![cam], None, true);
    let (status, _, body) = send(&panel, "GET", "/", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 200);
    assert!(text(&body).contains("Unlock"));
    for path in [
        "/lights",
        "/cams",
        "/exterior",
        "/printer",
        "/settings",
        "/agent",
    ] {
        let (status, headers, _) = send(&panel, "GET", path, Channel::Lan, None, None, b"").await;
        assert_eq!(status, 303, "{path}");
        assert_eq!(
            headers.get(header::LOCATION).map(|v| v.as_bytes()),
            Some(&b"/login"[..]),
            "{path}"
        );
    }
    for path in [
        "/api/cams",
        "/cams/den/stream",
        "/api/settings/cameras",
        "/agent/pty",
    ] {
        let (status, _, _) = send(&panel, "GET", path, Channel::Lan, None, None, b"").await;
        assert_eq!(status, 401, "{path}");
    }
}

#[tokio::test]
async fn the_agent_socket_sees_no_menu_and_no_cams() {
    let dir = TempDir::new("pages-socket");
    let agents = dir.path().join("agents.json");
    write_agents(&agents, &[("hermes", HERMES, ALL)]);
    let panel = panel_in(&dir, vec![Cam::new("den", "Den", "10.87.0.21")], None, true);
    for path in [
        "/lights",
        "/cync",
        "/api/cync",
        "/api/cync/lan",
        "/ota",
        "/api/ota",
        "/cams",
        "/exterior",
        "/printer",
        "/settings",
        "/agent",
        "/agent/pty",
        "/vendor/xterm.mjs",
        "/vendor/xterm.css",
        "/vendor/xterm-addon-fit.mjs",
        "/panel.css",
        "/api/cams",
        "/cams/den/stream",
        "/api/settings/cameras",
    ] {
        let (status, _, body) =
            send(&panel, "GET", path, Channel::Agent, Some(HERMES), None, b"").await;
        assert_eq!(status, 404, "{path}");
        assert_eq!(body, br#"{"detail":"not found"}"#, "{path}");
    }
    let (status, _, _) = send(
        &panel,
        "PUT",
        "/api/settings/cameras",
        Channel::Agent,
        Some(HERMES),
        None,
        b"{}",
    )
    .await;
    assert_eq!(status, 404);
    let (status, _, _) = send(
        &panel,
        "POST",
        "/logout",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 404);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/manifest",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let routes = json_body(&body)["routes"].clone();
    let routes = routes.as_array().expect("routes is a list");
    assert!(routes.iter().any(|route| route == "POST /api/power"));
    assert!(!routes.iter().any(|route| {
        let text = route.as_str().unwrap_or("");
        text.contains("cam") || text.contains("lights") || text.contains("settings")
    }));
}

#[tokio::test]
async fn the_agent_page_is_the_terminal_with_a_bar() {
    let dir = TempDir::new("agent-page");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, body) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert_eq!(status, 200);
    assert!(text(&body).contains(r#"href="/agent""#));
    assert!(text(&body).contains("The chat, and nothing else."));

    let (status, headers, body) = send(
        &panel,
        "GET",
        "/agent",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        headers.get(header::CONTENT_TYPE).map(|v| v.as_bytes()),
        Some(&b"text/html; charset=utf-8"[..])
    );
    let page = text(&body);
    assert!(page.contains("<title>agent</title>"));
    assert!(page.contains("/agent/pty"));
    assert!(page.contains(r#"id="hwbtn""#));
    assert!(page.contains("opacity: 0.01"));
    assert!(page.contains("margin: 0"));
    assert!(page.contains("border: 0"));
    assert!(!page.contains("panel.css"));
    assert!(!page.contains("<h1"));
    assert!(!page.contains("innerHTML"));

    let (status, headers, _) = send(&panel, "GET", "/agent", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 303);
    assert_eq!(
        headers.get(header::LOCATION).map(|v| v.as_bytes()),
        Some(&b"/login"[..])
    );
    let (status, _, _) = send(
        &panel,
        "GET",
        "/agent",
        Channel::Lan,
        Some(HERMES),
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 303);

    let (status, _, body) = send(&panel, "GET", "/agent/pty", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 401);
    assert_eq!(body, br#"{"detail":"login"}"#);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/agent/pty",
        Channel::Lan,
        Some(HERMES),
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 401);
    assert_eq!(body, br#"{"detail":"login"}"#);
    for path in ["/agent", "/agent/pty", "/vendor/xterm.mjs"] {
        let (status, _, body) =
            send(&panel, "GET", path, Channel::Agent, Some(HERMES), None, b"").await;
        assert_eq!(status, 404, "{path}");
        assert_eq!(body, br#"{"detail":"not found"}"#, "{path}");
    }

    let (status, headers, body) = send(
        &panel,
        "GET",
        "/vendor/xterm.mjs",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        headers.get(header::CONTENT_TYPE).map(|v| v.as_bytes()),
        Some(&b"application/javascript; charset=utf-8"[..])
    );
    assert!(text(&body).contains("Terminal"));
    let (status, _, _) = send(
        &panel,
        "GET",
        "/vendor/xterm.mjs",
        Channel::Lan,
        None,
        None,
        b"",
    )
    .await;
    assert_eq!(status, 401);
}

#[tokio::test]
async fn a_new_agent_socket_replaces_the_running_command() {
    let dir = TempDir::new("agent-pty");
    let panel = panel_in(&dir, Vec::new(), None, true);
    panel.agent.set_command("cat", &[]);
    let addr = serve_panel(panel).await;
    let cookie = browser();

    let mut first = AgentSock::open(addr, &cookie).await;
    first.send(1, br#"{"cols":80,"rows":24}"#).await;
    first.send(2, b"alpha\n").await;
    let echoed = first.until(b"alpha").await;
    assert!(
        echoed.windows(5).any(|window| window == b"alpha"),
        "{echoed:?}"
    );

    let mut second = AgentSock::open(addr, &cookie).await;
    second.send(1, br#"{"cols":40,"rows":12}"#).await;
    second.send(2, b"beta\n").await;
    let echoed = second.until(b"beta").await;
    assert!(
        echoed.windows(4).any(|window| window == b"beta"),
        "{echoed:?}"
    );

    if first.send_quiet(2, b"nope\n").await {
        let extra = first.collect_for(Duration::from_millis(500)).await;
        assert!(
            !extra.windows(4).any(|window| window == b"nope"),
            "{extra:?}"
        );
    }
}

#[tokio::test]
async fn stats_viewers_do_not_displace_each_other_and_the_fifth_is_refused() {
    let dir = TempDir::new("stats-pty");
    let panel = panel_in(&dir, Vec::new(), None, true);
    panel.agent_stats.set_command("cat", &[]);
    let addr = serve_panel(panel).await;
    let cookie = browser();

    let mut socks = Vec::new();
    for i in 0..4 {
        let mut sock = AgentSock::open_at(addr, &cookie, "/agent/stats").await;
        sock.send(1, br#"{"cols":80,"rows":24}"#).await;
        let word = format!("viewer{i}");
        sock.send(2, format!("{word}\n").as_bytes()).await;
        let echoed = sock.until(word.as_bytes()).await;
        assert!(
            echoed.windows(word.len()).any(|w| w == word.as_bytes()),
            "{echoed:?}"
        );
        socks.push(sock);
    }
    // Every earlier viewer is still running after later ones joined.
    for (i, sock) in socks.iter_mut().enumerate() {
        let word = format!("again{i}");
        sock.send(2, format!("{word}\n").as_bytes()).await;
        let echoed = sock.until(word.as_bytes()).await;
        assert!(
            echoed.windows(word.len()).any(|w| w == word.as_bytes()),
            "{echoed:?}"
        );
    }

    let mut fifth = AgentSock::open_at(addr, &cookie, "/agent/stats").await;
    let said = fifth.until(b"too many stats viewers").await;
    assert!(
        said.windows(22).any(|w| w == b"too many stats viewers"),
        "{said:?}"
    );
    assert!(
        fifth.next_data().await.is_none(),
        "closed after the message"
    );

    // The refusal killed nobody.
    let sock = &mut socks[0];
    sock.send(2, b"still\n").await;
    let echoed = sock.until(b"still").await;
    assert!(echoed.windows(5).any(|w| w == b"still"), "{echoed:?}");

    // A freed seat is reusable.
    let gone = socks.pop().expect("a socket");
    drop(gone);
    let mut again = None;
    for _ in 0..50 {
        let mut sock = AgentSock::open_at(addr, &cookie, "/agent/stats").await;
        sock.send(1, br#"{"cols":80,"rows":24}"#).await;
        sock.send(2, b"seat\n").await;
        let data = sock.collect_for(Duration::from_millis(300)).await;
        if data.windows(4).any(|w| w == b"seat") {
            again = Some(sock);
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(again.is_some(), "a seat frees when a viewer leaves");
}

struct Taken {
    opcode: u8,
    payload: Vec<u8>,
    consumed: usize,
}

fn client_frame(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mask = [0x11, 0x22, 0x33, 0x44];
    let mut frame = Vec::new();
    frame.push(0x80 | opcode);
    let len = payload.len();
    assert!(len < 126, "a test frame stays in one length byte");
    frame.push(0x80 | len as u8);
    frame.extend_from_slice(&mask);
    for (index, byte) in payload.iter().enumerate() {
        frame.push(byte ^ mask[index % 4]);
    }
    frame
}

fn take_frame(buf: &[u8]) -> Option<Taken> {
    if buf.len() < 2 {
        return None;
    }
    assert_eq!(buf[1] & 0x80, 0, "a server frame is not masked");
    let len = (buf[1] & 0x7f) as usize;
    assert_ne!(len, 127, "a test frame is not this long");
    let start = if len == 126 {
        if buf.len() < 4 {
            return None;
        }
        4
    } else {
        2
    };
    let len = if len == 126 {
        u16::from_be_bytes([buf[2], buf[3]]) as usize
    } else {
        len
    };
    if buf.len() < start + len {
        return None;
    }
    Some(Taken {
        opcode: buf[0] & 0x0f,
        payload: buf[start..start + len].to_vec(),
        consumed: start + len,
    })
}

struct AgentSock {
    socket: TcpStream,
    buf: Vec<u8>,
}

impl AgentSock {
    async fn open(addr: SocketAddr, cookie: &str) -> Self {
        Self::open_at(addr, cookie, "/agent/pty").await
    }

    async fn open_at(addr: SocketAddr, cookie: &str, path: &str) -> Self {
        let mut socket = TcpStream::connect(addr).await.expect("connect");
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nCookie: tallow_panel={cookie}\r\n\r\n"
        );
        socket
            .write_all(request.as_bytes())
            .await
            .expect("the handshake");
        let mut sock = Self {
            socket,
            buf: Vec::new(),
        };
        while !sock.buf.windows(4).any(|window| window == b"\r\n\r\n") {
            sock.read_some().await;
        }
        let at = sock
            .buf
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("the upgrade headers")
            + 4;
        let head = String::from_utf8_lossy(&sock.buf[..at]).into_owned();
        assert!(head.starts_with("HTTP/1.1 101"), "{head}");
        sock.buf.drain(..at);
        sock
    }

    async fn read_some(&mut self) {
        let mut tmp = [0u8; 2048];
        let read = tokio::time::timeout(Duration::from_secs(5), self.socket.read(&mut tmp))
            .await
            .expect("the socket answers")
            .expect("read");
        assert!(read > 0, "the socket closed");
        self.buf.extend_from_slice(&tmp[..read]);
    }

    async fn send(&mut self, opcode: u8, payload: &[u8]) {
        let frame = client_frame(opcode, payload);
        self.socket.write_all(&frame).await.expect("send a frame");
    }

    async fn send_quiet(&mut self, opcode: u8, payload: &[u8]) -> bool {
        let frame = client_frame(opcode, payload);
        self.socket.write_all(&frame).await.is_ok()
    }

    async fn next_data(&mut self) -> Option<Vec<u8>> {
        loop {
            if let Some(frame) = take_frame(&self.buf) {
                self.buf.drain(..frame.consumed);
                if frame.opcode == 1 || frame.opcode == 2 {
                    return Some(frame.payload);
                }
                if frame.opcode == 8 {
                    return None;
                }
                continue;
            }
            self.read_some().await;
        }
    }

    async fn until(&mut self, needle: &[u8]) -> Vec<u8> {
        let mut data = Vec::new();
        let reading = async {
            while !data.windows(needle.len()).any(|window| window == needle) {
                match self.next_data().await {
                    Some(chunk) => data.extend(chunk),
                    None => break,
                }
            }
        };
        tokio::time::timeout(Duration::from_secs(5), reading)
            .await
            .expect("the terminal answers");
        data
    }

    async fn collect_for(&mut self, budget: Duration) -> Vec<u8> {
        let mut data = Vec::new();
        let deadline = tokio::time::Instant::now() + budget;
        while tokio::time::Instant::now() < deadline {
            let left = deadline.saturating_duration_since(tokio::time::Instant::now());
            let mut tmp = [0u8; 2048];
            match tokio::time::timeout(left, self.socket.read(&mut tmp)).await {
                Ok(Ok(0)) | Err(_) | Ok(Err(_)) => break,
                Ok(Ok(n)) => self.buf.extend_from_slice(&tmp[..n]),
            }
            while let Some(frame) = take_frame(&self.buf) {
                self.buf.drain(..frame.consumed);
                if frame.opcode == 1 || frame.opcode == 2 {
                    data.extend(frame.payload);
                }
            }
        }
        data
    }
}

#[tokio::test]
async fn the_cam_list_keeps_addresses_on_the_host() {
    let dir = TempDir::new("pages-cams");
    let panel = panel_in(&dir, vec![Cam::new("den", "Den", "10.87.0.21")], None, true);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/cams",
        Channel::Lan,
        None,
        Some(&browser()),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        json_body(&body),
        json!({"cams": [{"id": "den", "name": "Den"}], "error": null})
    );
    assert!(!text(&body).contains("10.87"));
}

#[tokio::test]
async fn a_cam_added_to_the_file_shows_up_without_a_restart() {
    let dir = TempDir::new("pages-added");
    let path = dir.path().join("cams.json");
    let panel = panel_in(&dir, Vec::new(), Some(path.clone()), true);
    let cookie = browser();
    let (_, _, body) = send(
        &panel,
        "GET",
        "/api/cams",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(json_body(&body)["cams"], json!([]));
    write_cams(
        &path,
        &json!({"cams": [{"id": "den", "name": "Den", "address": "10.87.0.21"}]}),
    );
    let (_, _, body) = send(
        &panel,
        "GET",
        "/api/cams",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    let ids: Vec<Value> = json_body(&body)["cams"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|cam| cam["id"].clone())
        .collect();
    assert_eq!(ids, vec![json!("den")]);
}

#[tokio::test]
async fn settings_saves_cameras_and_hides_addresses_everywhere_else() {
    let dir = TempDir::new("pages-settings");
    let path = dir.path().join("cams.json");
    write_cams(
        &path,
        &json!({"cams": [{"id": "den", "name": "Den", "address": "10.87.0.21"}]}),
    );
    let panel = panel_in(&dir, Vec::new(), Some(path.clone()), true);
    let cookie = browser();

    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/settings/cameras",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        json_body(&body),
        json!({"title": "Cameras", "cams": [{"id": "den", "name": "Den", "address": "10.87.0.21"}], "error": null})
    );
    let (_, _, page) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert!(text(&page).contains("<strong>Cameras</strong>"));

    let bad =
        json!({"title": "Yard", "cams": [{"id": "den", "name": "Den", "address": "192.168.1.9"}]});
    let (status, _, body) = send(
        &panel,
        "PUT",
        "/api/settings/cameras",
        Channel::Lan,
        None,
        Some(&cookie),
        bad.to_string().as_bytes(),
    )
    .await;
    assert_eq!(status, 400);
    assert!(text(&body).contains("must be a node on"));
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
    assert_eq!(saved["cams"][0]["address"], "10.87.0.21");

    let extra = json!({"title": "A & B", "extra": true, "cams": [{"id": "porch", "name": "Porch", "address": "10.87.0.22"}]});
    let (status, _, body) = send(
        &panel,
        "PUT",
        "/api/settings/cameras",
        Channel::Lan,
        None,
        Some(&cookie),
        extra.to_string().as_bytes(),
    )
    .await;
    assert_eq!(status, 400);
    assert!(text(&body).contains("unknown fields"));

    let good = json!({"title": "A & B", "cams": [{"id": "porch", "name": "Porch", "address": "10.87.0.22"}]});
    let (status, _, body) = send(
        &panel,
        "PUT",
        "/api/settings/cameras",
        Channel::Lan,
        None,
        Some(&cookie),
        good.to_string().as_bytes(),
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    let saved = json_body(&body);
    assert_eq!(saved["title"], "A & B");
    assert_eq!(
        saved["cams"],
        json!([{"id": "porch", "name": "Porch", "address": "10.87.0.22"}])
    );

    let (_, _, body) = send(
        &panel,
        "GET",
        "/api/cams",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(
        json_body(&body)["cams"],
        json!([{"id": "porch", "name": "Porch"}])
    );
    assert!(!text(&body).contains("10.87"));
    let (_, _, page) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert!(text(&page).contains("<strong>A &amp; B</strong>"));
    assert!(!text(&page).contains("<strong>A & B</strong>"));
    let (_, _, page) = send(
        &panel,
        "GET",
        "/cams",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert!(text(&page).contains("<h1>A &amp; B</h1>"));

    let both = json!({
        "title": "A & B",
        "cams": [
            {"id": "porch", "name": "Porch", "address": "10.87.0.22"},
            {"id": "yard", "name": "Yard", "address": "10.87.0.24", "place": "exterior"},
            {"id": "bench", "name": "Bench", "address": "10.87.0.21", "place": "printer"}
        ]
    });
    let (status, _, body) = send(
        &panel,
        "PUT",
        "/api/settings/cameras",
        Channel::Lan,
        None,
        Some(&cookie),
        both.to_string().as_bytes(),
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(
        json_body(&body)["cams"],
        json!([
            {"id": "porch", "name": "Porch", "address": "10.87.0.22"},
            {"id": "yard", "name": "Yard", "address": "10.87.0.24", "place": "exterior"},
            {"id": "bench", "name": "Bench", "address": "10.87.0.21", "place": "printer"}
        ])
    );
    let stored: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
    assert!(stored["cams"][0].get("place").is_none());
    assert_eq!(stored["cams"][1]["place"], "exterior");
    assert_eq!(stored["cams"][2]["place"], "printer");
    let (_, _, body) = send(
        &panel,
        "GET",
        "/api/cams",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(
        json_body(&body)["cams"],
        json!([
            {"id": "porch", "name": "Porch"},
            {"id": "yard", "name": "Yard", "place": "exterior"},
            {"id": "bench", "name": "Bench", "place": "printer"}
        ])
    );
    assert!(!text(&body).contains("10.87"));
}

#[tokio::test]
async fn logout_clears_the_cookie() {
    let dir = TempDir::new("pages-logout");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let (status, headers, _) = send(
        &panel,
        "POST",
        "/logout",
        Channel::Lan,
        None,
        Some(&browser()),
        b"",
    )
    .await;
    assert_eq!(status, 303);
    assert_eq!(
        headers.get(header::LOCATION).map(|v| v.as_bytes()),
        Some(&b"/login"[..])
    );
    let cleared = headers
        .get(header::SET_COOKIE)
        .expect("a Set-Cookie")
        .to_str()
        .expect("ASCII")
        .to_owned();
    assert!(cleared.starts_with("tallow_panel="));
    assert!(cleared.contains("Max-Age=0"));
}

/// A fake cam on 127.0.0.1 that serves the stream the way the ESPHome camera does: one
/// socket per viewer, a Content-Length on every part. It counts connections and the
/// sockets still open, so a test can see when the panel dials or hangs up.
struct FakeCam {
    port: u16,
    connections: Arc<AtomicUsize>,
    open: Arc<AtomicUsize>,
}

async fn fake_cam() -> FakeCam {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the fake cam");
    let port = listener.local_addr().expect("address").port();
    let connections = Arc::new(AtomicUsize::new(0));
    let open = Arc::new(AtomicUsize::new(0));
    let (counted, alive) = (connections.clone(), open.clone());
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            counted.fetch_add(1, Ordering::SeqCst);
            alive.fetch_add(1, Ordering::SeqCst);
            let alive = alive.clone();
            tokio::spawn(async move {
                serve_cam(&mut socket).await;
                alive.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    FakeCam {
        port,
        connections,
        open,
    }
}

async fn serve_cam(socket: &mut TcpStream) {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        match socket.read(&mut byte).await {
            Ok(1) => head.push(byte[0]),
            _ => return,
        }
        if head.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let boundary = "123456789";
    let start = format!("HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace;boundary={boundary}\r\n\r\n--{boundary}\r\n");
    if socket.write_all(start.as_bytes()).await.is_err() {
        return;
    }
    for number in 1u32..=u32::MAX {
        let jpeg = [
            &b"\xff\xd8"[..],
            format!("{number:04}").as_bytes(),
            &b"\xff\xd9"[..],
        ]
        .concat();
        let mut frame = format!(
            "Content-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
            jpeg.len()
        )
        .into_bytes();
        frame.extend(jpeg);
        frame.extend(format!("\r\n--{boundary}\r\n").into_bytes());
        if socket.write_all(&frame).await.is_err() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// The panel on a real socket at 127.0.0.1, so a stream body can be read as it arrives.
async fn serve_panel(panel: Arc<Panel>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the panel");
    let addr = listener.local_addr().expect("address");
    let app = routes::router(panel, Channel::Lan);
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    addr
}

async fn open_stream(addr: SocketAddr, path: &str, cookie: &str) -> TcpStream {
    let mut socket = TcpStream::connect(addr)
        .await
        .expect("connect to the panel");
    let request =
        format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: tallow_panel={cookie}\r\n\r\n");
    socket
        .write_all(request.as_bytes())
        .await
        .expect("send the request");
    socket
}

fn count_jpegs(bytes: &[u8]) -> usize {
    bytes
        .windows(2)
        .filter(|pair| *pair == [0xff, 0xd9])
        .count()
}

/// Reads the response until it holds `frames` whole JPEGs. Returns the head and the body read so far.
async fn read_frames(socket: &mut TcpStream, frames: usize) -> Vec<u8> {
    let mut seen = Vec::new();
    let mut buffer = [0u8; 4096];
    let reading = async {
        while count_jpegs(&seen) < frames {
            let read = socket.read(&mut buffer).await.expect("read the stream");
            assert!(read > 0, "the stream ended before {frames} frames");
            seen.extend_from_slice(&buffer[..read]);
        }
    };
    tokio::time::timeout(Duration::from_secs(5), reading)
        .await
        .expect("the frames arrive in time");
    seen
}

/// Waits until the hub counts `expected` viewers, or fails after three seconds.
async fn wait_for_viewers(panel: &Panel, cam: &Cam, expected: usize) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    while panel.hubs.watching(cam) != expected {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the hub never counted {expected} viewers"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn status_asks_the_node_and_never_the_camera_port_of_a_streaming_cam() {
    let fake = fake_cam().await;
    let dead = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let dead_port = dead.local_addr().expect("address").port();
    drop(dead);
    let up = Cam::new("up", "Up", "127.0.0.1").with_ports(fake.port, fake.port);
    let down = Cam::new("down", "Down", "127.0.0.1").with_ports(dead_port, dead_port);
    let dir = TempDir::new("pages-status");
    let panel = panel_in(&dir, vec![up.clone(), down], None, true);
    let cookie = browser();

    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/cams/status",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        json_body(&body),
        json!({"up": {"online": true, "viewers": 0}, "down": {"online": false, "viewers": 0}})
    );
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(fake.open.load(Ordering::SeqCst), 0, "the probe hangs up");

    let addr = serve_panel(panel.clone()).await;
    let mut viewer = open_stream(addr, "/cams/up/stream", &cookie).await;
    read_frames(&mut viewer, 1).await;
    let before = fake.connections.load(Ordering::SeqCst);
    let (_, _, body) = send(
        &panel,
        "GET",
        "/api/cams/status",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(
        json_body(&body)["up"],
        json!({"online": true, "viewers": 1})
    );
    assert_eq!(
        fake.connections.load(Ordering::SeqCst),
        before,
        "a streaming cam is not dialled again"
    );
    drop(viewer);
    wait_for_viewers(&panel, &up, 0).await;
}

#[tokio::test]
async fn a_viewer_gets_whole_frames_and_leaves_the_hub_when_it_goes() {
    let fake = fake_cam().await;
    let cam = Cam::new("den", "Den", "127.0.0.1").with_ports(fake.port, fake.port);
    let dir = TempDir::new("stream");
    let panel = panel_in(&dir, vec![cam.clone()], None, true);
    let addr = serve_panel(panel.clone()).await;
    let mut viewer = open_stream(addr, "/cams/den/stream", &browser()).await;
    let seen = read_frames(&mut viewer, 2).await;
    let head = text(&seen).to_ascii_lowercase();
    assert!(
        head.contains("content-type: multipart/x-mixed-replace; boundary=tallow\r\n"),
        "{head}"
    );
    assert!(head.contains("cache-control: no-store\r\n"), "{head}");
    assert!(
        head.contains("x-content-type-options: nosniff\r\n"),
        "{head}"
    );
    let body = &seen[seen
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("a head")
        + 4..];
    assert!(
        text(body).contains("Content-Type: image/jpeg"),
        "a whole part is sent"
    );
    wait_for_viewers(&panel, &cam, 1).await;
    drop(viewer);
    wait_for_viewers(&panel, &cam, 0).await;
}

// TokenDoorTest

#[test]
fn the_token_file_is_mode_0600_and_the_lanes_do_not_cross() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("token-door");
    let path = dir.path().join("agents.json");
    write_agents(&path, &[("hermes", HERMES, ALL)]);
    let mode = std::fs::metadata(&path).expect("stat").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let stored = load_agents(&path).expect("a readable agents file");
    let browser = browser();
    assert_eq!(
        authenticate(
            Channel::Lan,
            Some(format!("Bearer {HERMES}").as_bytes()),
            Some(browser.as_bytes()),
            &browser,
            &stored
        ),
        None
    );
    assert_eq!(
        authenticate(
            Channel::Agent,
            None,
            Some(browser.as_bytes()),
            &browser,
            &stored
        ),
        None
    );
    let actor = authenticate(
        Channel::Agent,
        Some(format!("Bearer {HERMES}").as_bytes()),
        None,
        &browser,
        &stored,
    )
    .expect("the bearer is an agent");
    assert_eq!(actor.actor, "hermes");
    assert_eq!(
        actor.scopes,
        ALL.iter()
            .map(|scope| (*scope).to_owned())
            .collect::<Vec<_>>()
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).expect("chmod");
    let refused = load_agents(&path).expect_err("a loose file is refused");
    assert_eq!(refused.class, "PermissionError");
}

#[tokio::test]
async fn http_rejects_a_bearer_on_the_lan_and_a_cookie_on_the_socket() {
    let dir = TempDir::new("token-http");
    let agents = dir.path().join("agents.json");
    write_agents(
        &agents,
        &[("hermes", HERMES, ALL), ("reader", READER, READ_ONLY)],
    );
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();

    let (status, _, _) = send(
        &panel,
        "GET",
        "/api/state",
        Channel::Lan,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 401, "a bearer alone on the LAN");
    let (status, _, _) = send(
        &panel,
        "GET",
        "/api/state",
        Channel::Agent,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 401, "a cookie on the socket");
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/state",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(text(&body).contains(r#""device":"h7020""#));
    let (status, _, _) = send(
        &panel,
        "GET",
        "/api/manifest",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 404);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/manifest",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let manifest = text(&body);
    assert!(manifest.contains("Sunset Glow"));
    assert!(manifest.contains("raw_frames"));
    assert!(!manifest.contains(HERMES));

    let saved =
        json!({"id": "walk", "name": "Walk", "kind": "scene", "scene": {"name": "Sunset Glow"}});
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/patterns",
        Channel::Agent,
        Some(HERMES),
        None,
        saved.to_string().as_bytes(),
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    let schedule =
        json!({"id": "evening", "days": ["wed"], "time": "19:30", "action": {"pattern": "walk"}});
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/schedules",
        Channel::Agent,
        Some(HERMES),
        None,
        schedule.to_string().as_bytes(),
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));

    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/scene",
        Channel::Agent,
        Some(READER),
        None,
        b"{}",
    )
    .await;
    assert_eq!(status, 403);
    assert_eq!(body, br#"{"detail":"missing scope"}"#);

    let audit = std::fs::read_to_string(dir.path().join("data").join("audit.jsonl"))
        .expect("the audit log");
    assert!(audit.contains("hermes"));
    assert!(!audit.contains(HERMES));

    panel
        .limiter
        .lock()
        .expect("the limiter")
        .fill(std::time::Instant::now());
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/power",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"on":false}"#,
    )
    .await;
    assert_eq!(status, 429);
    assert_eq!(body, br#"{"detail":"slow down"}"#);
}

// LightAwayTest: the panel stays up when the light is not there. The retry belongs to T3.7.

#[tokio::test]
async fn the_panel_stays_up_when_the_light_does_not_answer() {
    let dir = TempDir::new("light-away");
    let panel = panel_in(&dir, Vec::new(), None, false);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/state",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let state = json_body(&body);
    assert_eq!(state["connected"], false);
    assert_eq!(state["note"], PHONE_HOME);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/lights",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(text(&body).contains("phones home"));
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/power",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"on":true}"#,
    )
    .await;
    assert_eq!(status, 503);
    assert_eq!(body, br#"{"detail":"disconnected"}"#);
    let (status, _, _) = send(
        &panel,
        "POST",
        "/api/scene",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"name":"Sunset Glow"}"#,
    )
    .await;
    assert_eq!(status, 503);
}

// Routing and login: the contract's cases, in process.

#[tokio::test]
async fn unknown_paths_and_wrong_methods_answer_as_fastapi_does() {
    let dir = TempDir::new("routing");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/no-such-page",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(body, br#"{"detail":"Not Found"}"#);
    let (status, _, body) = send(
        &panel,
        "DELETE",
        "/api/state",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 405);
    assert_eq!(body, br#"{"detail":"Method Not Allowed"}"#);
    let (status, _, _) = send(&panel, "HEAD", "/panel.css", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 405);
    let (status, headers, _) = send(&panel, "GET", "/lights/", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 307);
    assert!(headers
        .get(header::LOCATION)
        .is_some_and(|v| v.as_bytes().ends_with(b"/lights")));
}

#[tokio::test]
async fn the_css_is_served_as_css_without_a_login() {
    let dir = TempDir::new("css");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let (status, headers, body) =
        send(&panel, "GET", "/panel.css", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 200);
    assert_eq!(
        headers.get(header::CONTENT_TYPE).map(|v| v.as_bytes()),
        Some(&b"text/css; charset=utf-8"[..])
    );
    assert_eq!(
        headers.get(header::CACHE_CONTROL).map(|v| v.as_bytes()),
        Some(&b"no-cache"[..])
    );
    assert!(text(&body).contains("--bg: #14120f;"));
}

#[tokio::test]
async fn login_checks_the_password_and_sets_the_same_cookie_as_python() {
    let dir = TempDir::new("login");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let (status, headers, _) = send(
        &panel,
        "POST",
        "/login",
        Channel::Lan,
        None,
        None,
        b"password=wrong",
    )
    .await;
    assert_eq!(status, 303);
    assert_eq!(
        headers.get(header::LOCATION).map(|v| v.as_bytes()),
        Some(&b"/login?error=1"[..])
    );
    assert!(headers.get(header::SET_COOKIE).is_none());

    let (status, _, body) = send(&panel, "POST", "/login", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 422);
    let detail = json_body(&body);
    assert_eq!(detail["detail"][0]["loc"], json!(["body", "password"]));

    let (status, headers, _) = send(
        &panel,
        "POST",
        "/login",
        Channel::Lan,
        None,
        None,
        b"password=secret",
    )
    .await;
    assert_eq!(status, 303);
    assert_eq!(
        headers.get(header::LOCATION).map(|v| v.as_bytes()),
        Some(&b"/"[..])
    );
    let cookie = headers
        .get(header::SET_COOKIE)
        .expect("a cookie")
        .to_str()
        .expect("ASCII");
    assert_eq!(
        cookie,
        format!(
            "tallow_panel={}; Max-Age=2592000; Path=/; HttpOnly; SameSite=Strict",
            browser()
        )
    );
}

#[tokio::test]
async fn a_body_is_read_as_json_whatever_the_content_type_says() {
    let dir = TempDir::new("body");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/power",
        Channel::Lan,
        None,
        Some(&cookie),
        b"not-json",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body, br#"{"detail":"body must be JSON"}"#);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/power",
        Channel::Lan,
        None,
        Some(&cookie),
        b"[]",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body, br#"{"detail":"body must be an object"}"#);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/power",
        Channel::Lan,
        None,
        Some(&cookie),
        b"{\"on\":\"\xff\"}",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body, br#"{"detail":"body must be JSON"}"#);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/power",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"on":false}"#,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(json_body(&body)["state"]["mode"], "off");
}

#[tokio::test]
async fn a_scene_speed_must_be_a_whole_number_and_a_refusal_changes_nothing() {
    let dir = TempDir::new("scene");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let before = panel.light.snapshot();
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/scene",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"name":"Sunset Glow","speed":"fast"}"#,
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body, br#"{"detail":"scene speed must be an integer"}"#);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/scene",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"name":"Sunset Glow","speed":99}"#,
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body, br#"{"detail":"scene speed index 99 outside 0..2"}"#);
    assert_eq!(panel.light.snapshot(), before);
}

// Helpers the port depends on: the cookie reader, constant-time compare, and the note on the page.

#[test]
fn a_secret_compares_every_byte_and_its_length() {
    assert!(secret_eq(b"abc", b"abc"));
    assert!(secret_eq(b"", b""));
    assert!(!secret_eq(b"abc", b"abd"));
    assert!(!secret_eq(b"abc", b"ab"));
    assert!(!secret_eq(b"ab", b"abc"));
    assert!(!secret_eq(b"", b"a"));
}

#[test]
fn the_cookie_is_read_the_way_starlette_reads_it() {
    assert_eq!(
        cookie_value(b"a=1; tallow_panel=xyz", "tallow_panel"),
        Some(&b"xyz"[..])
    );
    assert_eq!(
        cookie_value(b"tallow_panel=\"q\"", "tallow_panel"),
        Some(&b"q"[..])
    );
    assert_eq!(
        cookie_value(b"tallow_panel=first; tallow_panel=last", "tallow_panel"),
        Some(&b"last"[..])
    );
    assert_eq!(cookie_value(b"other=1", "tallow_panel"), None);
    assert_eq!(
        cookie_value(b"tallow_panel=", "tallow_panel"),
        Some(&b""[..])
    );
}

// Startup refusals. Each one is decided before any file is read.

#[test]
fn the_flags_that_need_preview_refuse_without_it_with_the_python_words() {
    let password = super::setup::Args {
        password_file: Some(PathBuf::from("/nonexistent/tallowd-test-password")),
        ..Default::default()
    };
    assert_eq!(
        super::start(password).expect_err("refused"),
        "--password-file needs --preview. The real panel reads secrets/panel/password."
    );
    let data = super::setup::Args {
        data_dir: Some(PathBuf::from("/nonexistent/tallowd-test-data")),
        ..Default::default()
    };
    assert_eq!(
        super::start(data).expect_err("refused"),
        "--data-dir and --agents-file need --preview. The real panel uses data/panel and secrets/panel."
    );
}

#[test]
fn a_preview_without_a_password_file_refuses_and_reads_no_secret() {
    let args = super::setup::Args {
        preview: true,
        ..Default::default()
    };
    let message = super::start(args).expect_err("refused");
    assert!(
        message.starts_with("--preview needs --password-file."),
        "{message}"
    );
}

/// A stand-in for tools/slice_stl.py: same arguments, canned JSON. It is plain `sh`, so the
/// tests need neither a slicer nor Python in the build container.
const STUB_TOOL: &str = r#"
stl="$1"; shift
mode=slice; out=; name=; sent=false
while [ $# -gt 0 ]; do
  case "$1" in
    --upload) mode=upload ;;
    --out) shift; out="$1" ;;
    --name=*) name="${1#--name=}" ;;
    --send) sent=true ;;
  esac
  shift
done
if [ "$mode" = upload ]; then
  base=$(basename "$stl")
  case "$base" in
    good*) echo "{\"ok\": true, \"gcode\": \"$stl\", \"errors\": [], \"warnings\": [], \"stats\": {\"uploaded_as\": \"$base\"}}" ;;
    *) echo "{\"ok\": false, \"gcode\": \"$stl\", \"errors\": [\"bad file\"], \"warnings\": [], \"stats\": {}}" ;;
  esac
else
  stem=$(printf '%s' "${name%.*}" | tr -c 'A-Za-z0-9._-' '_' | tr -s '_')
  mkdir -p "$out"
  path="$out/good-$stem.gcode"
  echo "; gcode" > "$path"
  bytes=$(wc -c < "$stl" | tr -d ' ')
  echo "{\"ok\": true, \"gcode\": \"$path\", \"errors\": [], \"warnings\": [], \"stats\": {\"layers\": 3, \"sent\": $sent, \"stl_bytes\": $bytes}}"
fi
"#;

fn slicing_panel(dir: &TempDir) -> Arc<Panel> {
    let script = dir.path().join("stub_tool.sh");
    std::fs::write(&script, STUB_TOOL).expect("write the stub tool");
    let mut panel = panel_in(dir, Vec::new(), None, true);
    Arc::get_mut(&mut panel).expect("one owner").slicer = Some(Arc::new(
        super::slicer::Slicer::new(PathBuf::from("sh"), script, &dir.path().join("slicer")),
    ));
    panel
}

/// POST raw bytes with an explicit content type, as the Slice page does.
async fn upload(
    panel: &Arc<Panel>,
    path: &str,
    channel: Channel,
    cookie: Option<&str>,
    content_type: &str,
    body: &[u8],
) -> (u16, Vec<u8>) {
    let mut builder = Request::builder()
        .method("POST")
        .uri(path)
        .header(header::CONTENT_TYPE, content_type);
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, format!("tallow_panel={cookie}"));
    }
    let request = builder
        .body(Body::from(body.to_vec()))
        .expect("a valid request");
    let response = routes::router(panel.clone(), channel)
        .oneshot(request)
        .await
        .expect("the router does not fail");
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a finished body");
    (status, bytes.to_vec())
}

#[tokio::test]
async fn the_slice_page_needs_a_login_and_the_agent_socket_never_sees_it() {
    let dir = TempDir::new("slice-page");
    let panel = slicing_panel(&dir);
    let cookie = browser();
    let (status, headers, _) = send(&panel, "GET", "/slice", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 303);
    assert_eq!(
        headers.get(header::LOCATION).map(|v| v.as_bytes()),
        Some(&b"/login"[..])
    );
    let (status, _, body) = send(
        &panel,
        "GET",
        "/slice",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(text(&body).contains("Drop an STL"));
    let (status, _, menu) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert_eq!(status, 200);
    assert!(text(&menu).contains(r#"href="/slice""#));
    let agents = dir.path().join("agents.json");
    write_agents(&agents, &[("hermes", HERMES, ALL)]);
    for path in ["/slice", "/api/slice/files", "/slice/files/x.gcode"] {
        let (status, _, body) =
            send(&panel, "GET", path, Channel::Agent, Some(HERMES), None, b"").await;
        assert_eq!(status, 404, "{path}");
        assert_eq!(body, br#"{"detail":"not found"}"#, "{path}");
    }
    let (status, body) = upload(
        &panel,
        "/api/slice?name=a.stl",
        Channel::Agent,
        None,
        "application/octet-stream",
        b"x",
    )
    .await;
    assert_eq!(status, 404, "{}", text(&body));
}

#[tokio::test]
async fn an_stl_is_sliced_listed_downloaded_and_sent() {
    let dir = TempDir::new("slice-flow");
    let panel = slicing_panel(&dir);
    let cookie = browser();
    let stl = vec![7u8; 1234];

    let (status, body) = upload(
        &panel,
        "/api/slice?name=My%20Part%20v2.STL&send=1",
        Channel::Lan,
        Some(&cookie),
        "application/octet-stream",
        &stl,
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    let result = json_body(&body);
    assert_eq!(result["ok"], true);
    assert_eq!(result["stats"]["stl_bytes"], 1234);
    assert_eq!(result["stats"]["sent"], true);
    let file = result["file"].as_str().expect("a file name").to_owned();
    assert_eq!(file, "good-My_Part_v2.gcode");
    assert_eq!(result["download"], format!("/slice/files/{file}"));
    let leftovers: Vec<_> = std::fs::read_dir(dir.path().join("slicer/in"))
        .expect("the upload folder")
        .collect();
    assert!(
        leftovers.is_empty(),
        "the uploaded STL is deleted after the run"
    );

    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/slice/files",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(json_body(&body)["files"][0]["name"], file);

    let (status, headers, body) = send(
        &panel,
        "GET",
        &format!("/slice/files/{file}"),
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(text(&body), "; gcode\n");
    assert!(headers
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("attachment")));

    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/slice/send",
        Channel::Lan,
        None,
        Some(&cookie),
        json!({"name": file}).to_string().as_bytes(),
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(json_body(&body)["ok"], true);
    assert_eq!(json_body(&body)["stats"]["uploaded_as"], file);
}

#[tokio::test]
async fn slice_requests_are_refused_unless_they_are_what_the_page_sends() {
    let dir = TempDir::new("slice-refuse");
    let panel = slicing_panel(&dir);
    let cookie = browser();
    let ok_type = "application/octet-stream";
    let (status, _) = upload(
        &panel,
        "/api/slice?name=a.stl",
        Channel::Lan,
        None,
        ok_type,
        b"x",
    )
    .await;
    assert_eq!(status, 401, "no cookie");
    let (status, _) = upload(
        &panel,
        "/api/slice?name=a.stl",
        Channel::Lan,
        Some(&cookie),
        "text/plain",
        b"x",
    )
    .await;
    assert_eq!(status, 415, "a form post cannot send this");
    let (status, _) = upload(
        &panel,
        "/api/slice?name=a.txt",
        Channel::Lan,
        Some(&cookie),
        ok_type,
        b"x",
    )
    .await;
    assert_eq!(status, 400, "only .stl");
    let (status, _) = upload(
        &panel,
        "/api/slice",
        Channel::Lan,
        Some(&cookie),
        ok_type,
        b"x",
    )
    .await;
    assert_eq!(status, 400, "a name is required");

    // Nothing but names this page made can be downloaded or sent.
    for name in [
        "notes.txt",
        "..%2Fsecret.gcode",
        "%2E%2E%2Fx.gcode",
        ".hidden.gcode",
        "missing.gcode",
    ] {
        let (status, _, _) = send(
            &panel,
            "GET",
            &format!("/slice/files/{name}"),
            Channel::Lan,
            None,
            Some(&cookie),
            b"",
        )
        .await;
        assert_eq!(status, 404, "{name}");
    }
    for body in [
        json!({"name": "../x.gcode"}),
        json!({"name": "missing.gcode"}),
    ] {
        let (status, _, _) = send(
            &panel,
            "POST",
            "/api/slice/send",
            Channel::Lan,
            None,
            Some(&cookie),
            body.to_string().as_bytes(),
        )
        .await;
        assert_eq!(status, 404, "{body}");
    }
    let (status, _, _) = send(
        &panel,
        "POST",
        "/api/slice/send",
        Channel::Lan,
        None,
        Some(&cookie),
        json!({"name": "a.gcode", "print": true})
            .to_string()
            .as_bytes(),
    )
    .await;
    assert_eq!(status, 400, "no extra fields, and no print field exists");
    let (status, _, _) = send(
        &panel,
        "GET",
        "/api/slice",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 405);
}

#[tokio::test]
async fn a_panel_without_a_slicer_says_so() {
    let dir = TempDir::new("slice-none");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, body) = upload(
        &panel,
        "/api/slice?name=a.stl",
        Channel::Lan,
        Some(&cookie),
        "application/octet-stream",
        b"x",
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(json_body(&body)["detail"], "slicing is not set up");
}

#[tokio::test]
async fn the_radio_page_and_its_routes_need_a_login_and_stay_off_the_socket() {
    let dir = TempDir::new("sdr-auth");
    let panel = panel_in(&dir, Vec::new(), None, true);
    for (method, path, body) in [
        ("GET", "/api/sdr/status", &b""[..]),
        (
            "POST",
            "/api/sdr/scan",
            &br#"{"start_mhz":88,"stop_mhz":108}"#[..],
        ),
        ("POST", "/api/sdr/analyze", &br#"{"freq_mhz":433.92}"#[..]),
        ("POST", "/api/sdr/adsb", &br#"{"seconds":10}"#[..]),
        ("POST", "/api/sdr/decode", &br#"{"freq_mhz":433.92}"#[..]),
        ("GET", "/sdr/iq?freq_hz=101100000", &b""[..]),
        ("GET", "/vendor/radioreceiver.js", &b""[..]),
    ] {
        let (status, _, _) = send(&panel, method, path, Channel::Lan, None, None, body).await;
        assert_eq!(status, 401, "{method} {path} without a login");
        let (status, _, _) = send(&panel, method, path, Channel::Agent, None, None, body).await;
        assert_eq!(status, 404, "{method} {path} on the agent socket");
    }
    let (status, headers, _) = send(&panel, "GET", "/sdr", Channel::Lan, None, None, b"").await;
    assert_eq!(
        status, 303,
        "the page sends a logged-out visitor to the login"
    );
    assert!(headers.get(header::LOCATION).is_some());
}

#[tokio::test]
async fn a_panel_without_a_radio_link_says_so_and_still_serves_the_page() {
    let dir = TempDir::new("sdr-none");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/sdr",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains("<radioreceiver-main>") && page.contains("/vendor/radioreceiver.js"));
    let (status, headers, body) = send(
        &panel,
        "GET",
        "/vendor/radioreceiver.js",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(headers[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("application/javascript"));
    assert!(body.len() > 100_000, "the receiver bundle is embedded");
    for (method, path, body) in [
        ("GET", "/api/sdr/status", &b""[..]),
        ("POST", "/api/sdr/analyze", &br#"{"freq_mhz":433.92}"#[..]),
        ("GET", "/sdr/iq?freq_hz=101100000&rate=1024000", &b""[..]),
    ] {
        let (status, _, reply) = send(
            &panel,
            method,
            path,
            Channel::Lan,
            None,
            Some(&cookie),
            body,
        )
        .await;
        assert_eq!(status, 404, "{method} {path}");
        assert!(json_body(&reply)["detail"]
            .as_str()
            .unwrap()
            .contains("not set up"));
    }
}

#[tokio::test]
async fn the_radio_menu_tile_is_on_the_menu() {
    let dir = TempDir::new("sdr-menu");
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, body) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert_eq!(status, 200);
    assert!(text(&body).contains(r#"href="/sdr""#));
}

const SOUNDBAR_STUB: &str = r#"
printf '%s\n' '{"ok":true,"volume":20,"mute":false,"input":2,"dialog":3,"play":0}'
while IFS= read -r line; do
  case "$line" in
    status) printf '%s\n' '{"ok":true,"volume":20,"mute":false,"input":2,"dialog":3,"play":0}' ;;
    "volume up") printf '%s\n' '{"ok":true,"volume":21,"mute":false,"input":2,"dialog":3,"play":0}' ;;
    "input 1") printf '%s\n' '{"ok":true,"volume":20,"mute":false,"input":1,"dialog":3,"play":0}' ;;
    *) printf '%s\n' '{"ok":false,"error":"bad command"}' ;;
  esac
done
"#;

fn soundbar_panel(dir: &TempDir) -> Arc<Panel> {
    let script = dir.path().join("soundbar_stub.sh");
    std::fs::write(&script, SOUNDBAR_STUB).expect("write the stub");
    let mut panel = panel_in(dir, Vec::new(), None, true);
    Arc::get_mut(&mut panel).expect("one owner").soundbar =
        Some(Arc::new(super::soundbar::Soundbar::new(
            PathBuf::from("stdbuf"),
            vec![
                "-oL".to_owned(),
                "sh".to_owned(),
                script.to_string_lossy().into_owned(),
            ],
        )));
    panel
}

#[tokio::test]
async fn the_soundbar_page_steps_volume_and_refuses_a_guessed_input() {
    let dir = TempDir::new("soundbar");
    let panel = soundbar_panel(&dir);
    let cookie = browser();
    let (status, headers, _) =
        send(&panel, "GET", "/soundbar", Channel::Lan, None, None, b"").await;
    assert_eq!(status, 303);
    assert_eq!(
        headers.get(header::LOCATION).map(|v| v.as_bytes()),
        Some(&b"/login"[..])
    );
    let (status, _, body) = send(
        &panel,
        "GET",
        "/soundbar",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    assert!(text(&body).contains("<title>Soundbar</title>"));
    assert!(text(&body).contains("Off, Low, Medium, High") || text(&body).contains("Dialog"));
    assert!(!text(&body).contains("innerHTML"));
    let (status, _, menu) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert_eq!(status, 200);
    assert!(text(&menu).contains(r#"href="/soundbar""#));
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/soundbar",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 404, "{}", text(&body));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/soundbar",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(json_body(&body)["volume"], 20);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/soundbar",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"volume":"up"}"#,
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(json_body(&body)["volume"], 21);
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/soundbar",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"input":4}"#,
    )
    .await;
    assert_eq!(status, 400, "{}", text(&body));
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/soundbar",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"input":1}"#,
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(json_body(&body)["input"], 1);
}

#[tokio::test]
async fn a_closed_soundbar_link_is_started_again() {
    let dir = TempDir::new("soundbar-reconnect");
    let script = dir.path().join("once.sh");
    std::fs::write(
        &script,
        "#!/bin/sh\nprintf '%s\\n' '{\"ok\":true,\"volume\":7,\"mute\":false}'\nread -r line\n",
    )
    .expect("write the stub");
    let bar = super::soundbar::Soundbar::new(
        PathBuf::from("stdbuf"),
        vec![
            "-oL".to_owned(),
            "sh".to_owned(),
            script.to_string_lossy().into_owned(),
        ],
    );
    let first = bar.call("status").await.expect("first greeting");
    assert_eq!(first["volume"], 7);
    let second = bar
        .call("status")
        .await
        .expect("a new link after the first exits");
    assert_eq!(second["volume"], 7);
}

fn cync_panel(dir: &TempDir, allowed: bool) -> Arc<Panel> {
    let mut panel = panel_in(dir, Vec::new(), None, true);
    Arc::get_mut(&mut panel).expect("one owner").cync =
        Some(Arc::new(super::cync::Cync::fake(allowed)));
    panel
}

#[tokio::test]
async fn the_cync_page_sets_power_and_stays_off_the_agent_socket() {
    let dir = TempDir::new("cync");
    let panel = cync_panel(&dir, true);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/cync",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains("<title>Cync</title>"));
    assert!(page.contains("isolated"));
    assert!(page.contains("78:6d:eb:1f:f0:3e"));
    assert!(!page.contains("innerHTML"));
    let (status, _, menu) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert_eq!(status, 200);
    assert!(text(&menu).contains(r#"href="/cync""#));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/cync",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 404, "{}", text(&body));

    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/cync",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"power":true}"#,
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(json_body(&body)["power"], true);
    assert_eq!(json_body(&body)["allowed"], true);

    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/cync",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"brightness":40,"temperature":10}"#,
    )
    .await;
    assert_eq!(status, 400, "{}", text(&body));
}

#[tokio::test]
async fn the_cync_page_takes_a_colour_and_an_effect_and_reports_its_wifi_link() {
    let dir = TempDir::new("cync-lan");
    let panel = cync_panel(&dir, true);
    let cookie = browser();
    for good in [
        r##"{"rgb":[255,64,0]}"##,
        r##"{"rgb":"#00ff80"}"##,
        r##"{"effect":"fireworks"}"##,
    ] {
        let (status, _, body) = send(
            &panel,
            "POST",
            "/api/cync",
            Channel::Lan,
            None,
            Some(&cookie),
            good.as_bytes(),
        )
        .await;
        assert_eq!(status, 200, "{good}: {}", text(&body));
    }
    for bad in [
        r##"{"rgb":[256,0,0]}"##,
        r##"{"rgb":"red"}"##,
        r##"{"effect":"no_such_show"}"##,
        r##"{"rgb":[1,2,3],"power":true}"##,
    ] {
        let (status, _, body) = send(
            &panel,
            "POST",
            "/api/cync",
            Channel::Lan,
            None,
            Some(&cookie),
            bad.as_bytes(),
        )
        .await;
        assert_eq!(status, 400, "{bad}: {}", text(&body));
    }
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/cync/lan",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    let lan = json_body(&body);
    assert_eq!(lan["connected"], false);
    assert_eq!(lan["ready"], false);
    assert!(lan["effects"].as_array().expect("effects").len() > 10);
    let (status, _, _) = send(
        &panel,
        "GET",
        "/api/cync/lan",
        Channel::Lan,
        None,
        None,
        b"",
    )
    .await;
    assert_eq!(status, 401, "a visitor with no cookie is turned away");
}

#[tokio::test]
async fn a_cync_bulb_off_the_allow_list_is_refused() {
    let dir = TempDir::new("cync-denied");
    let panel = cync_panel(&dir, false);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/cync",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 403, "{}", text(&body));
    assert!(text(&body).contains("allow list"));
}

fn label_packet(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (index, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).unwrap();
    }
    out
}

const LABEL_CLEAR: &str = "802042306a30000000000c010000000000000000000000000108000000000000";
const LABEL_WRONG: &str = "802042306a30000000010c010000000000000200000000000108000000000000";

fn labels_panel(dir: &TempDir, packet: &str) -> Arc<Panel> {
    let mut panel = panel_in(dir, Vec::new(), None, true);
    Arc::get_mut(&mut panel).expect("one owner").labels =
        Some(Arc::new(super::labels::Labels::fake(label_packet(packet))));
    panel
}

#[tokio::test]
async fn the_labels_page_prints_text_and_stays_off_the_agent_socket() {
    let dir = TempDir::new("labels");
    let panel = labels_panel(&dir, LABEL_CLEAR);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "GET",
        "/labels",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200);
    let page = text(&body);
    assert!(page.contains("<title>Labels</title>"));
    assert!(page.contains("PT-D600"));
    assert!(page.contains("04f9:2074"));
    assert!(page.contains("isolated"));
    assert!(!page.contains("innerHTML"));
    let (status, _, menu) = send(&panel, "GET", "/", Channel::Lan, None, Some(&cookie), b"").await;
    assert_eq!(status, 200);
    assert!(text(&menu).contains(r#"href="/labels""#));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/labels",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 404, "{}", text(&body));
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/labels",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 404, "{}", text(&body));

    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/labels",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(json_body(&body)["media_width_mm"], json!(12));
    assert_eq!(json_body(&body)["error"], json!(0));

    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/labels",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"text":"T","copies":2}"#,
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(json_body(&body)["copies"], json!(2));
    let jobs = panel.labels.as_ref().unwrap().jobs();
    assert_eq!(jobs.len(), 2);
    assert!(jobs[0].windows(3).any(|w| w == [0x1b, 0x69, 0x7a]));
    assert_eq!(*jobs[0].last().unwrap(), 0x1a);
    assert_eq!(jobs[0], jobs[1]);
}

#[tokio::test]
async fn a_label_printer_reporting_an_error_is_not_sent_a_job() {
    let dir = TempDir::new("labels-refused");
    let panel = labels_panel(&dir, LABEL_WRONG);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/labels",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"text":"T"}"#,
    )
    .await;
    assert_eq!(status, 409, "{}", text(&body));
    assert!(text(&body).contains("wrong media"));
    assert!(panel.labels.as_ref().unwrap().jobs().is_empty());
}

#[tokio::test]
async fn a_label_png_is_a_job_and_a_preview_has_no_printer() {
    let dir = TempDir::new("labels-png");
    let panel = labels_panel(&dir, LABEL_CLEAR);
    let cookie = browser();
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/labels",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"png":"iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAE0lEQVR4nGNgYGD4//8/GDMwAAAp5AX71ZPZmwAAAABJRU5ErkJggg=="}"#,
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    assert_eq!(panel.labels.as_ref().unwrap().jobs().len(), 1);

    let preview = panel_in(&dir, Vec::new(), None, true);
    let (status, _, body) = send(
        &preview,
        "GET",
        "/api/labels",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 404, "{}", text(&body));
    assert!(text(&body).contains("not set up"));
}

#[tokio::test]
async fn the_firmware_page_shows_the_map_version_and_does_not_open_a_port() {
    let dir = TempDir::new("ota-routes");
    std::fs::write(
        dir.path().join("mesh-map.json"),
        r#"{"nodes":{"aaaaaaaa":{"product":1,"running":4,"floor":2},"bbbbbbbb":{}}}"#,
    )
    .unwrap();
    let panel = panel_in(&dir, Vec::new(), None, true);
    let cookie = browser();
    let (status, _, _) = send(
        &panel,
        "GET",
        "/ota",
        Channel::Agent,
        Some(HERMES),
        None,
        b"",
    )
    .await;
    assert_eq!(status, 404);
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/ota",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    let doc = json_body(&body);
    assert_eq!(doc["nodes"][0]["running"], json!(4));
    assert_eq!(doc["nodes"][0]["floor"], json!(2));
    assert_eq!(doc["image"]["ready"], json!(false));
    assert_eq!(doc["nodes"][1]["id"], json!("bbbbbbbb"));
    assert_eq!(doc["nodes"][1]["mark"], json!("missing"));
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/ota",
        Channel::Lan,
        None,
        Some(&cookie),
        b"{}",
    )
    .await;
    assert_eq!(status, 400, "{}", text(&body));
    assert!(text(&body).contains("name one node"));
    let (status, _, body) = send(
        &panel,
        "POST",
        "/api/ota",
        Channel::Lan,
        None,
        Some(&cookie),
        br#"{"target":"aaaaaaaa"}"#,
    )
    .await;
    assert_eq!(status, 400, "{}", text(&body));
    assert!(text(&body).contains("ota-image"));
    assert!(!dir.path().join("pause").exists());
    let (status, _, body) = send(
        &panel,
        "GET",
        "/api/traffic?window=live",
        Channel::Lan,
        None,
        Some(&cookie),
        b"",
    )
    .await;
    assert_eq!(status, 200, "{}", text(&body));
    let traffic = json_body(&body);
    let node = traffic["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["id"] == "aaaaaaaa")
        .unwrap();
    assert_eq!(node["running"], json!(4));
}
