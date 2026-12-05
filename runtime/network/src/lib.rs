//! Network capability placeholders; no implicit network access.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkCapability {
    Denied,
    TcpUdp,
    HttpTls,
}
