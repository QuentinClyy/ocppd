mod attach;
mod cli;
mod clients;
mod csms;
mod shell;
mod tui;

use clients::{daemon, listen::Address, stdio, thread};
use csms::address::Csms;
use csms::saved;
use shell::dispatch::Shell;
use std::process::ExitCode;
use tokio::runtime::Handle;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (given, json, addresses) = match cli::parse(&args, std::env::var("OCPPD_CSMS").ok()) {
        Ok(cli::Cli::Run { csms, json, listen }) => (csms, json, listen),
        Ok(cli::Cli::Help) => {
            print!("{}", cli::HELP);
            return ExitCode::SUCCESS;
        }
        Ok(cli::Cli::Version) => {
            println!("ocppd {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Err(err) => return usage_error(&err),
    };
    let saved = saved::path(|key| std::env::var(key).ok());
    let csms = given
        .clone()
        .or_else(|| saved::load(&saved))
        .unwrap_or_default();
    if !addresses.is_empty() {
        let token = std::env::var("OCPPD_TOKEN")
            .ok()
            .filter(|token| !token.is_empty());
        let tcp = addresses
            .iter()
            .any(|address| matches!(address, Address::Tcp(_)));
        if tcp && token.is_none() {
            return usage_error("listening on tcp needs OCPPD_TOKEN");
        }
        let Some(clients) = clients() else {
            return ExitCode::FAILURE;
        };
        let shell = Shell::start(&clients);
        return daemon::run(shell, &clients, csms, saved, &addresses, token).await;
    }
    if !json
        && tui::interactive()
        && let Some(code) = open_tui(given.as_ref())
    {
        return code;
    }
    let Some(clients) = clients() else {
        return ExitCode::FAILURE;
    };
    stdio::run(Shell::start(&clients), &clients, csms, saved).await
}

fn clients() -> Option<Handle> {
    thread::start()
        .inspect_err(|err| eprintln!("ocppd: cannot start the clients thread: {err}"))
        .ok()
}

fn usage_error(err: &str) -> ExitCode {
    eprintln!("ocppd: {err}\n{}\nTry 'ocppd --help' for more.", cli::USAGE);
    ExitCode::from(2)
}

fn open_tui(csms: Option<&Csms>) -> Option<ExitCode> {
    let ocppd = std::env::current_exe().ok();
    let beside = ocppd.as_deref().and_then(|exe| exe.parent());
    let path = std::env::var_os("PATH");
    let (Some(ocppd), Some(tui)) = (ocppd.as_deref(), tui::find(beside, path.as_deref())) else {
        eprintln!("ocppd: ocppd-tui not found, reading JSON lines (--json hides this note)");
        return None;
    };
    let env = |key: &str| std::env::var(key).ok();
    let socket = attach::default_socket(env);
    if let Err(err) = attach::ensure(&socket, csms, ocppd, &attach::log_file(env)) {
        eprintln!("ocppd: {err}");
        return Some(ExitCode::FAILURE);
    }
    let err = tui::open(&tui, &format!("unix:{}", socket.display()));
    eprintln!("ocppd: cannot open {}: {err}", tui.display());
    Some(ExitCode::FAILURE)
}
