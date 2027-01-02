//! `/say`, `/me`, `/msg` and `/teammsg` keep the sender's signature. A scenario's players
//! cannot sign, so this runs an online instance and clients with chat sessions.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fails by panicking"
)]
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "a test of a running instance reads the real clock; it is no plugin"
)]

use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use orewyn_server::config::Config;
use orewyn_server::instance::Instance;
use orewyn_server::tools::testclient::{
    ChatKind, ChatReceived, LoginOutcome, StubSessionService, TestClient,
};
use uuid::Uuid;

const ANN: Uuid = Uuid::from_u128(0xa11);
const BOB: Uuid = Uuid::from_u128(0xb0b);
const PATIENCE: Duration = Duration::from_secs(60);

/// An online instance with the package under test, in `dir`, where Ann is an operator.
#[allow(
    clippy::unnecessary_debug_formatting,
    reason = "a quoted and escaped path is a TOML string"
)]
async fn start(stub: &StubSessionService, dir: &Path) -> Instance {
    let package = std::env::var("OREWYN_PACKAGE").expect("run with `cargo orewyn test`");
    let plugins = dir.join("plugins");
    std::fs::create_dir_all(&plugins).unwrap();
    std::fs::copy(package, plugins.join("fallow-commands.wasm")).unwrap();
    let ops = dir.join("ops.json");
    std::fs::write(
        &ops,
        format!(r#"[{{"uuid":"{ANN}","name":"Ann","level":2}}]"#),
    )
    .unwrap();
    let data = std::env::var("OREWYN_DATA_DIR").expect("the vanilla data");
    let config = format!(
        "bind = \"127.0.0.1\"\nport = 0\ndata-dir = {data:?}\nops-file = {ops:?}\n\
         user-cache-file = {cache:?}\nservices-discovery-url = {url:?}\n\
         [worlds.\"orewyn:world\"]\n\
         [database]\nurl = {database:?}\n\
         [plugins]\ndir = {plugins:?}\ncache-dir = \"\"\napprove-all-permissions = true\n",
        cache = dir.join("usercache.json"),
        url = stub.discovery_url(),
        database = format!("sqlite:{}", dir.join("orewyn.db").display()),
    );
    let config = Config::from_toml(&config).unwrap();
    Instance::start(&config).await.unwrap()
}

/// Joins as `name` with a chat session that the instance has taken.
async fn signer(
    instance: &Instance,
    stub: &StubSessionService,
    (name, id): (&str, Uuid),
) -> TestClient {
    let started = Instant::now();
    let mut client = TestClient::connect(instance.local_addr()).await.unwrap();
    let outcome = client
        .login(name, |name, server_id| stub.join(name, server_id, id))
        .await
        .unwrap();
    assert!(matches!(outcome, LoginOutcome::Finished(_)), "{outcome:?}");
    client.configure(None).await.unwrap();
    client.join().await.unwrap();
    // An instance that has not read the services' keys yet ignores a session.
    while !client.chat_session_taken() {
        assert!(started.elapsed() < PATIENCE, "the session is not taken");
        let expires = SystemTime::now().duration_since(UNIX_EPOCH).unwrap() + PATIENCE * 60;
        let expires = i64::try_from(expires.as_millis()).unwrap();
        let key = stub.player_key(id, expires).unwrap();
        client.chat_session(key).await.unwrap();
        client.seen_for(Duration::from_millis(300)).await.unwrap();
    }
    client.take_chat();
    client
}

/// The next chat line that reaches the client from a player, leaving out system messages.
async fn heard(client: &mut TestClient) -> ChatReceived {
    let started = Instant::now();
    loop {
        client.seen_for(Duration::from_millis(100)).await.unwrap();
        let mut lines = client.take_chat();
        lines.retain(|line| line.kind != ChatKind::System);
        if let Some(line) = lines.pop() {
            assert!(lines.is_empty(), "{lines:?} before {line:?}");
            return line;
        }
        assert!(started.elapsed() < PATIENCE, "nothing is heard");
    }
}

/// `text` as Ann's signed line.
fn signed(text: &str) -> ChatReceived {
    ChatReceived {
        kind: ChatKind::Signed,
        line: text.to_owned(),
        sender: Some(ANN),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_four_messages_of_a_command_reach_their_readers_signed() {
    let stub = StubSessionService::start().await.unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("signed");
    let instance = start(&stub, &dir).await;
    let mut ann = signer(&instance, &stub, ("Ann", ANN)).await;
    let mut bob = signer(&instance, &stub, ("Bob", BOB)).await;
    ann.seen_for(Duration::from_secs(1)).await.unwrap();
    ann.take_chat();
    instance.command("team add ops");
    instance.command("team join ops Ann");
    instance.command("team join ops Bob");
    bob.seen_for(Duration::from_secs(2)).await.unwrap();
    ann.seen_for(Duration::from_millis(100)).await.unwrap();

    let cases = [
        (
            "say hi all",
            "message",
            "hi all",
            "[Ann] hi all",
            "[Ann] hi all",
        ),
        ("me waves", "action", "waves", "* Ann waves", "* Ann waves"),
        (
            "msg Bob psst",
            "message",
            "psst",
            "You whisper to Bob: psst",
            "Ann whispers to you: psst",
        ),
        (
            "teammsg go",
            "message",
            "go",
            "-> [ops] <Ann> go",
            "[ops] <Ann> go",
        ),
    ];
    for (command, argument, text, to_ann, to_bob) in cases {
        ann.signed_command(command, (argument, text)).await.unwrap();
        assert_eq!(heard(&mut ann).await, signed(to_ann), "{command}");
        assert_eq!(heard(&mut bob).await, signed(to_bob), "{command}");
    }
    instance.shutdown().await;
}
