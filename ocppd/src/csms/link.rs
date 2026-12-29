use crate::clients::publisher::{Direction, Publisher};
use crate::csms::address::Csms;
use crate::csms::basic_auth;
use crate::csms::ports;
use crate::csms::protocol::Protocol;
use crate::csms::tls;
use crate::shell::reply::Ticket;
use futures_util::{SinkExt, StreamExt};
use ocppd_core::api::event::{Kind, LinkEvent};
use ocppd_core::api::intent::Intent;
use ocppd_core::api::io::{ConnectFailure, Input, Output};
use ocppd_core::protocol::{v16, v201};
use ocppd_core::station::jitter::fraction;
use ocppd_core::wire::frame;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot;
use tokio::time::{Instant, sleep, sleep_until};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::handshake::client::Request;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::{WebSocketStream, client_async_with_config};

const RECONNECT_DELAY: Duration = Duration::from_secs(5);
const MAX_RECONNECT_DELAY: Duration = Duration::from_secs(300);
const READ_BUFFER_BYTES: usize = 4 * 1024;
const CERTIFICATE_REFUSED: &str = "certificate verify failed";

trait Stream: AsyncRead + AsyncWrite + Unpin + Send {}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> Stream for S {}

type Socket = WebSocketStream<Box<dyn Stream>>;

pub enum Order {
    Intent(Intent, Option<Ticket>),
    Describe(oneshot::Sender<String>),
    SetCsms(Csms, Option<Ticket>),
}

type Orders = Option<UnboundedReceiver<Order>>;

struct Link {
    id: String,
    csms: Csms,
    socket: Option<Socket>,
    failures: u32,
    reconnect_at: Instant,
}

enum Wake {
    Input(Input),
    Intent(Intent, Option<Ticket>),
    Describe(oneshot::Sender<String>),
    SetCsms(Csms, Option<Ticket>),
    Reconnect,
    Lost(String),
}

pub async fn run(
    mut protocol: Protocol,
    csms: Csms,
    events: Publisher,
    receiver: UnboundedReceiver<Order>,
    starts_online: bool,
) {
    let mut link = Link {
        id: protocol.station().id.clone(),
        csms,
        socket: None,
        failures: 0,
        reconnect_at: Instant::now(),
    };
    if !starts_online {
        execute(
            &mut protocol,
            Input::Intent(Intent::Disconnect),
            None,
            &mut link.socket,
            &events,
        )
        .await;
    }
    let mut orders = Some(receiver);
    loop {
        let mut changing = None;
        let mut ticket = None;
        let dials = protocol.wants_connection();
        let mut input =
            match next_wake(&mut link, protocol.next_deadline(), dials, &mut orders).await {
                Wake::Input(input) => input,
                Wake::Intent(intent, asked) => {
                    ticket = asked;
                    Input::Intent(intent)
                }
                Wake::Describe(reply) => {
                    let csms = target(&protocol, &link.csms, &link.id);
                    let _ = reply.send(protocol.description(&csms, now_ms()));
                    continue;
                }
                Wake::SetCsms(csms, asked) => {
                    ticket = asked;
                    let url = csms.url().to_owned();
                    changing = Some(csms);
                    Input::Intent(Intent::SetCsms { url })
                }
                Wake::Lost(reason) => link.lose(&reason, &protocol),
                Wake::Reconnect => {
                    let target = target(&protocol, &link.csms, &link.id);
                    match connect(&target, &protocol).await {
                        Ok(socket) => {
                            link.socket = Some(socket);
                            link.failures = 0;
                            Input::Connected
                        }
                        Err(err) => {
                            eprintln!("{}: connect to {target} failed: {err}", link.id);
                            link.schedule_reconnect(&protocol);
                            Input::ConnectFailed(failure(&err), err)
                        }
                    }
                }
            };
        let held = !protocol.wants_connection();
        while let Some(reason) = execute(
            &mut protocol,
            input,
            ticket.take(),
            &mut link.socket,
            &events,
        )
        .await
        {
            input = link.lose(&reason, &protocol);
        }
        if let Some(csms) = changing
            && protocol.csms_url() == csms.url()
        {
            link.csms = csms;
        }
        if held && protocol.wants_connection() {
            link.failures = 0;
            link.reconnect_at = Instant::now();
        }
        if protocol.finished(now_ms()) {
            if let Some(mut open) = link.socket.take() {
                let _ = open.close(None).await;
            }
            return;
        }
    }
}

