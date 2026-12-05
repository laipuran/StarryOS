use alloc::{format, string::String, sync::Arc, vec, vec::Vec};

use axdriver::{
    AxBlockDevice,
    prelude::{BlockDriverOps, DevError},
};
use axerrno::{AxError, AxResult};
use axfs_ng_vfs::{DeviceId, Filesystem, NodeFlags, NodeType, VfsError, VfsResult};
use axsync::Mutex;

use crate::pseudofs::{Device, DeviceOps, DirMapping, SimpleFs};

struct Partition {
    source: String,
    device: Arc<Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,
}

static PARTITIONS: Mutex<Vec<Partition>> = Mutex::new(Vec::new());

struct BlockDeviceOps {
    device: Arc<Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,
    block_size: usize,
}

impl DeviceOps for BlockDeviceOps {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> VfsResult<usize> {
        read_bytes(
            &self.device,
            self.start_block,
            self.num_blocks,
            self.block_size,
            buf,
            offset,
        )
        .map_err(map_device_error)
    }

    fn write_at(&self, buf: &[u8], offset: u64) -> VfsResult<usize> {
        write_bytes(
            &self.device,
            self.start_block,
            self.num_blocks,
            self.block_size,
            buf,
            offset,
        )
        .map_err(map_device_error)
    }

    fn as_any(&self) -> &dyn core::any::Any {
        self
    }

    fn flags(&self) -> NodeFlags {
        NodeFlags::NON_CACHEABLE
    }
}

pub(super) fn add_devices(fs: &Arc<SimpleFs>, root: &mut DirMapping) {
    for (disk_index, device) in axfs::take_extra_block_devices().into_iter().enumerate() {
        let device = Arc::new(Mutex::new(device));
        let (block_size, num_blocks) = {
            let device = device.lock();
            (device.block_size(), device.num_blocks())
        };
        let name = disk_name(disk_index);
        let minor_base = disk_index as u32 * 16;

        root.add(
            name.clone(),
            Device::new(
                fs.clone(),
                NodeType::BlockDevice,
                DeviceId::new(254, minor_base),
                Arc::new(BlockDeviceOps {
                    device: device.clone(),
                    start_block: 0,
                    num_blocks,
                    block_size,
                }),
            ),
        );

        let Some(partitions) = read_mbr_partitions(&device, block_size, num_blocks) else {
            continue;
        };
        let partition_count = partitions.len();
        for (partition_number, start_block, partition_blocks) in partitions {
            let node_name = format!("{name}{partition_number}");
            let source = format!("/dev/{node_name}");
            PARTITIONS.lock().push(Partition {
                source,
                device: device.clone(),
                start_block,
                num_blocks: partition_blocks,
            });
            root.add(
                node_name,
                Device::new(
                    fs.clone(),
                    NodeType::BlockDevice,
                    DeviceId::new(254, minor_base + partition_number as u32),
                    Arc::new(BlockDeviceOps {
                        device: device.clone(),
                        start_block,
                        num_blocks: partition_blocks,
                        block_size,
                    }),
                ),
            );
        }
        info!("Registered block device /dev/{name} with {partition_count} MBR partitions");
    }
}

pub(crate) fn vfat_filesystem(source: &str) -> AxResult<Filesystem> {
    let (device, start_block, num_blocks) = {
        let partitions = PARTITIONS.lock();
        let partition = partitions
            .iter()
            .find(|partition| partition.source == source)
            .ok_or(AxError::NoSuchDevice)?;
        (
            partition.device.clone(),
            partition.start_block,
            partition.num_blocks,
        )
    };

    axfs::new_vfat_partition(device, start_block, num_blocks)
}

fn read_mbr_partitions(
    device: &Arc<Mutex<AxBlockDevice>>,
    block_size: usize,
    num_blocks: u64,
) -> Option<Vec<(usize, u64, u64)>> {
    if block_size != 512 || num_blocks == 0 {
        return None;
    }
    let mut sector = [0; 512];
    if device.lock().read_block(0, &mut sector).is_err() || sector[510..512] != [0x55, 0xaa] {
        return None;
    }

    let mut partitions = Vec::new();
    for (index, entry) in sector[446..510].chunks_exact(16).enumerate() {
        let partition_type = entry[4];
        let start = u32::from_le_bytes(entry[8..12].try_into().ok()?) as u64;
        let count = u32::from_le_bytes(entry[12..16].try_into().ok()?) as u64;
        let Some(end) = start.checked_add(count) else {
            warn!(
                "Ignoring MBR partition {} with overflowing bounds",
                index + 1
            );
            continue;
        };
        if partition_type == 0 || count == 0 || end > num_blocks {
            continue;
        }
        partitions.push((index + 1, start, count));
    }
    Some(partitions)
}

fn disk_name(mut index: usize) -> String {
    let mut suffix = Vec::new();
    loop {
        suffix.push((b'a' + (index % 26) as u8) as char);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    suffix.reverse();
    format!("vd{}", suffix.iter().collect::<String>())
}

fn read_bytes(
    device: &Arc<Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,
    block_size: usize,
    buf: &mut [u8],
    offset: u64,
) -> Result<usize, DevError> {
    let length = (num_blocks * block_size as u64).saturating_sub(offset);
    let length = buf.len().min(length as usize);
    let mut device = device.lock();
    let mut done = 0;
    while done < length {
        let absolute = start_block * block_size as u64 + offset + done as u64;
        let block = absolute / block_size as u64;
        let in_block = absolute as usize % block_size;
        let remaining = length - done;
        if in_block == 0 && remaining >= block_size {
            let bytes = remaining / block_size * block_size;
            device.read_block(block, &mut buf[done..done + bytes])?;
            done += bytes;
        } else {
            let mut sector = vec![0; block_size];
            device.read_block(block, &mut sector)?;
            let bytes = remaining.min(block_size - in_block);
            buf[done..done + bytes].copy_from_slice(&sector[in_block..in_block + bytes]);
            done += bytes;
        }
    }
    Ok(done)
}

fn write_bytes(
    device: &Arc<Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,
    block_size: usize,
    buf: &[u8],
    offset: u64,
) -> Result<usize, DevError> {
    if offset >= num_blocks * block_size as u64 {
        return Ok(0);
    }
    let length = buf
        .len()
        .min((num_blocks * block_size as u64 - offset) as usize);
    let mut device = device.lock();
    let mut done = 0;
    while done < length {
        let absolute = start_block * block_size as u64 + offset + done as u64;
        let block = absolute / block_size as u64;
        let in_block = absolute as usize % block_size;
        let remaining = length - done;
        if in_block == 0 && remaining >= block_size {
            let bytes = remaining / block_size * block_size;
            device.write_block(block, &buf[done..done + bytes])?;
            done += bytes;
        } else {
            let mut sector = vec![0; block_size];
            device.read_block(block, &mut sector)?;
            let bytes = remaining.min(block_size - in_block);
            sector[in_block..in_block + bytes].copy_from_slice(&buf[done..done + bytes]);
            device.write_block(block, &sector)?;
            done += bytes;
        }
    }
    Ok(done)
}

fn map_device_error(error: DevError) -> VfsError {
    match error {
        DevError::InvalidParam => AxError::InvalidInput,
        _ => AxError::Io,
    }
}
