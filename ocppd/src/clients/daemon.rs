use crate::clients::hub::Control;
use crate::clients::listen::{self, Address, Session};
use crate::csms::address::Csms;
use crate::shell::dispatch::{Request, SHUTDOWN, Shell};
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc::unbounded_channel;

pub async fn run(
    shell: Shell,
    csms: Csms,
    saved: PathBuf,
    addresses: &[Address],
    token: Option<String>,
) -> ExitCode {
    if shell.control.send(Control::Greet(greeting(&csms))).is_err() {
        return ExitCode::FAILURE;
    }
    let session = Session {
        requests: shell.requests.clone(),
        control: shell.control.clone(),
    };
    let mut sockets: Vec<PathBuf> = Vec::new();
    for address in addresses {
        let listener = match listen::bind(address).await {
            Ok(listener) => listener,
            Err(err) => {
                eprintln!("ocppd: cannot listen on {address}: {err}");
                remove(&sockets);
                return ExitCode::FAILURE;
            }
        };
        let client_token = match address {
            Address::Unix(path) => {
                sockets.push(path.clone());
                None
            }
            Address::Tcp(_) => token.clone(),
        };
        tokio::spawn(listen::serve(listener, session.clone(), client_token));
    }
    drop(session);
    let requests = shell.requests.clone();
    let dispatching = shell.run(csms, saved);
    tokio::pin!(dispatching);
    tokio::select! {
        _ = &mut dispatching => {}
        _ = stopped() => {
            let (client, _) = unbounded_channel();
            let shutdown = Request { line: SHUTDOWN.into(), client };
            if requests.send(shutdown).is_ok() {
                dispatching.await;
            }
        }
    }
    remove(&sockets);
    ExitCode::SUCCESS
}

pub fn greeting(csms: &Csms) -> String {
    json!({"kind": "daemon", "csms": csms.ws, "wss": csms.wss, "version": env!("CARGO_PKG_VERSION")})
        .to_string()
}

async fn stopped() {
    match signal(SignalKind::terminate()) {
        Ok(mut terminate) => {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = terminate.recv() => {}
            }
        }
        Err(_) => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}

fn remove(sockets: &[PathBuf]) {
    for path in sockets {
        if let Err(err) = std::fs::remove_file(path) {
            eprintln!("ocppd: cannot remove {}: {err}", path.display());
        }
    }
}