impl Link {
    fn lose(&mut self, reason: &str, protocol: &Protocol) -> Input {
        eprintln!("{}: disconnected: {reason}", self.id);
        self.socket = None;
        self.schedule_reconnect(protocol);
        Input::Disconnected
    }

    fn schedule_reconnect(&mut self, protocol: &Protocol) {
        self.failures += 1;
        let delay = match protocol.reconnect_delay_ms(self.failures) {
            Some(ms) => Duration::from_millis(ms),
            None => backoff(&self.id, self.failures, protocol.station().jitter),
        };
        self.reconnect_at = Instant::now() + delay;
    }
}

fn failure(err: &str) -> ConnectFailure {
    match err.contains(CERTIFICATE_REFUSED) {
        true => ConnectFailure::CsmsCertificate,
        false => ConnectFailure::Other,
    }
}

fn target(protocol: &Protocol, csms: &Csms, id: &str) -> String {
    let url = csms.connects_to(&protocol.csms_url(), protocol.requires_tls());
    format!(
        "{}/{id}",
        url.replace("{ocpp}", protocol.ocpp()).trim_end_matches('/')
    )
}

fn backoff(id: &str, failures: u32, jitter: bool) -> Duration {
    let doublings = failures.saturating_sub(1).min(8);
    let delay = (RECONNECT_DELAY * (1 << doublings)).min(MAX_RECONNECT_DELAY);
    match jitter {
        true => delay.mul_f64(0.5 + fraction(id, u64::from(failures))),
        false => delay,
    }
}

async fn connect(url: &str, protocol: &Protocol) -> Result<Socket, String> {
    let secure = url.starts_with("wss://");
    if protocol.requires_tls() && !secure {
        return Err("security profile requires a wss:// url".into());
    }
    if protocol.requires_client_certificate() && protocol.client_certificate().is_none() {
        return Err("security profile 3 requires a charge point certificate".into());
    }
    let id = &protocol.station().id;
    let request = request(
        url,
        id,
        protocol.subprotocol(),
        protocol.basic_auth_password(),
    );
    let request = request.map_err(|err| err.to_string())?;
    let host = request
        .uri()
        .host()
        .unwrap_or_default()
        .trim_matches(['[', ']'])
        .to_owned();
    let port = request
        .uri()
        .port_u16()
        .unwrap_or(if secure { 443 } else { 80 });
    let stream = ports::dial(&host, port)
        .await
        .map_err(|err| tungstenite::Error::Io(err).to_string())?;
    let stream: Box<dyn Stream> = match secure {
        true => {
            let roots = protocol.csms_roots();
            let client = protocol.client_certificate();
            let wildcards = protocol.allows_wildcard_certificates();
            Box::new(tls::connect(&host, stream, &roots, client, wildcards).await?)
        }
        false => Box::new(stream),
    };
    let connected = client_async_with_config(request, stream, Some(socket_config())).await;
    let (socket, _) = connected.map_err(|err| err.to_string())?;
    Ok(socket)
}

fn socket_config() -> WebSocketConfig {
    WebSocketConfig::default()
        .read_buffer_size(READ_BUFFER_BYTES)
        .write_buffer_size(0)
}

fn request(
    url: &str,
    id: &str,
    subprotocol: &'static str,
    password: Option<Vec<u8>>,
) -> Result<Request, tungstenite::Error> {
    let mut request = url.into_client_request()?;
    let headers = request.headers_mut();
    headers.insert(
        "Sec-WebSocket-Protocol",
        HeaderValue::from_static(subprotocol),
    );
    if let Some(password) = password {
        let credentials = basic_auth::header(id, &password);
        let value = HeaderValue::from_str(&credentials).map_err(tungstenite::http::Error::from)?;
        headers.insert("Authorization", value);
    }
    Ok(request)
}

