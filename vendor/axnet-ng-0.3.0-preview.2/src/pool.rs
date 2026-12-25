use alloc::{vec, vec::Vec};

use axsync::spin::SpinNoIrq;
use smoltcp::socket::Socket;

use crate::consts::{TCP_RX_BUF_LEN, TCP_TX_BUF_LEN};

const POOL_MAX: usize = 8;

struct BufferPool {
    rx: Vec<Vec<u8>>,
    tx: Vec<Vec<u8>>,
}

static POOL: SpinNoIrq<BufferPool> = SpinNoIrq::new(BufferPool {
    rx: Vec::new(),
    tx: Vec::new(),
});

pub(crate) fn take_rx_buffer(len: usize) -> Vec<u8> {
    let mut pool = POOL.lock();
    if let Some(idx) = pool.rx.iter().position(|buffer| buffer.len() == len) {
        return pool.rx.swap_remove(idx);
    }
    drop(pool);
    vec![0; len]
}

pub(crate) fn take_tx_buffer(len: usize) -> Vec<u8> {
    let mut pool = POOL.lock();
    if let Some(idx) = pool.tx.iter().position(|buffer| buffer.len() == len) {
        return pool.tx.swap_remove(idx);
    }
    drop(pool);
    vec![0; len]
}

fn recycle(pool: &mut Vec<Vec<u8>>, buffer: Vec<u8>, len: usize) {
    if buffer.len() == len && pool.len() < POOL_MAX {
        pool.push(buffer);
    }
}

pub(crate) fn recycle_socket(socket: Socket<'_>) {
    if let Socket::Tcp(socket) = socket {
        let (rx, tx) = socket.into_buffers();
        let rx = rx.into_owned_storage();
        let tx = tx.into_owned_storage();
        let mut pool = POOL.lock();
        if let Some(buffer) = rx {
            recycle(&mut pool.rx, buffer, TCP_RX_BUF_LEN);
        }
        if let Some(buffer) = tx {
            recycle(&mut pool.tx, buffer, TCP_TX_BUF_LEN);
        }
    }
}
