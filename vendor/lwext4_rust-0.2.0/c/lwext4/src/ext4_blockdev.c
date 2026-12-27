/* Modified by Team 又是内核 (2026) from lwext4 in lwext4_rust 0.2.0 (crates.io). */
/*
 * Copyright (c) 2013 Grzegorz Kostka (kostka.grzegorz@gmail.com)
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 *
 * - Redistributions of source code must retain the above copyright
 *   notice, this list of conditions and the following disclaimer.
 * - Redistributions in binary form must reproduce the above copyright
 *   notice, this list of conditions and the following disclaimer in the
 *   documentation and/or other materials provided with the distribution.
 * - The name of the author may not be used to endorse or promote products
 *   derived from this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
 * IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
 * OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
 * IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
 * INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
 * NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
 * DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
 * THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
 * (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
 * THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */

/** @addtogroup lwext4
 * @{
 */
/**
 * @file  ext4_blockdev.c
 * @brief Block device module.
 */

#include <ext4_config.h>
#include <ext4_types.h>
#include <ext4_misc.h>
#include <ext4_errno.h>
#include <ext4_debug.h>

#include <ext4_blockdev.h>
#include <ext4_block_group.h>
#include <ext4_crc32.h>
#include <ext4_dir.h>
#include <ext4_fs.h>
#include <ext4_journal.h>
#include <ext4_trans.h>
#include <ext4_super.h>

#include <string.h>
#include <stdlib.h>

static void ext4_bdif_lock(struct ext4_blockdev *bdev)
{
	if (!bdev->bdif->lock)
		return;

	int r = bdev->bdif->lock(bdev);
	ext4_assert(r == EOK);
}

static void ext4_bdif_unlock(struct ext4_blockdev *bdev)
{
	if (!bdev->bdif->unlock)
		return;

	int r = bdev->bdif->unlock(bdev);
	ext4_assert(r == EOK);
}

static int ext4_bdif_bread(struct ext4_blockdev *bdev, void *buf,
			   uint64_t blk_id, uint32_t blk_cnt)
{
	ext4_bdif_lock(bdev);
	int r = bdev->bdif->bread(bdev, buf, blk_id, blk_cnt);
	bdev->bdif->bread_ctr++;
	ext4_bdif_unlock(bdev);
	return r;
}

static int ext4_bdif_bwrite(struct ext4_blockdev *bdev, const void *buf,
			    uint64_t blk_id, uint32_t blk_cnt)
{
	ext4_bdif_lock(bdev);
	int r = bdev->bdif->bwrite(bdev, buf, blk_id, blk_cnt);
	bdev->bdif->bwrite_ctr++;
	ext4_bdif_unlock(bdev);
	return r;
}

int ext4_block_init(struct ext4_blockdev *bdev)
{
	int rc;
	ext4_assert(bdev);
	ext4_assert(bdev->bdif);
	ext4_assert(bdev->bdif->open &&
		   bdev->bdif->close &&
		   bdev->bdif->bread &&
		   bdev->bdif->bwrite);

	if (bdev->bdif->ph_refctr) {
		bdev->bdif->ph_refctr++;
		return EOK;
	}

	/*Low level block init*/
	rc = bdev->bdif->open(bdev);
	if (rc != EOK)
		return rc;

	bdev->bdif->ph_refctr = 1;
	return EOK;
}

int ext4_block_bind_bcache(struct ext4_blockdev *bdev, struct ext4_bcache *bc)
{
	ext4_assert(bdev && bc);
	bdev->bc = bc;
	bc->bdev = bdev;
	return EOK;
}

void ext4_block_set_lb_size(struct ext4_blockdev *bdev, uint32_t lb_bsize)
{
	/*Logical block size has to be multiply of physical */
	ext4_assert(!(lb_bsize % bdev->bdif->ph_bsize));

	bdev->lg_bsize = lb_bsize;
	bdev->lg_bcnt = bdev->part_size / lb_bsize;
}

int ext4_block_fini(struct ext4_blockdev *bdev)
{
	ext4_assert(bdev);

	if (!bdev->bdif->ph_refctr)
		return EOK;

	bdev->bdif->ph_refctr--;
	if (bdev->bdif->ph_refctr)
		return EOK;

	/*Low level block fini*/
	return bdev->bdif->close(bdev);
}

