use super::connect;
use openssl::asn1::Asn1Time;
use openssl::hash::MessageDigest;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::ssl::{Ssl, SslAcceptor, SslMethod};
use openssl::x509::extension::{BasicConstraints, SubjectAlternativeName};
use openssl::x509::{X509, X509NameBuilder};
use std::pin::Pin;
use tokio::net::{TcpListener, TcpStream};
use tokio_openssl::SslStream;

const TEN_YEARS_IN_DAYS: u32 = 3650;

fn self_signed(names: &mut SubjectAlternativeName) -> (X509, PKey<Private>) {
    let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", "csms").unwrap();
    let name = name.build();
    let mut builder = X509::builder().unwrap();
    builder.set_version(2).unwrap();
    builder.set_subject_name(&name).unwrap();
    builder.set_issuer_name(&name).unwrap();
    builder.set_pubkey(&key).unwrap();
    builder
        .set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    builder
        .set_not_after(&Asn1Time::days_from_now(TEN_YEARS_IN_DAYS).unwrap())
        .unwrap();
    let authority = BasicConstraints::new().critical().ca().build().unwrap();
    builder.append_extension(authority).unwrap();
    let address = names.build(&builder.x509v3_context(None, None)).unwrap();
    builder.append_extension(address).unwrap();
    builder.sign(&key, MessageDigest::sha256()).unwrap();
    (builder.build(), key)
}

async fn handshake(host: &str, trusted: bool) -> Result<(), String> {
    let mut names = SubjectAlternativeName::new();
    names.ip("127.0.0.1");
    presented(&mut names, host, trusted, false).await
}

async fn presented(
    names: &mut SubjectAlternativeName,
    host: &str,
    trusted: bool,
    wildcards: bool,
) -> Result<(), String> {
    let (certificate, key) = self_signed(names);
    let mut acceptor = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls_server()).unwrap();
    acceptor.set_certificate(&certificate).unwrap();
    acceptor.set_private_key(&key).unwrap();
    let acceptor = acceptor.build();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let ssl = Ssl::new(acceptor.context()).unwrap();
        let mut tls = SslStream::new(ssl, stream).unwrap();
        let _ = Pin::new(&mut tls).accept().await;
    });
    let roots: Vec<Vec<u8>> = trusted
        .then(|| certificate.to_pem().unwrap())
        .into_iter()
        .collect();
    let stream = TcpStream::connect(address).await.unwrap();
    let connected = connect(host, stream, &roots, None, wildcards)
        .await
        .map(drop);
    server.await.unwrap();
    connected
}

#[tokio::test]
async fn given_an_installed_root_valid_for_ten_years_when_connecting_then_trusted() {
    assert_eq!(handshake("127.0.0.1", true).await, Ok(()));
}

#[tokio::test]
async fn given_an_unknown_root_when_connecting_then_certificate_verify_failed() {
    let refused = handshake("127.0.0.1", false).await.unwrap_err();

    assert!(refused.contains("certificate verify failed"), "{refused}");
}

#[tokio::test]
async fn given_a_certificate_for_another_host_when_connecting_then_certificate_verify_failed() {
    let refused = handshake("localhost", true).await.unwrap_err();

    assert!(refused.contains("certificate verify failed"), "{refused}");
}

fn wildcard() -> SubjectAlternativeName {
    let mut names = SubjectAlternativeName::new();
    names.dns("*.csms.test");
    names
}

#[tokio::test]
async fn given_a_wildcard_certificate_when_not_allowed_then_certificate_verify_failed() {
    let refused = presented(&mut wildcard(), "eu.csms.test", true, false).await;

    let refused = refused.unwrap_err();
    assert!(refused.contains("certificate verify failed"), "{refused}");
}

#[tokio::test]
async fn given_a_wildcard_certificate_when_allowed_then_trusted() {
    let connected = presented(&mut wildcard(), "eu.csms.test", true, true).await;

    assert_eq!(connected, Ok(()));
}
