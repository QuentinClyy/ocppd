mod harness;

use futures_util::StreamExt;
use harness::{
    answer_until_closed, bounded, client, connect, daemon, fake_csms, ocpp16, tcp_daemon,
    unconfigured,
};
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio::time::timeout;

#[tokio::test]
async fn given_two_clients_when_they_connect_then_each_gets_the_daemon_line_first() {
    let daemon = daemon("greeting", "ws://127.0.0.1:1").await;

    let mut first = connect(&daemon).await;
    let mut second = connect(&daemon).await;

    for client in [&mut first, &mut second] {
        let greeting = client.next().await.unwrap();
        assert_eq!(greeting["kind"], "daemon");
        assert_eq!(greeting["csms"], "ws://127.0.0.1:1");
        assert_eq!(greeting["version"], env!("CARGO_PKG_VERSION"));
    }
}

#[tokio::test]
async fn given_a_command_that_cannot_run_when_one_client_sends_it_then_only_that_client_is_answered()
 {
    let daemon = daemon("reply", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    let mut other = connect(&daemon).await;
    asking.until("daemon").await;
    other.until("daemon").await;

    asking
        .send(r#"{"command":"stop","station":"NOPE","connector":1}"#)
        .await;

    assert_eq!(
        asking.until("command_rejected").await["reason"],
        "unknown station"
    );
    assert!(other.quiet().await);
}

#[tokio::test]
async fn given_a_spawned_station_when_one_client_asks_to_describe_it_then_only_that_client_gets_its_model_and_configuration()
 {
    let daemon = daemon("describe", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    let mut other = connect(&daemon).await;
    asking.until("daemon").await;
    other.until("daemon").await;
    asking
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}],"vendor":"ACME","configuration":{"HeartbeatInterval":"60"}}"#)
        .await;

    asking
        .send(r#"{"command":"describe","station":"CP1"}"#)
        .await;

    let described = asking.until("station_described").await;
    assert_eq!(described["vendor"], "ACME");
    assert_eq!(described["ocpp"], "1.6");
    assert_eq!(described["csms"], "ws://127.0.0.1:1/CP1");
    let heartbeat = described["configuration"]
        .as_array()
        .unwrap()
        .iter()
        .find(|setting| setting["key"] == "HeartbeatInterval")
        .unwrap();
    assert_eq!(heartbeat["value"], "60");
    let mut kinds = Vec::new();
    while let Ok(Some(line)) = timeout(Duration::from_millis(300), other.next()).await {
        kinds.push(line["kind"].clone());
    }
    assert!(!kinds.contains(&"station_described".into()));
}

#[tokio::test]
async fn given_a_spawned_station_when_a_client_configures_it_then_every_client_sees_the_change_and_describe_returns_it()
 {
    let daemon = daemon("configure", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    let mut other = connect(&daemon).await;
    asking.until("daemon").await;
    other.until("daemon").await;
    asking
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}]}"#)
        .await;

    asking
        .send(r#"{"command":"configure","station":"CP1","key":"MeterValueSampleInterval","value":"15"}"#)
        .await;

    let changed = other.until("configuration_changed").await;
    assert_eq!(
        (changed["key"].as_str(), changed["value"].as_str()),
        (Some("MeterValueSampleInterval"), Some("15"))
    );
    asking
        .send(r#"{"command":"describe","station":"CP1"}"#)
        .await;
    let described = asking.until("station_described").await;
    let interval = described["configuration"]
        .as_array()
        .unwrap()
        .iter()
        .find(|setting| setting["key"] == "MeterValueSampleInterval")
        .unwrap();
    assert_eq!(interval["value"], "15");
}

#[tokio::test]
async fn given_no_such_station_when_described_then_the_asking_client_is_told_it_is_unknown() {
    let daemon = daemon("describe-unknown", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    asking.until("daemon").await;

    asking
        .send(r#"{"command":"describe","station":"NOPE"}"#)
        .await;

    let rejected = asking.until("command_rejected").await;
    assert_eq!(
        (rejected["command"].as_str(), rejected["reason"].as_str()),
        (Some("describe"), Some("unknown station"))
    );
}

#[tokio::test]
async fn given_a_station_spawned_by_a_client_that_left_when_another_connects_then_it_still_runs_and_shows_in_the_snapshot()
 {
    let (csms, url) = fake_csms().await;
    let daemon = daemon("outlive", &url).await;
    let mut spawning = connect(&daemon).await;
    spawning
        .send(r#"{"command":"spawn","prefix":"CP","count":1}"#)
        .await;
    let (tcp, _) = bounded(csms.accept()).await.unwrap();
    let mut station = bounded(tokio_tungstenite::accept_hdr_async(tcp, ocpp16))
        .await
        .unwrap();
    spawning.until("connected").await;

    drop(spawning);
    let boot = bounded(station.next()).await.unwrap().unwrap();
    let mut later = connect(&daemon).await;

    assert!(boot.to_text().unwrap().contains("BootNotification"));
    later.until("daemon").await;
    let connected = later.until("connected").await;
    assert_eq!(connected["station"], "CP1");
}

#[tokio::test]
async fn given_a_running_daemon_when_shutdown_is_sent_then_it_exits_and_removes_its_socket() {
    let mut daemon = daemon("shutdown", "ws://127.0.0.1:1").await;
    let mut client = connect(&daemon).await;

    client.send(r#"{"command":"shutdown"}"#).await;

    let status = bounded(daemon.child.wait()).await.unwrap();
    assert!(status.success());
    assert!(!daemon.socket.exists());
}

#[tokio::test]
async fn given_a_running_daemon_when_terminated_then_it_exits_and_removes_its_socket() {
    let mut daemon = daemon("terminate", "ws://127.0.0.1:1").await;
    let pid = daemon.child.id().unwrap().to_string();

    Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .await
        .unwrap();

    let status = bounded(daemon.child.wait()).await.unwrap();
    assert!(status.success());
    assert!(!daemon.socket.exists());
}

#[tokio::test]
async fn given_a_daemon_on_a_socket_when_a_second_one_starts_there_then_it_is_refused() {
    let running = daemon("twice", "ws://127.0.0.1:1").await;

    let second = Command::new(env!("CARGO_BIN_EXE_ocppd"))
        .args([
            "--csms",
            "ws://127.0.0.1:1",
            "--listen",
            &format!("unix:{}", running.socket.display()),
        ])
        .output()
        .await
        .unwrap();

    assert_eq!(second.status.code(), Some(1));
    let stderr = String::from_utf8(second.stderr).unwrap();
    assert!(
        stderr.contains("another daemon is listening there"),
        "{stderr}"
    );
}

#[tokio::test]
async fn given_tcp_without_a_token_when_started_then_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_ocppd"))
        .args(["--csms", "ws://127.0.0.1:1", "--listen", "tcp:127.0.0.1:0"])
        .env_remove("OCPPD_TOKEN")
        .output()
        .await
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("OCPPD_TOKEN"), "{stderr}");
}

#[tokio::test]
async fn given_a_tcp_daemon_when_clients_say_hello_then_only_the_one_with_the_token_gets_the_daemon_line()
 {
    let (_daemon, address) = tcp_daemon("s3cret").await;
    let mut guessing = client(TcpStream::connect(&address).await.unwrap());
    let mut knowing = client(TcpStream::connect(&address).await.unwrap());

    guessing
        .send(r#"{"command":"hello","token":"guess"}"#)
        .await;
    knowing
        .send(r#"{"command":"hello","token":"s3cret"}"#)
        .await;

    assert_eq!(guessing.next().await, None);
    assert_eq!(knowing.next().await.unwrap()["kind"], "daemon");
}

#[tokio::test]
async fn given_a_booted_station_when_shutdown_is_sent_then_it_closes_its_websocket_before_the_daemon_exits()
 {
    let (csms, url) = fake_csms().await;
    let mut daemon = daemon("graceful", &url).await;
    let mut client = connect(&daemon).await;
    client
        .send(r#"{"command":"spawn","prefix":"CP","count":1}"#)
        .await;
    let (tcp, _) = bounded(csms.accept()).await.unwrap();
    let station = bounded(tokio_tungstenite::accept_hdr_async(tcp, ocpp16))
        .await
        .unwrap();
    let closed = tokio::spawn(answer_until_closed(station));
    client.until("boot_status").await;

    client.send(r#"{"command":"shutdown"}"#).await;

    assert!(bounded(closed).await.unwrap(), "no close frame");
    assert!(bounded(daemon.child.wait()).await.unwrap().success());
}

#[tokio::test]
async fn given_a_removed_station_when_spawned_again_then_it_is_accepted() {
    let daemon = daemon("respawn", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    asking.until("daemon").await;
    let spawn = r#"{"command":"spawn","stations":[{"id":"CP1"}]}"#;

    asking.send(spawn).await;
    asking.send(r#"{"command":"remove","station":"CP1"}"#).await;
    asking.send(spawn).await;
    asking
        .send(r#"{"command":"describe","station":"CP1"}"#)
        .await;

    loop {
        let line = asking.next().await.expect("connection closed");
        assert_ne!(line["kind"], "command_rejected", "{line}");
        if line["kind"] == "station_described" {
            break;
        }
    }
    let mut late = connect(&daemon).await;
    late.until("daemon").await;
    assert_eq!(late.until("connect_failed").await["station"], "CP1");
}

#[tokio::test]
async fn given_no_csms_when_one_is_set_then_it_is_saved_every_client_is_told_and_new_stations_use_it()
 {
    let config = std::env::temp_dir().join(format!("ocppd-config-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&config);
    let daemon = unconfigured("set-csms", &config).await;
    let mut setting = connect(&daemon).await;
    let mut other = connect(&daemon).await;
    assert_eq!(setting.until("daemon").await["csms"], "");
    other.until("daemon").await;

    setting
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}],"connect":false}"#)
        .await;
    let refused = setting.until("command_rejected").await;
    setting
        .send(r#"{"command":"set_default_csms","url":{"ws":"ws://127.0.0.1:1/ocpp/{ocpp}","wss":"wss://csms.example/{ocpp}/"}}"#)
        .await;
    let told = other.until("daemon").await;
    setting
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}],"connect":false}"#)
        .await;
    setting.send(r#"{"command":"spawn","stations":[{"id":"CP2","password":"secret-password"}],"connect":false,"configuration":{"SecurityProfile":"2"}}"#).await;
    setting
        .send(r#"{"command":"describe","station":"CP1"}"#)
        .await;
    let plain = setting.until("station_described").await;
    setting
        .send(r#"{"command":"describe","station":"CP2"}"#)
        .await;
    let secure = setting.until("station_described").await;
    drop(daemon);
    let restarted = unconfigured("set-csms-again", &config).await;
    let mut later = connect(&restarted).await;
    let remembered = later.until("daemon").await;
    let _ = std::fs::remove_dir_all(&config);

    assert!(
        refused["reason"]
            .as_str()
            .unwrap()
            .starts_with("no csms address yet"),
        "{refused}"
    );
    assert_eq!(
        (&told["csms"], &told["wss"]),
        (
            &"ws://127.0.0.1:1/ocpp/{ocpp}".into(),
            &"wss://csms.example/{ocpp}".into()
        )
    );
    assert_eq!(plain["csms"], "ws://127.0.0.1:1/ocpp/1.6/CP1");
    assert_eq!(secure["csms"], "wss://csms.example/1.6/CP2");
    assert_eq!(remembered["csms"], told["csms"]);
    assert_eq!(remembered["wss"], told["wss"]);
}

#[tokio::test]
async fn given_a_daemon_when_set_csms_has_no_station_then_refused_naming_the_station() {
    let daemon = daemon("set-csms-no-station", "ws://127.0.0.1:1").await;
    let mut client = connect(&daemon).await;
    client.until("daemon").await;

    client
        .send(r#"{"command":"set_csms","url":"ws://a/{ocpp}"}"#)
        .await;
    let refused = client.until("command_rejected").await;

    assert!(
        refused["reason"]
            .as_str()
            .unwrap()
            .contains("missing field `station`"),
        "{refused}"
    );
}

#[tokio::test]
async fn given_a_station_when_its_csms_is_set_offline_then_it_uses_the_new_pair() {
    let daemon = daemon("station-csms", "ws://127.0.0.1:1").await;
    let mut client = connect(&daemon).await;
    client.until("daemon").await;
    client.send(r#"{"command":"spawn","stations":[{"id":"CP1","password":"secret-password"}],"connect":false,"configuration":{"SecurityProfile":"2"}}"#).await;

    client
        .send(r#"{"command":"set_csms","station":"CP1","url":{"ws":"ws://a/{ocpp}","wss":"wss://b/{ocpp}"}}"#)
        .await;
    client
        .send(r#"{"command":"describe","station":"CP1"}"#)
        .await;
    let described = client.until("station_described").await;
    client
        .send(r#"{"command":"set_csms","station":"CP1","url":"http://a"}"#)
        .await;
    let refused = client.until("command_rejected").await;

    assert_eq!(described["csms"], "wss://b/1.6/CP1");
    assert!(
        refused["reason"]
            .as_str()
            .unwrap()
            .contains("http://a is not a ws:// or wss:// url"),
        "{refused}"
    );
}

#[tokio::test]
async fn given_a_command_with_an_id_when_it_runs_then_only_the_asking_client_gets_one_accepted_reply()
 {
    let daemon = daemon("id-accepted", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    let mut other = connect(&daemon).await;
    asking.until("daemon").await;
    other.until("daemon").await;
    asking
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}]}"#)
        .await;

    asking
        .send(r#"{"command":"plug_in","station":"CP1","connector":1,"id":"a1"}"#)
        .await;

    let reply = asking.until("command_accepted").await;
    assert_eq!(
        (&reply["id"], &reply["command"], &reply["station"]),
        (&"a1".into(), &"plug_in".into(), &"CP1".into())
    );
    while let Ok(Some(line)) = timeout(Duration::from_millis(300), other.next()).await {
        assert_ne!(line["kind"], "command_accepted");
    }
}

#[tokio::test]
async fn given_a_command_with_an_id_when_the_station_refuses_it_then_rejected_with_the_id_and_reason()
 {
    let daemon = daemon("id-refused", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    asking
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}]}"#)
        .await;

    asking
        .send(r#"{"command":"unplug","station":"CP1","connector":1,"id":7}"#)
        .await;

    let reply = asking.until("command_rejected").await;
    assert_eq!(
        (&reply["id"], &reply["reason"]),
        (&7.into(), &"nothing plugged in".into())
    );
}

#[tokio::test]
async fn given_commands_that_cannot_run_when_they_carry_ids_then_each_rejection_carries_its_id() {
    let daemon = daemon("id-cannot-run", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    let commands = [
        r#"{"command":"stop","station":"NOPE","connector":1,"id":"b1"}"#,
        r#"{"command":"remove","station":"NOPE","id":"b2"}"#,
        r#"{"command":"describe","station":"NOPE","id":"b3"}"#,
        r#"{"command":"dance","station":"NOPE","id":"b4"}"#,
        r#"{"command":"spawn","id":"b5"}"#,
    ];

    for (command, id) in commands.into_iter().zip(["b1", "b2", "b3", "b4", "b5"]) {
        asking.send(command).await;

        assert_eq!(asking.until("command_rejected").await["id"], id);
    }
}

#[tokio::test]
async fn given_a_spawn_with_an_id_when_some_stations_fail_then_one_result_lists_both() {
    let daemon = daemon("id-spawn", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    asking
        .send(r#"{"command":"spawn","stations":[{"id":"CP2"}]}"#)
        .await;

    asking
        .send(r#"{"command":"spawn","prefix":"CP","count":3,"id":"c1"}"#)
        .await;

    let result = asking.until("spawn_result").await;
    assert_eq!(result["id"], "c1");
    assert_eq!(result["spawned"], serde_json::json!(["CP1", "CP3"]));
    assert_eq!(
        result["rejected"],
        serde_json::json!([{"station": "CP2", "reason": "already exists"}])
    );
}

#[tokio::test]
async fn given_describe_and_remove_with_ids_when_they_run_then_each_reply_carries_its_id() {
    let daemon = daemon("id-describe", "ws://127.0.0.1:1").await;
    let mut asking = connect(&daemon).await;
    asking
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}]}"#)
        .await;

    asking
        .send(r#"{"command":"describe","station":"CP1","id":"d1"}"#)
        .await;
    let described = asking.until("station_described").await;
    asking
        .send(r#"{"command":"remove","station":"CP1","id":"d2"}"#)
        .await;
    let removed = asking.until("command_accepted").await;

    assert_eq!(described["id"], "d1");
    assert_eq!(removed["id"], "d2");
}

#[tokio::test]
async fn given_a_client_logging_the_wire_when_a_station_boots_then_it_gets_the_boot_frames_both_ways()
 {
    let (csms, url) = fake_csms().await;
    let daemon = daemon("wire-log", &url).await;
    let mut client = connect(&daemon).await;
    client.until("daemon").await;
    client
        .send(r#"{"command":"wire_log","on":true,"id":"w"}"#)
        .await;
    client.until("command_accepted").await;

    client
        .send(r#"{"command":"spawn","stations":[{"id":"CP1"}]}"#)
        .await;
    let (tcp, _) = bounded(csms.accept()).await.unwrap();
    let station = bounded(tokio_tungstenite::accept_hdr_async(tcp, ocpp16))
        .await
        .unwrap();
    tokio::spawn(answer_until_closed(station));

    let sent = client.until("wire").await;
    let received = client.until("wire").await;
    assert_eq!(
        (&sent["station"], &sent["direction"]),
        (&"CP1".into(), &"out".into())
    );
    assert!(sent["frame"].as_str().unwrap().contains("BootNotification"));
    assert_eq!(received["direction"], "in");
    assert!(received["frame"].as_str().unwrap().starts_with("[3,"));
}