static uint32_t ext4_bd_bmap_csum_data(struct ext4_sblock *sb,
				       const void *bitmap, bool inode_bmap)
{
	uint32_t csum =
	    ext4_crc32c(EXT4_CRC32_INIT, sb->uuid, sizeof(sb->uuid));
	if (inode_bmap) {
		uint32_t inodes_per_group = ext4_get32(sb, inodes_per_group);
		csum = ext4_crc32c(csum, bitmap, (inodes_per_group + 7) / 8);
	} else {
		uint32_t blocks_per_group = ext4_get32(sb, blocks_per_group);
		csum = ext4_crc32c(csum, bitmap, blocks_per_group / 8);
	}
	return csum;
}

static void ext4_bd_set_bmap_csum(struct ext4_sblock *sb,
				  struct ext4_bgroup *bg, bool inode_bmap,
				  uint32_t csum)
{
	uint16_t lo = to_le16(csum & 0xFFFF);
	uint16_t hi = to_le16(csum >> 16);
	int desc_size = ext4_sb_get_desc_size(sb);

	if (inode_bmap) {
		bg->inode_bitmap_csum_lo = lo;
		if (desc_size == EXT4_MAX_BLOCK_GROUP_DESCRIPTOR_SIZE)
			bg->inode_bitmap_csum_hi = hi;
	} else {
		bg->block_bitmap_csum_lo = lo;
		if (desc_size == EXT4_MAX_BLOCK_GROUP_DESCRIPTOR_SIZE)
			bg->block_bitmap_csum_hi = hi;
	}
}

static int ext4_bd_bmap_csum_lba(struct ext4_blockdev *bdev,
				 struct ext4_sblock *sb, uint64_t lba,
				 bool inode_bmap, uint32_t *out)
{
	struct ext4_buf *buf = ext4_bcache_peek(bdev->bc, lba);
	if (buf && ext4_bcache_test_flag(buf, BC_UPTODATE)) {
		*out = ext4_bd_bmap_csum_data(sb, buf->data, inode_bmap);
		return EOK;
	}

	uint32_t block_size = ext4_sb_get_block_size(sb);
	void *tmp = ext4_malloc(block_size);
	if (!tmp)
		return ENOMEM;
	int r = ext4_blocks_get_direct(bdev, tmp, lba, 1);
	if (r == EOK)
		*out = ext4_bd_bmap_csum_data(sb, tmp, inode_bmap);
	ext4_free(tmp);
	return r;
}

static int ext4_bd_flush_bmap_csum(struct ext4_blockdev *bdev,
				   struct ext4_fs *fs, struct ext4_buf *buf)
{
	struct ext4_sblock *sb = &fs->sb;
	uint32_t kind = buf->bmap_csum_kind;
	uint32_t bgid = buf->bmap_csum_bg;
	buf->bmap_csum_kind = 0;
	if (bgid >= ext4_block_group_cnt(sb))
		return EOK;

	uint32_t csum = ext4_bd_bmap_csum_data(sb, buf->data, kind == 1);
	uint64_t lba;
	uint32_t offset;
	ext4_fs_get_bg_desc_addr(sb, bgid, &lba, &offset);
	struct ext4_buf *dbuf = ext4_bcache_peek(bdev->bc, lba);
	if (dbuf && (ext4_bcache_test_flag(dbuf, BC_DIRTY) ||
		     dbuf->bg_csum_pending)) {
		struct ext4_bgroup *bg =
		    (struct ext4_bgroup *)(dbuf->data + offset);
		ext4_bd_set_bmap_csum(sb, bg, kind == 1, csum);
	}
	return EOK;
}

static int ext4_bd_flush_bg_csums(struct ext4_blockdev *bdev,
				  struct ext4_fs *fs, struct ext4_buf *buf)
{
	if (!buf->bg_csum_pending)
		return EOK;

	struct ext4_sblock *sb = &fs->sb;
	uint32_t desc_size = ext4_sb_get_desc_size(sb);
	uint32_t bg_count = ext4_block_group_cnt(sb);
	uint64_t mask = buf->bg_csum_mask;
	uint32_t base = buf->bg_csum_base;

