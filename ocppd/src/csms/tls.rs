use ocppd_core::protocol::shared::x509::identity::ClientCertificate;
use openssl::error::ErrorStack;
use openssl::pkey::PKey;
use openssl::ssl::{SslConnector, SslMethod, SslVersion};
use openssl::x509::store::X509StoreBuilder;
use openssl::x509::verify::X509CheckFlags;
use openssl::x509::{X509, X509VerifyResult};
use std::pin::Pin;
use std::sync::LazyLock;
use tokio::net::TcpStream;
use tokio_openssl::SslStream;

static SYSTEM_ROOTS: LazyLock<Vec<X509>> = LazyLock::new(|| {
    let found = rustls_native_certs::load_native_certs();
    for err in &found.errors {
        eprintln!("system certificates: {err}");
    }
    let parsed = found.certs.iter().map(|der| X509::from_der(der));
    parsed.filter_map(Result::ok).collect()
});

pub async fn connect(
    host: &str,
    stream: TcpStream,
    csms_roots: &[Vec<u8>],
    client: Option<ClientCertificate>,
    wildcards: bool,
) -> Result<SslStream<TcpStream>, String> {
    let mut ssl = connector(csms_roots, client)
        .and_then(|connector| connector.configure()?.into_ssl(host))
        .map_err(failed)?;
    if !wildcards {
        ssl.param_mut().set_hostflags(X509CheckFlags::NO_WILDCARDS);
    }
    let mut tls = SslStream::new(ssl, stream).map_err(failed)?;
    if let Err(err) = Pin::new(&mut tls).connect().await {
        let verified = tls.ssl().verify_result();
        return Err(match verified == X509VerifyResult::OK {
            true => failed(err),
            false => failed(format!("{err} ({})", verified.error_string())),
        });
    }
    Ok(tls)
}

fn failed(err: impl std::fmt::Display) -> String {
    format!("TLS error: {err}")
}

fn connector(
    csms_roots: &[Vec<u8>],
    client: Option<ClientCertificate>,
) -> Result<SslConnector, ErrorStack> {
    let mut store = X509StoreBuilder::new()?;
    for root in SYSTEM_ROOTS.iter() {
        store.add_cert(root.clone())?;
    }
    for root in csms_roots {
        store.add_cert(X509::from_pem(root)?)?;
    }
    let mut builder = SslConnector::builder(SslMethod::tls_client())?;
    builder.set_cert_store(store.build());
    builder.set_min_proto_version(Some(SslVersion::TLS1_2))?;
    if let Some(client) = client {
        let mut chain = X509::stack_from_pem(&client.chain_pem)?.into_iter();
        if let Some(leaf) = chain.next() {
            builder.set_certificate(&leaf)?;
        }
        for issuer in chain {
            builder.add_extra_chain_cert(issuer)?;
        }
        let key = PKey::private_key_from_pem(&client.key_pkcs8_pem)?;
        builder.set_private_key(&key)?;
    }
    Ok(builder.build())
}

#[cfg(test)]
#[path = "tls.test.rs"]
mod tests;
