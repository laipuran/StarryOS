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
    region: BlockRegion,
}

#[derive(Clone)]
struct BlockRegion {
    device: Arc<Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,
    block_size: usize,
}

impl BlockRegion {
    fn byte_len(&self) -> u64 {
        self.num_blocks * self.block_size as u64
    }

    fn span_at(&self, offset: u64, completed: usize, remaining: usize) -> BlockSpan {
        let absolute = self.start_block * self.block_size as u64 + offset + completed as u64;
        let block_offset = absolute as usize % self.block_size;
        let length = if block_offset == 0 && remaining >= self.block_size {
            remaining / self.block_size * self.block_size
        } else {
            remaining.min(self.block_size - block_offset)
        };
        BlockSpan {
            block: absolute / self.block_size as u64,
            block_offset,
            length,
        }
    }
}

struct BlockSpan {
    block: u64,
    block_offset: usize,
    length: usize,
}

static PARTITIONS: Mutex<Vec<Partition>> = Mutex::new(Vec::new());

struct BlockDeviceOps {
    region: BlockRegion,
}

impl DeviceOps for BlockDeviceOps {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> VfsResult<usize> {
        read_bytes(&self.region, buf, offset).map_err(map_device_error)
    }

    fn write_at(&self, buf: &[u8], offset: u64) -> VfsResult<usize> {
        write_bytes(&self.region, buf, offset).map_err(map_device_error)
    }

    fn size(&self) -> VfsResult<u64> {
        Ok(self.region.byte_len())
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
        let whole_disk = BlockRegion {
            device: device.clone(),
            start_block: 0,
            num_blocks,
            block_size,
        };
        let name = disk_name(disk_index);
        let minor_base = disk_index as u32 * 16;

        root.add(
            name.clone(),
            Device::new(
                fs.clone(),
                NodeType::BlockDevice,
                DeviceId::new(254, minor_base),
                Arc::new(BlockDeviceOps { region: whole_disk }),
            ),
        );

        let Some(partitions) = read_mbr_partitions(&device, block_size, num_blocks) else {
            continue;
        };
        let partition_count = partitions.len();
        for (partition_number, start_block, partition_blocks) in partitions {
            let node_name = format!("{name}{partition_number}");
            let source = format!("/dev/{node_name}");
            let region = BlockRegion {
                device: device.clone(),
                start_block,
                num_blocks: partition_blocks,
                block_size,
            };
            PARTITIONS.lock().push(Partition {
                source,
                region: region.clone(),
            });
            root.add(
                node_name,
                Device::new(
                    fs.clone(),
                    NodeType::BlockDevice,
                    DeviceId::new(254, minor_base + partition_number as u32),
                    Arc::new(BlockDeviceOps { region }),
                ),
            );
        }
        info!("Registered block device /dev/{name} with {partition_count} MBR partitions");
    }
}

pub(crate) fn vfat_filesystem(source: &str) -> AxResult<Filesystem> {
    let region = {
        let partitions = PARTITIONS.lock();
        let partition = partitions
            .iter()
            .find(|partition| partition.source == source)
            .ok_or(AxError::NoSuchDevice)?;
        partition.region.clone()
    };

    axfs::new_vfat_partition(region.device, region.start_block, region.num_blocks)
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
    // An MBR sector has a 446-byte boot area, four 16-byte entries, and a 0x55AA signature.
    if device.lock().read_block(0, &mut sector).is_err() || sector[510..512] != [0x55, 0xaa] {
        return None;
    }

    let mut partitions = Vec::new();
    // Each entry stores its type at byte 4, start LBA at bytes 8..12, and sector count at 12..16.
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
        // Treat end as exclusive and reject overflow or ranges extending beyond the device.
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

fn read_bytes(region: &BlockRegion, buf: &mut [u8], offset: u64) -> Result<usize, DevError> {
    let length = region.byte_len().saturating_sub(offset);
    let length = buf.len().min(length as usize);
    let mut device = region.device.lock();
    let mut done = 0;
    while done < length {
        let remaining = length - done;
        let span = region.span_at(offset, done, remaining);
        if span.block_offset == 0 && span.length >= region.block_size {
            device.read_block(span.block, &mut buf[done..done + span.length])?;
            done += span.length;
        } else {
            // Read a partial block, then copy only the requested bytes.
            let mut sector = vec![0; region.block_size];
            device.read_block(span.block, &mut sector)?;
            buf[done..done + span.length]
                .copy_from_slice(&sector[span.block_offset..span.block_offset + span.length]);
            done += span.length;
        }
    }
    Ok(done)
}

fn write_bytes(region: &BlockRegion, buf: &[u8], offset: u64) -> Result<usize, DevError> {
    if offset >= region.byte_len() {
        return Ok(0);
    }
    let length = buf.len().min((region.byte_len() - offset) as usize);
    let mut device = region.device.lock();
    let mut done = 0;
    while done < length {
        let remaining = length - done;
        let span = region.span_at(offset, done, remaining);
        if span.block_offset == 0 && span.length >= region.block_size {
            device.write_block(span.block, &buf[done..done + span.length])?;
            done += span.length;
        } else {
            // Read-modify-write preserves bytes outside this partial-block update.
            let mut sector = vec![0; region.block_size];
            device.read_block(span.block, &mut sector)?;
            sector[span.block_offset..span.block_offset + span.length]
                .copy_from_slice(&buf[done..done + span.length]);
            device.write_block(span.block, &sector)?;
            done += span.length;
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
