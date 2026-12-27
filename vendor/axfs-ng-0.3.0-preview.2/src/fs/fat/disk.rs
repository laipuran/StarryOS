// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
use alloc::{boxed::Box, sync::Arc, vec};
use core::mem;

use axdriver::prelude::*;
use axsync::Mutex;

fn take<'a>(buf: &mut &'a [u8], cnt: usize) -> &'a [u8] {
    let (first, rem) = buf.split_at(cnt);
    *buf = rem;
    first
}

fn take_mut<'a>(buf: &mut &'a mut [u8], cnt: usize) -> &'a mut [u8] {
    // use mem::take to circumvent lifetime issues
    let (first, rem) = mem::take(buf).split_at_mut(cnt);
    *buf = rem;
    first
}

/// A disk device with a cursor.
pub struct SeekableDisk {
    dev: Arc<Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,

    block_id: u64,
    offset: usize,
    block_size_log2: u8,

    read_buffer: Box<[u8]>,
    write_buffer: Box<[u8]>,
    /// Whether we have unsaved changes in the write buffer.
    ///
    /// It's guaranteed that when `offset == 0`, write_buffer_dirty is false.
    write_buffer_dirty: bool,
}

impl SeekableDisk {
    /// Create a new disk.
    #[cfg(not(feature = "ext4"))]
    pub fn new(dev: AxBlockDevice) -> Self {
        let num_blocks = dev.num_blocks();
        Self::new_partition(Arc::new(Mutex::new(dev)), 0, num_blocks)
    }

    /// Create a disk view restricted to a partition of a shared block device.
    pub fn new_partition(
        dev: Arc<Mutex<AxBlockDevice>>,
        start_block: u64,
        num_blocks: u64,
    ) -> Self {
        let device = dev.lock();
        let block_size = device.block_size();
        assert!(block_size.is_power_of_two());
        assert!(start_block <= device.num_blocks());
        assert!(num_blocks <= device.num_blocks() - start_block);
        drop(device);

        let block_size_log2 = block_size.trailing_zeros() as u8;
        let read_buffer = vec![0u8; block_size].into_boxed_slice();
        let write_buffer = vec![0u8; block_size].into_boxed_slice();
        Self {
            dev,
            start_block,
            num_blocks,
            block_id: 0,
            offset: 0,
            block_size_log2,
            read_buffer,
            write_buffer,
            write_buffer_dirty: false,
        }
    }

    /// Get the size of the disk.
    pub fn size(&self) -> u64 {
        self.num_blocks << self.block_size_log2
    }

    /// Get the block size.
    pub fn block_size(&self) -> usize {
        1 << self.block_size_log2
    }

    /// Get the position of the cursor.
    pub fn position(&self) -> u64 {
        (self.block_id << self.block_size_log2) + self.offset as u64
    }

    /// Set the position of the cursor.
    pub fn set_position(&mut self, pos: u64) -> DevResult<()> {
        self.flush()?;
        self.block_id = pos >> self.block_size_log2;
        self.offset = pos as usize & (self.block_size() - 1);
        Ok(())
    }

    /// Write all pending changes to the disk.
    pub fn flush(&mut self) -> DevResult<()> {
        if self.write_buffer_dirty {
            self.dev
                .lock()
                .write_block(self.start_block + self.block_id, &self.write_buffer)?;
            self.write_buffer_dirty = false;
        }
        Ok(())
    }

    fn read_partial(&mut self, buf: &mut &mut [u8]) -> DevResult<usize> {
        self.flush()?;
        if self.block_id >= self.num_blocks {
            return Err(DevError::InvalidParam);
        }
        self.dev
            .lock()
            .read_block(self.start_block + self.block_id, &mut self.read_buffer)?;

        let data = &self.read_buffer[self.offset..];
        let length = buf.len().min(data.len());
        take_mut(buf, length).copy_from_slice(&data[..length]);

        self.offset += length;
        if self.offset == self.block_size() {
            self.block_id += 1;
            self.offset = 0;
        }

        Ok(length)
    }

    /// Read from the disk, returns the number of bytes read.
    pub fn read(&mut self, mut buf: &mut [u8]) -> DevResult<usize> {
        let mut read = 0;
        if self.offset != 0 {
            read += self.read_partial(&mut buf)?;
        }
        if buf.len() >= self.block_size() {
            let blocks = buf.len() >> self.block_size_log2;
            if self.block_id + blocks as u64 > self.num_blocks {
                return Err(DevError::InvalidParam);
            }
            let length = blocks << self.block_size_log2;
            self.dev
                .lock()
                .read_block(self.start_block + self.block_id, take_mut(&mut buf, length))?;
            read += length;

            self.block_id += blocks as u64;
        }
        if !buf.is_empty() {
            read += self.read_partial(&mut buf)?;
        }

        Ok(read)
    }

    fn write_partial(&mut self, buf: &mut &[u8]) -> DevResult<usize> {
        if !self.write_buffer_dirty {
            if self.block_id >= self.num_blocks {
                return Err(DevError::InvalidParam);
            }
            self.dev
                .lock()
                .read_block(self.start_block + self.block_id, &mut self.write_buffer)?;
            self.write_buffer_dirty = true;
        }

        let data = &mut self.write_buffer[self.offset..];
        let length = buf.len().min(data.len());
        data[..length].copy_from_slice(take(buf, length));

        self.offset += length;
        if self.offset == self.block_size() {
            self.flush()?;
            self.block_id += 1;
            self.offset = 0;
        }

        Ok(length)
    }

    /// Write to the disk, returns the number of bytes written.
    pub fn write(&mut self, mut buf: &[u8]) -> DevResult<usize> {
        let mut written = 0;
        if self.offset != 0 {
            written += self.write_partial(&mut buf)?;
        }
        if buf.len() >= self.block_size() {
            let blocks = buf.len() >> self.block_size_log2;
            if self.block_id + blocks as u64 > self.num_blocks {
                return Err(DevError::InvalidParam);
            }
            let length = blocks << self.block_size_log2;
            self.dev
                .lock()
                .write_block(self.start_block + self.block_id, take(&mut buf, length))?;
            written += length;

            self.block_id += blocks as u64;
        }
        if !buf.is_empty() {
            written += self.write_partial(&mut buf)?;
        }

        Ok(written)
    }
}
