// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
macro_rules! env_or_default {
    ($key:literal) => {
        match option_env!($key) {
            Some(val) => val,
            None => "",
        }
    };
}

pub const IP: &str = env_or_default!("AX_IP");
pub const GATEWAY: &str = env_or_default!("AX_GW");
pub const IP_PREFIX: u8 = 24;

pub const STANDARD_MTU: usize = 1500;

pub const TCP_RX_BUF_LEN: usize = 256 * 1024;
pub const TCP_TX_BUF_LEN: usize = 256 * 1024;
pub const UDP_RX_BUF_LEN: usize = 512 * 1024;
pub const UDP_TX_BUF_LEN: usize = 256 * 1024;
pub const UDP_RX_METADATA: usize = 1024;
pub const UDP_TX_METADATA: usize = 512;
pub const LISTEN_QUEUE_SIZE: usize = 512;
pub const MAX_SOCK_BUF: usize = 4 * 1024 * 1024;

pub const SOCKET_BUFFER_SIZE: usize = 64;
pub const ETHERNET_MAX_PENDING_PACKETS: usize = 32;
