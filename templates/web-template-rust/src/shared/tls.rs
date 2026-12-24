use std::io;

/// Install the ring provider once, unless the application already chose one.
pub(crate) fn init() -> io::Result<()> {
    if rustls::crypto::CryptoProvider::get_default().is_some() {
        return Ok(());
    }

    // Dependencies may enable more than one provider, so select one explicitly.
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    match provider.install_default() {
        Ok(()) => Ok(()),
        Err(_) if rustls::crypto::CryptoProvider::get_default().is_some() => Ok(()),
        Err(_) => Err(io::Error::other("could not initialize the TLS crypto provider")),
    }
}