	for (uint32_t slot = 0; slot < 64; ++slot) {
		if (!(mask & (1ULL << slot)))
			continue;
		uint32_t bgid = base + slot;
		if (bgid >= bg_count)
			continue;
		struct ext4_bgroup *bg =
		    (struct ext4_bgroup *)(buf->data + slot * desc_size);
		uint32_t csum;
		int r = ext4_bd_bmap_csum_lba(bdev, sb,
				ext4_bg_get_inode_bitmap(bg, sb), true, &csum);
		if (r != EOK)
			return r;
		ext4_bd_set_bmap_csum(sb, bg, true, csum);
		r = ext4_bd_bmap_csum_lba(bdev, sb,
				ext4_bg_get_block_bitmap(bg, sb), false, &csum);
		if (r != EOK)
			return r;
		ext4_bd_set_bmap_csum(sb, bg, false, csum);
		ext4_fs_set_bg_checksum(sb, bgid, bg);
	}
	buf->bg_csum_pending = 0;
	buf->bg_csum_mask = 0;
	return EOK;
}

static int ext4_bd_flush_inode_csums(struct ext4_fs *fs, struct ext4_buf *buf)
{
	if (!buf->inode_csum_pending)
		return EOK;

	struct ext4_sblock *sb = &fs->sb;
	uint16_t inode_size = ext4_get16(sb, inode_size);
	uint32_t mask = buf->inode_csum_mask;
	for (uint32_t slot = 0; slot < 32; ++slot) {
		if (!(mask & (1u << slot)))
			continue;
		struct ext4_inode *inode =
		    (struct ext4_inode *)(buf->data + slot * inode_size);
		ext4_fs_set_inode_checksum_raw(sb, inode,
					       buf->inode_csum_base + 1 + slot);
	}
	buf->inode_csum_valid |= mask;
	buf->inode_csum_pending = 0;
	buf->inode_csum_mask = 0;
	return EOK;
}

int ext4_block_flush_buf(struct ext4_blockdev *bdev, struct ext4_buf *buf)
{
	int r;
	struct ext4_bcache *bc = bdev->bc;

	if (ext4_bcache_test_flag(buf, BC_DIRTY) &&
	    ext4_bcache_test_flag(buf, BC_UPTODATE)) {
		if (buf->dir_csum_pending) {
			struct ext4_fs *fs = bdev->fs;

			if (fs)
				ext4_dir_set_csum_raw(&fs->sb, buf->data,
						      buf->dir_csum_index,
						      buf->dir_csum_gen);
			buf->dir_csum_pending = 0;
			if (fs && ext4_sb_feature_ro_com(
				      &fs->sb, EXT4_FRO_COM_METADATA_CSUM))
				ext4_bcache_set_flag(buf, BC_CSUM_VALID);
		}
		{
			struct ext4_fs *fs = bdev->fs;
			if (fs && ext4_sb_feature_ro_com(
				      &fs->sb, EXT4_FRO_COM_METADATA_CSUM)) {
				if (buf->bg_csum_pending) {
					r = ext4_bd_flush_bg_csums(bdev, fs, buf);
					if (r)
						return r;
				}
				if (buf->bmap_csum_kind) {
					r = ext4_bd_flush_bmap_csum(bdev, fs,
								    buf);
					if (r)
						return r;
				}
				if (buf->inode_csum_pending) {
					r = ext4_bd_flush_inode_csums(fs, buf);
					if (r)
						return r;
				}
			}
		}
		r = ext4_blocks_set_direct(bdev, buf->data, buf->lba, 1);
		if (r) {
			if (buf->end_write) {
				bc->dont_shake = true;
				buf->end_write(bc, buf, r, buf->end_write_arg);
				bc->dont_shake = false;
			}

			return r;
		}

		ext4_bcache_remove_dirty_node(bc, buf);
		ext4_bcache_clear_flag(buf, BC_DIRTY);
		if (buf->end_write) {
			bc->dont_shake = true;
			buf->end_write(bc, buf, r, buf->end_write_arg);
			bc->dont_shake = false;
		}
	}
	return EOK;
}

int ext4_block_flush_lba(struct ext4_blockdev *bdev, uint64_t lba)
{
	int r = EOK;
	struct ext4_buf *buf;
	struct ext4_block b;
	buf = ext4_bcache_find_get(bdev->bc, &b, lba);
	if (buf) {
		r = ext4_block_flush_buf(bdev, buf);
		ext4_bcache_free(bdev->bc, &b);
	}
	return r;
}

int ext4_block_cache_shake(struct ext4_blockdev *bdev)
{
	int r = EOK;
	struct ext4_buf *buf;
	if (bdev->bc->dont_shake)
		return EOK;

	bdev->bc->dont_shake = true;

	while (bdev->bc->lru_head &&
		ext4_bcache_is_full(bdev->bc)) {

		buf = ext4_buf_lowest_lru(bdev->bc);
		ext4_assert(buf);
		if (ext4_bcache_test_flag(buf, BC_DIRTY)) {
			r = ext4_block_flush_buf(bdev, buf);
			if (r != EOK)
				break;

		}

		ext4_bcache_drop_buf(bdev->bc, buf);
	}
	bdev->bc->dont_shake = false;
	return r;
}

