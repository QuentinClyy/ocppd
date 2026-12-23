use crate::clients::client::Client;
use crate::clients::feed::{self, Feed};
use crate::csms::address::Csms;
use crate::shell::dispatch::{Ended, Request, Shell};
use std::path::PathBuf;
use std::process::ExitCode;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc::UnboundedSender;

pub async fn run(shell: Shell, csms: Csms, saved: PathBuf) -> ExitCode {
    let Some((stdout, feed)) = feed::attach(&shell.control).await else {
        return ExitCode::FAILURE;
    };
    let writer = tokio::spawn(write(feed));
    tokio::spawn(read(shell.requests.clone(), stdout));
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
    let mut stdout = tokio::io::stdout();
    while let Some(batch) = feed.next_batch().await {
        let written = match stdout.write_all(batch.as_bytes()).await {
            Ok(()) => stdout.flush().await,
            Err(err) => Err(err),
        };
        if let Err(err) = written {
            eprintln!("stdout: {err}");
            std::process::exit(1);
        }
    }
}
