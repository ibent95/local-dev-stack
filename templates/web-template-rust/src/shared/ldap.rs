use std::{fmt, time::Duration};

use ldap3::{Ldap, LdapConnAsync, LdapConnSettings};

#[derive(Debug)]
pub struct LdapServiceError(String);

impl fmt::Display for LdapServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LdapServiceError {}

/// Opens a fresh, optionally service-bound connection for each operation.
#[derive(Clone)]
pub struct LdapService {
    url: String,
    starttls: bool,
    timeout: Duration,
    bind: Option<(String, String)>,
}

impl LdapService {
    pub(crate) fn new(
        url: String,
        starttls: bool,
        timeout: Duration,
        bind: Option<(String, String)>,
    ) -> Self {
        Self { url, starttls, timeout, bind }
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Connect and bind as the configured service account, or anonymously.
    pub async fn connect(&self) -> Result<Ldap, LdapServiceError> {
        super::tls::init().map_err(|err| self.error("TLS initialization", err))?;
        let settings = LdapConnSettings::new()
            .set_conn_timeout(self.timeout)
            .set_starttls(self.starttls);
        let (connection, mut ldap) = LdapConnAsync::with_settings(settings, &self.url)
            .await
            .map_err(|err| self.error("connection", err))?;
        tokio::spawn(async move {
            if connection.drive().await.is_err() {
                log::warn!("LDAP connection driver stopped with an error");
            }
        });
        let (dn, password) = self.bind.as_ref()
            .map(|(dn, password)| (dn.as_str(), password.as_str()))
            .unwrap_or(("", ""));
        ldap.with_timeout(self.timeout)
            .simple_bind(dn, password)
            .await
            .and_then(|result| result.success())
            .map_err(|err| self.error("bind", err))?;
        Ok(ldap)
    }

    pub(crate) async fn probe(&self) -> Result<(), LdapServiceError> {
        let mut ldap = self.connect().await?;
        ldap.with_timeout(self.timeout)
            .unbind()
            .await
            .map_err(|err| self.error("unbind", err))
    }

    fn error(&self, action: &str, err: impl fmt::Display) -> LdapServiceError {
        let mut message = err.to_string().replace(&self.url, "[LDAP URL redacted]");
        if let Some((_, password)) = &self.bind {
            message = message.replace(password, "[redacted]");
        }
        LdapServiceError(format!("LDAP {action} failed: {message}"))
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        process::Command,
        sync::Arc,
        thread,
    };

    use super::*;

    fn request(stream: &mut TcpStream) -> Vec<u8> {
        stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        request_bytes(stream)
    }

    fn request_bytes(stream: &mut impl Read) -> Vec<u8> {
        let mut header = [0; 2];
        stream.read_exact(&mut header).unwrap();
        assert_eq!(header[0], 0x30);
        assert!(header[1] < 128);
        let mut body = vec![0; usize::from(header[1])];
        stream.read_exact(&mut body).unwrap();
        [header.to_vec(), body].concat()
    }

    fn result(message_id: u8, tag: u8, code: u8, diagnostic: &str) -> Vec<u8> {
        let mut body = vec![0x0a, 1, code, 0x04, 0, 0x04, diagnostic.len() as u8];
        body.extend_from_slice(diagnostic.as_bytes());
        let mut message = vec![0x30, (body.len() + 5) as u8, 0x02, 1, message_id, tag, body.len() as u8];
        message.extend(body);
        message
    }

    fn service(listener: &TcpListener, starttls: bool, password: &str) -> LdapService {
        LdapService::new(
            format!("ldap://{}", listener.local_addr().unwrap()),
            starttls,
            Duration::from_secs(2),
            Some(("cn=service".into(), password.into())),
        )
    }

    #[actix_web::test]
    async fn ldap_binds_and_redacts_a_failed_bind() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let service = service(&listener, false, "example-password");
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let bind = request(&mut stream);
            assert!(bind.windows(b"cn=service".len()).any(|part| part == b"cn=service"));
            assert!(bind.windows(b"example-password".len()).any(|part| part == b"example-password"));
            stream.write_all(&result(1, 0x61, 0, "")).unwrap();
            let unbind = request(&mut stream);
            assert!(unbind.contains(&0x42));

            let (mut stream, _) = listener.accept().unwrap();
            request(&mut stream);
            stream.write_all(&result(1, 0x61, 49, "bad example-password")).unwrap();
        });
        service.probe().await.unwrap();
        let err = match service.connect().await {
            Ok(_) => panic!("invalid LDAP bind must fail"),
            Err(err) => err.to_string(),
        };
        assert!(err.contains("bind failed"));
        assert!(err.contains("[redacted]"));
        assert!(!err.contains("example-password"));
        server.join().unwrap();
    }

    #[actix_web::test]
    async fn ldap_bind_respects_its_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut service = service(&listener, false, "example-password");
        service.timeout = Duration::from_millis(100);
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            request(&mut stream);
            thread::sleep(Duration::from_millis(300));
        });
        let err = match service.connect().await {
            Ok(_) => panic!("a stalled bind must time out"),
            Err(err) => err.to_string(),
        };
        assert!(err.contains("timeout"));
        server.join().unwrap();
    }

    #[actix_web::test]
    async fn rejected_starttls_never_falls_back_to_plaintext_bind() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let service = service(&listener, true, "example-password");
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let starttls = request(&mut stream);
            assert!(starttls.windows(b"1.3.6.1.4.1.1466.20037".len())
                .any(|part| part == b"1.3.6.1.4.1.1466.20037"));
            stream.write_all(&result(1, 0x78, 53, "TLS unavailable")).unwrap();
            let mut trailing = [0; 256];
            assert_eq!(stream.read(&mut trailing).unwrap(), 0, "client must close instead of sending a bind");
        });
        assert!(service.connect().await.is_err());
        server.join().unwrap();
    }

    #[test]
    fn ldap_accepts_trusted_ldaps_and_starttls() {
        super::super::tls::init().unwrap();
        let mut ca_params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        ca_params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        let issuer = rcgen::CertifiedIssuer::self_signed(ca_params, rcgen::KeyPair::generate().unwrap()).unwrap();
        let key = rcgen::KeyPair::generate().unwrap();
        let cert = rcgen::CertificateParams::new(vec!["localhost".to_owned()])
            .unwrap().signed_by(&key, &issuer).unwrap();
        let key = rustls::pki_types::PrivatePkcs8KeyDer::from(key.serialize_der());
        let config = Arc::new(rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().clone()], key.into())
            .unwrap());
        let cert_dir = tempfile::tempdir().unwrap();
        let ca_file = cert_dir.path().join("ca.pem");
        std::fs::write(&ca_file, issuer.pem()).unwrap();

        for starttls in [false, true] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let config = config.clone();
            let server = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                if starttls {
                    let request = request_bytes(&mut stream);
                    assert!(request.windows(b"1.3.6.1.4.1.1466.20037".len())
                        .any(|part| part == b"1.3.6.1.4.1.1466.20037"));
                    stream.write_all(&result(1, 0x78, 0, "")).unwrap();
                }
                let tls = rustls::ServerConnection::new(config).unwrap();
                let mut stream = rustls::StreamOwned::new(tls, stream);
                let bind = request_bytes(&mut stream);
                assert!(bind.windows(b"example-password".len()).any(|part| part == b"example-password"));
                stream.write_all(&result(bind[4], 0x61, 0, "")).unwrap();
                stream.flush().unwrap();
                assert!(request_bytes(&mut stream).contains(&0x42));
            });
            let scheme = if starttls { "ldap" } else { "ldaps" };
            // ldap3 caches system roots process-wide, so give the child its own CA.
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "shared::ldap::tests::trusted_tls_child", "--ignored", "--nocapture"])
                .env("LDS_TEST_TLS_URL", format!("{scheme}://localhost:{port}"))
                .env("LDS_TEST_TLS_STARTTLS", if starttls { "true" } else { "false" })
                .env("SSL_CERT_FILE", &ca_file)
                .env_remove("SSL_CERT_DIR")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "TLS client failed: {} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            server.join().unwrap();
        }
    }

    #[actix_web::test]
    #[ignore = "spawned by the trusted TLS test with an isolated CA"]
    async fn trusted_tls_child() {
        let url = std::env::var("LDS_TEST_TLS_URL").expect("set LDS_TEST_TLS_URL");
        let starttls = std::env::var("LDS_TEST_TLS_STARTTLS").as_deref() == Ok("true");
        let service = LdapService::new(
            url,
            starttls,
            Duration::from_secs(3),
            Some(("cn=service".into(), "example-password".into())),
        );
        service.probe().await.unwrap();
    }

    #[actix_web::test]
    async fn ldaps_rejects_an_untrusted_certificate() {
        super::super::tls::init().unwrap();
        let generated = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let key = rustls::pki_types::PrivatePkcs8KeyDer::from(generated.signing_key.serialize_der());
        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![generated.cert.der().clone()], key.into())
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let service = LdapService::new(
            format!("ldaps://localhost:{port}"),
            false,
            Duration::from_secs(2),
            None,
        );
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut tls = rustls::ServerConnection::new(Arc::new(config)).unwrap();
            while tls.is_handshaking() {
                if tls.complete_io(&mut stream).is_err() {
                    break;
                }
            }
            assert!(tls.is_handshaking(), "client must reject the untrusted certificate");
        });
        let err = match service.connect().await {
            Ok(_) => panic!("an untrusted certificate must be rejected"),
            Err(err) => err.to_string(),
        };
        assert!(err.to_ascii_lowercase().contains("certificate"));
        server.join().unwrap();
    }
}