int ext4_block_get_noread(struct ext4_blockdev *bdev, struct ext4_block *b,
			  uint64_t lba)
{
	bool is_new;
	int r;

	ext4_assert(bdev && b);

	if (!bdev->bdif->ph_refctr)
		return EIO;

	if (!(lba < bdev->lg_bcnt))
		return ENXIO;

	b->lb_id = lba;

	/*If cache is full we have to (flush and) drop it anyway :(*/
	r = ext4_block_cache_shake(bdev);
	if (r != EOK)
		return r;

	r = ext4_bcache_alloc(bdev->bc, b, &is_new);
	if (r != EOK)
		return r;

	if (!b->data)
		return ENOMEM;

	return EOK;
}

int ext4_block_get(struct ext4_blockdev *bdev, struct ext4_block *b,
		   uint64_t lba)
{
	int r = ext4_block_get_noread(bdev, b, lba);
	if (r != EOK)
		return r;

	if (ext4_bcache_test_flag(b->buf, BC_UPTODATE)) {
		/* Data in the cache is up-to-date.
		 * Reading from physical device is not required */
		return EOK;
	}

	r = ext4_blocks_get_direct(bdev, b->data, lba, 1);
	if (r != EOK) {
		ext4_bcache_free(bdev->bc, b);
		b->lb_id = 0;
		return r;
	}

	/* Mark buffer up-to-date, since
	 * fresh data is read from physical device just now. */
	ext4_bcache_set_flag(b->buf, BC_UPTODATE);
	return EOK;
}

int ext4_block_set(struct ext4_blockdev *bdev, struct ext4_block *b)
{
	ext4_assert(bdev && b);
	ext4_assert(b->buf);

	if (!bdev->bdif->ph_refctr)
		return EIO;

	return ext4_bcache_free(bdev->bc, b);
}

int ext4_blocks_get_data(struct ext4_blockdev *bdev, void *buf, uint64_t lba,
			 uint32_t cnt)
{
	uint32_t bs = bdev->lg_bsize;
	uint8_t *out = buf;
	uint32_t i = 0;
	while (i < cnt) {
		struct ext4_buf *b = ext4_bcache_peek(bdev->bc, lba + i);
		if (b && ext4_bcache_test_flag(b, BC_UPTODATE)) {
			memcpy(out + (size_t)i * bs, b->data, bs);
			i++;
			continue;
		}
		uint32_t run = 1;
		while (i + run < cnt) {
			struct ext4_buf *nb =
			    ext4_bcache_peek(bdev->bc, lba + i + run);
			if (nb && ext4_bcache_test_flag(nb, BC_UPTODATE))
				break;
			run++;
		}
		int r = ext4_blocks_get_direct(bdev, out + (size_t)i * bs,
					       lba + i, run);
		if (r != EOK)
			return r;
		i += run;
	}
	return EOK;
}

int ext4_blocks_set_data(struct ext4_blockdev *bdev, const void *buf,
			 uint64_t lba, uint32_t cnt, bool cache)
{
	uint32_t bs = bdev->lg_bsize;
	const uint8_t *in = buf;
	if (!cache) {
		ext4_bcache_invalidate_lba(bdev->bc, lba, cnt);
		return ext4_blocks_set_direct(bdev, buf, lba, cnt);
	}
	for (uint32_t i = 0; i < cnt; i++) {
		struct ext4_block b;
		int r = ext4_block_get_noread(bdev, &b, lba + i);
		if (r != EOK)
			return r;
		memcpy(b.data, in + (size_t)i * bs, bs);
		ext4_trans_set_block_dirty(b.buf);
		r = ext4_block_set(bdev, &b);
		if (r != EOK)
			return r;
	}
	return EOK;
}

int ext4_blocks_set_data_tail(struct ext4_blockdev *bdev, const void *buf,
			      uint32_t len, uint64_t lba)
{
	uint32_t bs = bdev->lg_bsize;
	if (len > bs)
		return EINVAL;
	struct ext4_block b;
	int r = ext4_block_get_noread(bdev, &b, lba);
	if (r != EOK)
		return r;
	memset(b.data, 0, bs);
	if (len)
		memcpy(b.data, buf, len);
	ext4_trans_set_block_dirty(b.buf);
	return ext4_block_set(bdev, &b);
}

