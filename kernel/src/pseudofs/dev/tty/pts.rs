// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{
    borrow::Cow,
    boxed::Box,
    string::ToString,
    sync::{Arc, Weak},
    vec::Vec,
};
use core::sync::atomic::Ordering;

use axerrno::{AxError, AxResult};
use axfs_ng_vfs::{DeviceId, NodeType, VfsResult};
use flatten_objects::FlattenObjects;
use kspin::SpinNoIrq;

use crate::pseudofs::{Device, NodeOpsMux, SimpleDirOps, SimpleFs, dev::tty::pty::PtyDriver};

static PTS_TABLE: SpinNoIrq<FlattenObjects<Weak<Device>, 16>> =
    SpinNoIrq::new(FlattenObjects::new());

pub fn add_slave(fs: Arc<SimpleFs>, pty: Arc<PtyDriver>) -> AxResult<(Arc<Device>, u32)> {
    let terminal = pty.terminal.clone();
    let device = Device::new(
        fs,
        NodeType::CharacterDevice,
        DeviceId::default(),
        pty.clone(),
    );
    // Reserve the slot first, but publish the device only after its number,
    // device ID and cleanup token are initialized. Lookups see NotFound until
    // then instead of a half-initialized slave device.
    let pty_number = {
        let mut table = PTS_TABLE.lock();
        table
            .add(Weak::new())
            .map_err(|_| AxError::TooManyOpenFiles)? as u32
    };
    terminal.pty_number.store(pty_number, Ordering::Release);
    device.set_device_id(DeviceId::new(136, pty_number));
    pty.set_pts_slot(pty_number);
    {
        let mut table = PTS_TABLE.lock();
        *table
            .get_mut(pty_number as usize)
            .expect("reserved pts slot") = Arc::downgrade(&device);
    }
    Ok((device, pty_number))
}

pub(super) fn remove_slave(pty_number: u32) {
    PTS_TABLE.lock().remove(pty_number as usize);
}

/// /dev/pts directory
pub struct PtsDir;

impl SimpleDirOps for PtsDir {
    fn child_names<'a>(&'a self) -> Box<dyn Iterator<Item = Cow<'a, str>> + 'a> {
        let ids = PTS_TABLE
            .lock()
            .ids()
            .map(|it| Cow::Owned(it.to_string()))
            .collect::<Vec<_>>();
        Box::new(ids.into_iter())
    }

    fn lookup_child(&self, name: &str) -> VfsResult<NodeOpsMux> {
        let id = name.parse::<usize>().map_err(|_| AxError::InvalidData)?;
        let pty = PTS_TABLE
            .lock()
            .get(id)
            .and_then(Weak::upgrade)
            .ok_or(AxError::NotFound)?;
        Ok(NodeOpsMux::File(pty))
    }

    fn is_cacheable(&self) -> bool {
        false
    }
}