async fn execute(
    protocol: &mut Protocol,
    input: Input,
    ticket: Option<Ticket>,
    socket: &mut Option<Socket>,
    events: &Publisher,
) -> Option<String> {
    let now = now_ms();
    if let Input::Frame(text) = &input {
        events.wire(&protocol.station().id, now, Direction::In, text);
    }
    let outputs = protocol.handle(now, input);
    if let Some(ticket) = ticket {
        ticket.settle(outputs.iter().find_map(refusal));
    }
    for output in outputs {
        match (output, socket.as_mut()) {
            (Output::Emit(event), _) => events.event(event),
            (Output::Send(frame), Some(open)) => {
                let text = frame::serialize(&frame);
                events.wire(&protocol.station().id, now, Direction::Out, &text);
                if let Err(err) = open.send(Message::text(text)).await {
                    return Some(err.to_string());
                }
            }
            (Output::Send(frame), None) => eprintln!("frame dropped while offline: {frame:?}"),
            (Output::Ping, Some(open)) => {
                if let Err(err) = open.send(Message::Ping(Vec::new().into())).await {
                    return Some(err.to_string());
                }
            }
            (Output::Ping, None) => {}
            (Output::Close, Some(open)) => {
                return Some(match open.close(None).await {
                    Ok(()) => "closed by the station".into(),
                    Err(err) => format!("closed by the station: {err}"),
                });
            }
            (Output::Close, None) => {}
        }
    }
    None
}

fn refusal(output: &Output) -> Option<String> {
    let Output::Emit(event) = output else {
        return None;
    };
    match &event.kind {
        Kind::V16(v16::event::EventKind::Link(LinkEvent::IntentRejected { reason, .. }))
        | Kind::V201(v201::event::EventKind::Link(LinkEvent::IntentRejected { reason, .. })) => {
            Some(reason.clone())
        }
        _ => None,
    }
}

async fn next_wake(
    link: &mut Link,
    deadline: Option<u64>,
    dials: bool,
    orders: &mut Orders,
) -> Wake {
    let wait = Duration::from_millis(deadline.unwrap_or(0).saturating_sub(now_ms()));
    let timer = sleep(wait);
    tokio::pin!(timer);
    let offline = link.socket.is_none() && dials;
    let reconnect = sleep_until(link.reconnect_at);
    tokio::pin!(reconnect);
    loop {
        tokio::select! {
            message = next_message(&mut link.socket) => match message {
                Some(Ok(Message::Text(text))) => return Wake::Input(Input::Frame(text.to_string())),
                Some(Ok(Message::Binary(_))) => eprintln!("{}: ignored binary message", link.id),
                Some(Ok(Message::Close(_))) | None => return Wake::Lost("closed by CSMS".into()),
                Some(Ok(_)) => {}
                Some(Err(err)) => return Wake::Lost(err.to_string()),
            },
            _ = &mut timer, if deadline.is_some() => return Wake::Input(Input::Tick),
            _ = &mut reconnect, if offline => return Wake::Reconnect,
            order = next_order(orders) => match order {
                Some(Order::Intent(intent, ticket)) => return Wake::Intent(intent, ticket),
                Some(Order::Describe(reply)) => return Wake::Describe(reply),
                Some(Order::SetCsms(csms, ticket)) => return Wake::SetCsms(csms, ticket),
                None => *orders = None,
            },
        }
    }
}

async fn next_message(socket: &mut Option<Socket>) -> Option<Result<Message, tungstenite::Error>> {
    match socket {
        Some(open) => open.next().await,
        None => std::future::pending().await,
    }
}

async fn next_order(orders: &mut Orders) -> Option<Order> {
    match orders {
        Some(receiver) => receiver.recv().await,
        None => std::future::pending().await,
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

#[cfg(test)]
#[path = "link.test.rs"]
mod tests;
