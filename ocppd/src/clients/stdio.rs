use crate::clients::client::Client;
use crate::clients::feed::{self, Feed};
use crate::csms::address::Csms;
use crate::shell::dispatch::{Ended, Request, Shell};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedSender;

pub async fn run(shell: Shell, clients: &Handle, csms: Csms, saved: PathBuf) -> ExitCode {
    let Some((stdout, feed)) = feed::attach(&shell.control).await else {
        return ExitCode::FAILURE;
    };
    let writer = clients.spawn(write(feed));
    clients.spawn(read(shell.requests.clone(), stdout));
    if let Ended::Shutdown = shell.run(csms, saved).await {
        return ExitCode::SUCCESS;
    }
    match writer.await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("event writer failed: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn read(requests: UnboundedSender<Request>, client: Client) {
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => {
                let request = Request {
                    line,
                    client: client.clone(),
                };
                if requests.send(request).is_err() {
                    return;
                }
            }
            Ok(None) => return,
            Err(err) => {
                eprintln!("stdin: {err}");
                return;
            }
        }
    }
}

async fn write(mut feed: Feed) {
    let mut stdout = std::io::stdout();
    while let Some(batch) = feed.next_batch().await {
        if let Err(err) = stdout
            .write_all(batch.as_bytes())
            .and_then(|()| stdout.flush())
        {
            eprintln!("stdout: {err}");
            std::process::exit(1);
        }
    }
}
