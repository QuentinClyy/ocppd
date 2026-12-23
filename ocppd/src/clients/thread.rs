use std::future::pending;
use std::io;
use tokio::runtime::{Builder, Handle};

pub fn start() -> io::Result<Handle> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    let handle = runtime.handle().clone();
    std::thread::Builder::new()
        .name("clients".into())
        .spawn(move || runtime.block_on(pending::<()>()))?;
    Ok(handle)
}

#[cfg(test)]
#[path = "thread.test.rs"]
mod tests;