int ext4_block_read_data_bytes(struct ext4_blockdev *bdev, uint64_t off,
			       void *buf, uint32_t len)
{
	uint32_t bs = bdev->lg_bsize;
	uint8_t *out = buf;
	while (len > 0) {
		uint64_t blk = off / bs;
		uint32_t boff = (uint32_t)(off % bs);
		struct ext4_buf *b = ext4_bcache_peek(bdev->bc, blk);
		if (b && ext4_bcache_test_flag(b, BC_UPTODATE)) {
			uint32_t chunk = bs - boff;
			if (chunk > len)
				chunk = len;
			memcpy(out, b->data + boff, chunk);
			out += chunk;
			off += chunk;
			len -= chunk;
			continue;
		}
		if (boff == 0 && len >= bs) {
			uint32_t run = 0;
			while (run + bs <= len) {
				struct ext4_buf *nb =
				    ext4_bcache_peek(bdev->bc, blk + run / bs);
				if (nb &&
				    ext4_bcache_test_flag(nb, BC_UPTODATE))
					break;
				run += bs;
			}
			if (run) {
				int r = ext4_blocks_get_direct(bdev, out, blk,
							       run / bs);
				if (r != EOK)
					return r;
				out += run;
				off += run;
				len -= run;
				continue;
			}
		}
		uint32_t chunk = bs - boff;
		if (chunk > len)
			chunk = len;
		int r = ext4_block_readbytes(bdev, off, out, chunk);
		if (r != EOK)
			return r;
		out += chunk;
		off += chunk;
		len -= chunk;
	}
	return EOK;
}

int ext4_block_write_data_bytes(struct ext4_blockdev *bdev, uint64_t off,
				const void *buf, uint32_t len, bool cache)
{
	uint32_t bs = bdev->lg_bsize;
	const uint8_t *in = buf;
	while (len > 0) {
		uint64_t blk = off / bs;
		uint32_t boff = (uint32_t)(off % bs);
		uint32_t chunk = bs - boff;
		if (chunk > len)
			chunk = len;
		if (boff == 0 && chunk == bs && cache) {
			uint32_t run = len / bs;
			int r = ext4_blocks_set_data(bdev, in, blk, run, true);
			if (r != EOK)
				return r;
			uint32_t done = run * bs;
			in += done;
			off += done;
			len -= done;
			continue;
		}
		if (boff == 0 && chunk == bs && !cache) {
			uint32_t run = len / bs;
			int r = ext4_blocks_set_data(bdev, in, blk, run, false);
			if (r != EOK)
				return r;
			uint32_t done = run * bs;
			in += done;
			off += done;
			len -= done;
			continue;
		}
		struct ext4_block b;
		int r = ext4_block_get(bdev, &b, blk);
		if (r != EOK)
			return r;
		memcpy(b.data + boff, in, chunk);
		ext4_trans_set_block_dirty(b.buf);
		r = ext4_block_set(bdev, &b);
		if (r != EOK)
			return r;
		in += chunk;
		off += chunk;
		len -= chunk;
	}
	return EOK;
}

int ext4_blocks_get_direct(struct ext4_blockdev *bdev, void *buf, uint64_t lba,
			   uint32_t cnt)
{
	uint64_t pba;
	uint32_t pb_cnt;

	ext4_assert(bdev && buf);

	pba = (lba * bdev->lg_bsize + bdev->part_offset) / bdev->bdif->ph_bsize;
	pb_cnt = bdev->lg_bsize / bdev->bdif->ph_bsize;

	return ext4_bdif_bread(bdev, buf, pba, pb_cnt * cnt);
}

int ext4_blocks_set_direct(struct ext4_blockdev *bdev, const void *buf,
			   uint64_t lba, uint32_t cnt)
{
	uint64_t pba;
	uint32_t pb_cnt;

	ext4_assert(bdev && buf);

	pba = (lba * bdev->lg_bsize + bdev->part_offset) / bdev->bdif->ph_bsize;
	pb_cnt = bdev->lg_bsize / bdev->bdif->ph_bsize;

	return ext4_bdif_bwrite(bdev, buf, pba, pb_cnt * cnt);
}

