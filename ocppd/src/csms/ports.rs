use std::io;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, Ordering};
use tokio::net::{TcpSocket, TcpStream, lookup_host};

const SLICE_PORTS: u32 = 64;

static RANGE: LazyLock<Option<(u32, u32)>> = LazyLock::new(|| {
    let text = std::fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range").ok()?;
    range(&text)
});
static TURN: AtomicU32 = AtomicU32::new(0);

pub async fn dial(host: &str, port: u16) -> io::Result<TcpStream> {
    let mut last = None;
    for address in lookup_host((host, port)).await? {
        let socket = match address.is_ipv4() {
            true => TcpSocket::new_v4()?,
            false => TcpSocket::new_v6()?,
        };
        if let Some(range) = *RANGE {
            narrow(&socket, slice(range, TURN.fetch_add(1, Ordering::Relaxed)));
        }
        match socket.connect(address).await {
            Ok(stream) => return Ok(stream),
            Err(err) => last = Some(err),
        }
    }
    Err(last.unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no address for host")))
}

fn range(text: &str) -> Option<(u32, u32)> {
    let mut ports = text.split_whitespace().map(str::parse);
    match (ports.next(), ports.next()) {
        (Some(Ok(low)), Some(Ok(high))) if low <= high => Some((low, high)),
        _ => None,
    }
}

fn slice((low, high): (u32, u32), turn: u32) -> u32 {
    let slices = ((high - low + 1) / SLICE_PORTS).max(1);
    let start = low + turn % slices * SLICE_PORTS;
    let end = (start + SLICE_PORTS - 1).min(high);
    start | end << 16
}

#[cfg(target_os = "linux")]
fn narrow(socket: &TcpSocket, slice: u32) {
    use std::os::fd::AsRawFd;
    const IP_LOCAL_PORT_RANGE: libc::c_int = 51;
    let size = size_of::<u32>() as libc::socklen_t;
    let value = (&slice as *const u32).cast();
    unsafe {
        libc::setsockopt(
            socket.as_raw_fd(),
            libc::IPPROTO_IP,
            IP_LOCAL_PORT_RANGE,
            value,
            size,
        )
    };
}

#[cfg(not(target_os = "linux"))]
fn narrow(_: &TcpSocket, _: u32) {}

#[cfg(test)]
#[path = "ports.test.rs"]
mod tests;