int ext4_block_writebytes(struct ext4_blockdev *bdev, uint64_t off,
			  const void *buf, uint32_t len)
{
	uint64_t block_idx;
	uint32_t blen;
	uint32_t unalg;
	int r = EOK;

	const uint8_t *p = (void *)buf;

	ext4_assert(bdev && buf);

	if (!bdev->bdif->ph_refctr)
		return EIO;

	if (off + len > bdev->part_size)
		return EINVAL; /*Ups. Out of range operation*/

	block_idx = ((off + bdev->part_offset) / bdev->bdif->ph_bsize);

	/*OK lets deal with the first possible unaligned block*/
	unalg = (off & (bdev->bdif->ph_bsize - 1));
	if (unalg) {

		uint32_t wlen = (bdev->bdif->ph_bsize - unalg) > len
				    ? len
				    : (bdev->bdif->ph_bsize - unalg);

		r = ext4_bdif_bread(bdev, bdev->bdif->ph_bbuf, block_idx, 1);
		if (r != EOK)
			return r;

		memcpy(bdev->bdif->ph_bbuf + unalg, p, wlen);
		r = ext4_bdif_bwrite(bdev, bdev->bdif->ph_bbuf, block_idx, 1);
		if (r != EOK)
			return r;

		p += wlen;
		len -= wlen;
		block_idx++;
	}

	/*Aligned data*/
	blen = len / bdev->bdif->ph_bsize;
	if (blen != 0) {
		r = ext4_bdif_bwrite(bdev, p, block_idx, blen);
		if (r != EOK)
			return r;

		p += bdev->bdif->ph_bsize * blen;
		len -= bdev->bdif->ph_bsize * blen;

		block_idx += blen;
	}

	/*Rest of the data*/
	if (len) {
		r = ext4_bdif_bread(bdev, bdev->bdif->ph_bbuf, block_idx, 1);
		if (r != EOK)
			return r;

		memcpy(bdev->bdif->ph_bbuf, p, len);
		r = ext4_bdif_bwrite(bdev, bdev->bdif->ph_bbuf, block_idx, 1);
		if (r != EOK)
			return r;
	}

	return r;
}

int ext4_block_readbytes(struct ext4_blockdev *bdev, uint64_t off, void *buf,
			 uint32_t len)
{
	uint64_t block_idx;
	uint32_t blen;
	uint32_t unalg;
	int r = EOK;

	uint8_t *p = (void *)buf;

	ext4_assert(bdev && buf);

	if (!bdev->bdif->ph_refctr)
		return EIO;

	if (off + len > bdev->part_size)
		return EINVAL; /*Ups. Out of range operation*/

	block_idx = ((off + bdev->part_offset) / bdev->bdif->ph_bsize);

	/*OK lets deal with the first possible unaligned block*/
	unalg = (off & (bdev->bdif->ph_bsize - 1));
	if (unalg) {

		uint32_t rlen = (bdev->bdif->ph_bsize - unalg) > len
				    ? len
				    : (bdev->bdif->ph_bsize - unalg);

		r = ext4_bdif_bread(bdev, bdev->bdif->ph_bbuf, block_idx, 1);
		if (r != EOK)
			return r;

		memcpy(p, bdev->bdif->ph_bbuf + unalg, rlen);

		p += rlen;
		len -= rlen;
		block_idx++;
	}

	/*Aligned data*/
	blen = len / bdev->bdif->ph_bsize;

	if (blen != 0) {
		r = ext4_bdif_bread(bdev, p, block_idx, blen);
		if (r != EOK)
			return r;

		p += bdev->bdif->ph_bsize * blen;
		len -= bdev->bdif->ph_bsize * blen;

		block_idx += blen;
	}

	/*Rest of the data*/
	if (len) {
		r = ext4_bdif_bread(bdev, bdev->bdif->ph_bbuf, block_idx, 1);
		if (r != EOK)
			return r;

		memcpy(p, bdev->bdif->ph_bbuf, len);
	}

	return r;
}

int ext4_block_cache_flush(struct ext4_blockdev *bdev)
{
	while (bdev->bc->dirty_head) {
		int r;
		struct ext4_buf *buf = bdev->bc->dirty_head;
		ext4_assert(buf);
		r = ext4_block_flush_buf(bdev, buf);
		if (r != EOK)
			return r;

	}
	return EOK;
}

int ext4_block_cache_write_back(struct ext4_blockdev *bdev, uint8_t on_off)
{
	if (on_off)
		bdev->cache_write_back++;

	if (!on_off && bdev->cache_write_back)
		bdev->cache_write_back--;

	if (bdev->cache_write_back)
		return EOK;

	/*Flush data in all delayed cache blocks*/
	return ext4_block_cache_flush(bdev);
}

/**
 * @}
 */
