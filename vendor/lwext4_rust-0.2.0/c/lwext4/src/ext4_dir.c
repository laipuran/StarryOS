/* Modified by Team 又是内核 (2026) from lwext4 in lwext4_rust 0.2.0 (crates.io). */
/*
 * Copyright (c) 2013 Grzegorz Kostka (kostka.grzegorz@gmail.com)
 *
 *
 * HelenOS:
 * Copyright (c) 2012 Martin Sucha
 * Copyright (c) 2012 Frantisek Princ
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
 * @file  ext4_dir.h
 * @brief Directory handle procedures.
 */

#include <ext4_config.h>
#include <ext4_types.h>
#include <ext4_misc.h>
#include <ext4_errno.h>
#include <ext4_debug.h>

#include <ext4_trans.h>
#include <ext4_dir.h>
#include <ext4_dir_idx.h>
#include <ext4_crc32.h>
#include <ext4_inode.h>
#include <ext4_fs.h>

#include <string.h>

/****************************************************************************/

/* Walk through a dirent block to find a checksum "dirent" at the tail */
static struct ext4_dir_entry_tail *
ext4_dir_get_tail_sb(struct ext4_sblock *sb, struct ext4_dir_en *de)
{
	struct ext4_dir_entry_tail *t;

	t = EXT4_DIRENT_TAIL(de, ext4_sb_get_block_size(sb));

	if (t->reserved_zero1 || t->reserved_zero2)
		return NULL;
	if (to_le16(t->rec_len) != sizeof(struct ext4_dir_entry_tail))
		return NULL;
	if (t->reserved_ft != EXT4_DIRENTRY_DIR_CSUM)
		return NULL;

	return t;
}

static struct ext4_dir_entry_tail *
ext4_dir_get_tail(struct ext4_inode_ref *inode_ref,
		struct ext4_dir_en *de)
{
	return ext4_dir_get_tail_sb(&inode_ref->fs->sb, de);
}

#if CONFIG_META_CSUM_ENABLE
static uint32_t ext4_dir_csum(struct ext4_inode_ref *inode_ref,
			      struct ext4_dir_en *dirent, int size)
{
	uint32_t csum;
	struct ext4_sblock *sb = &inode_ref->fs->sb;
	uint32_t ino_index = to_le32(inode_ref->index);
	uint32_t ino_gen = to_le32(ext4_inode_get_generation(inode_ref->inode));

	/* First calculate crc32 checksum against fs uuid */
	csum = ext4_crc32c(EXT4_CRC32_INIT, sb->uuid, sizeof(sb->uuid));
	/* Then calculate crc32 checksum against inode number
	 * and inode generation */
	csum = ext4_crc32c(csum, &ino_index, sizeof(ino_index));
	csum = ext4_crc32c(csum, &ino_gen, sizeof(ino_gen));
	/* Finally calculate crc32 checksum against directory entries */
	csum = ext4_crc32c(csum, dirent, size);
	return csum;
}
#else
#define ext4_dir_csum(...) 0
#endif

bool ext4_dir_csum_verify(struct ext4_inode_ref *inode_ref,
			      struct ext4_dir_en *dirent)
{
#ifdef CONFIG_META_CSUM_ENABLE
	struct ext4_dir_entry_tail *t;
	struct ext4_sblock *sb = &inode_ref->fs->sb;

	/* Compute the checksum only if the filesystem supports it */
	if (ext4_sb_feature_ro_com(sb, EXT4_FRO_COM_METADATA_CSUM)) {
		t = ext4_dir_get_tail(inode_ref, dirent);
		if (!t) {
			/* There is no space to hold the checksum */
			return false;
		}

		ptrdiff_t __unused diff = (char *)t - (char *)dirent;
		uint32_t csum = ext4_dir_csum(inode_ref, dirent, diff);
		if (t->checksum != to_le32(csum))
			return false;

	}
#endif
	return true;
}

void ext4_dir_init_entry_tail(struct ext4_dir_entry_tail *t)
{
	memset(t, 0, sizeof(struct ext4_dir_entry_tail));
	t->rec_len = to_le16(sizeof(struct ext4_dir_entry_tail));
	t->reserved_ft = EXT4_DIRENTRY_DIR_CSUM;
}

void ext4_dir_set_csum_raw(struct ext4_sblock *sb, void *data,
			   uint32_t ino_index_le, uint32_t ino_gen_le)
{
	struct ext4_dir_en *dirent = (struct ext4_dir_en *)data;
	struct ext4_dir_entry_tail *t;
	uint32_t csum;

	if (!ext4_sb_feature_ro_com(sb, EXT4_FRO_COM_METADATA_CSUM))
		return;

	t = ext4_dir_get_tail_sb(sb, dirent);
	if (!t) {
		/* There is no space to hold the checksum */
		return;
	}

	ptrdiff_t diff = (char *)t - (char *)data;
	csum = ext4_crc32c(EXT4_CRC32_INIT, sb->uuid, sizeof(sb->uuid));
	csum = ext4_crc32c(csum, &ino_index_le, sizeof(ino_index_le));
	csum = ext4_crc32c(csum, &ino_gen_le, sizeof(ino_gen_le));
	csum = ext4_crc32c(csum, data, (uint32_t)diff);
	t->checksum = to_le32(csum);
}

void ext4_dir_set_csum(struct ext4_inode_ref *inode_ref,
			   struct ext4_dir_en *dirent)
{
	uint32_t ino_index_le = to_le32(inode_ref->index);
	uint32_t ino_gen_le = to_le32(ext4_inode_get_generation(inode_ref->inode));

	ext4_dir_set_csum_raw(&inode_ref->fs->sb, dirent, ino_index_le,
			      ino_gen_le);
}

void ext4_dir_set_csum_lazy(struct ext4_inode_ref *inode_ref,
			    struct ext4_block *block)
{
	struct ext4_buf *buf = block->buf;
	struct ext4_sblock *sb = &inode_ref->fs->sb;

	if (ext4_sb_feature_ro_com(sb, EXT4_FRO_COM_METADATA_CSUM)) {
		buf->dir_csum_index = to_le32(inode_ref->index);
		buf->dir_csum_gen =
			to_le32(ext4_inode_get_generation(inode_ref->inode));
		buf->dir_csum_pending = 1;
	} else {
		buf->dir_csum_pending = 0;
	}

	ext4_trans_set_block_dirty(buf);
}

bool ext4_dir_verify_block(struct ext4_inode_ref *inode_ref,
			   struct ext4_block *block)
{
	struct ext4_buf *buf = block->buf;

	if (!ext4_sb_feature_ro_com(&inode_ref->fs->sb,
				    EXT4_FRO_COM_METADATA_CSUM))
		return true;
	if (ext4_bcache_test_flag(buf, BC_CSUM_VALID))
		return true;
	/* Dirty cached content is maintained in memory; its checksum is
	 * (re)computed when the block is written back. */
	if (ext4_bcache_test_flag(buf, BC_DIRTY))
		return true;

	if (!ext4_dir_csum_verify(inode_ref, (void *)block->data))
		return false;

	ext4_bcache_set_flag(buf, BC_CSUM_VALID);
	return true;
}

/**@brief Do some checks before returning iterator.
 * @param it Iterator to be checked
 * @param block_size Size of data block
 * @return Error code
 */
static int ext4_dir_iterator_set(struct ext4_dir_iter *it,
				 uint32_t block_size)
{
	uint32_t off_in_block = it->curr_off % block_size;
	struct ext4_sblock *sb = &it->inode_ref->fs->sb;

	it->curr = NULL;

	/* Ensure proper alignment */
	if ((off_in_block % 4) != 0)
		return EIO;

	/* Ensure that the core of the entry does not overflow the block */
	if (off_in_block > block_size - 8)
		return EIO;

	struct ext4_dir_en *en;
	en = (void *)(it->curr_blk.data + off_in_block);

	/* Ensure that the whole entry does not overflow the block */
	uint16_t length = ext4_dir_en_get_entry_len(en);
	if (off_in_block + length > block_size)
		return EIO;

	/* Ensure the name length is not too large */
	if (ext4_dir_en_get_name_len(sb, en) > length - 8)
		return EIO;

	/* Everything OK - "publish" the entry */
	it->curr = en;
	return EOK;
}

/**@brief Seek to next valid directory entry.
 *        Here can be jumped to the next data block.
 * @param it  Initialized iterator
 * @param pos Position of the next entry
 * @return Error code
 */
static int ext4_dir_iterator_seek(struct ext4_dir_iter *it, uint64_t pos)
{
	struct ext4_sblock *sb = &it->inode_ref->fs->sb;
	struct ext4_inode *inode = it->inode_ref->inode;
	struct ext4_blockdev *bdev = it->inode_ref->fs->bdev;
	uint64_t size = ext4_inode_get_size(sb, inode);
	int r;

	/* The iterator is not valid until we seek to the desired position */
	it->curr = NULL;

	/* Are we at the end? */
	if (pos >= size) {
		if (it->curr_blk.lb_id) {

			r = ext4_block_set(bdev, &it->curr_blk);
			it->curr_blk.lb_id = 0;
			if (r != EOK)
				return r;
		}

		it->curr_off = pos;
		return EOK;
	}

	/* Compute next block address */
	uint32_t block_size = ext4_sb_get_block_size(sb);
	uint64_t current_blk_idx = it->curr_off / block_size;
	uint32_t next_blk_idx = (uint32_t)(pos / block_size);

	/*
	 * If we don't have a block or are moving across block boundary,
	 * we need to get another block
	 */
	if ((it->curr_blk.lb_id == 0) ||
	    (current_blk_idx != next_blk_idx)) {
		if (it->curr_blk.lb_id) {
			r = ext4_block_set(bdev, &it->curr_blk);
			it->curr_blk.lb_id = 0;

			if (r != EOK)
				return r;
		}

		ext4_fsblk_t next_blk;
		r = ext4_fs_get_inode_dblk_idx(it->inode_ref, next_blk_idx,
					       &next_blk, false);
		if (r != EOK)
			return r;

		r = ext4_trans_block_get(bdev, &it->curr_blk, next_blk);
		if (r != EOK) {
			it->curr_blk.lb_id = 0;
			return r;
		}
	}

	it->curr_off = pos;
	return ext4_dir_iterator_set(it, block_size);
}

int ext4_dir_iterator_init(struct ext4_dir_iter *it,
			   struct ext4_inode_ref *inode_ref, uint64_t pos)
{
	it->inode_ref = inode_ref;
	it->curr = 0;
	it->curr_off = 0;
	it->curr_blk.lb_id = 0;

	return ext4_dir_iterator_seek(it, pos);
}

int ext4_dir_iterator_next(struct ext4_dir_iter *it)
{
	int r = EOK;
	uint16_t skip;

	while (r == EOK) {
		skip = ext4_dir_en_get_entry_len(it->curr);
		r = ext4_dir_iterator_seek(it, it->curr_off + skip);

		if (!it->curr)
			break;
		/*Skip NULL referenced entry*/
		if (ext4_dir_en_get_inode(it->curr) != 0)
			break;
	}

	return r;
}

int ext4_dir_iterator_fini(struct ext4_dir_iter *it)
{
	it->curr = 0;

	if (it->curr_blk.lb_id)
		return ext4_block_set(it->inode_ref->fs->bdev, &it->curr_blk);

	return EOK;
}

void ext4_dir_write_entry(struct ext4_sblock *sb, struct ext4_dir_en *en,
			  uint16_t entry_len, struct ext4_inode_ref *child,
			  const char *name, size_t name_len)
{
	/* Check maximum entry length */
	ext4_assert(entry_len <= ext4_sb_get_block_size(sb));

	/* Set type of entry */
	switch (ext4_inode_type(sb, child->inode)) {
	case EXT4_INODE_MODE_DIRECTORY:
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_DIR);
		break;
	case EXT4_INODE_MODE_FILE:
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_REG_FILE);
		break;
	case EXT4_INODE_MODE_SOFTLINK:
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_SYMLINK);
		break;
	case EXT4_INODE_MODE_CHARDEV:
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_CHRDEV);
		break;
	case EXT4_INODE_MODE_BLOCKDEV:
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_BLKDEV);
		break;
	case EXT4_INODE_MODE_FIFO:
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_FIFO);
		break;
	case EXT4_INODE_MODE_SOCKET:
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_SOCK);
		break;
	default:
		/* FIXME: unsupported filetype */
		ext4_dir_en_set_inode_type(sb, en, EXT4_DE_UNKNOWN);
	}

	/* Set basic attributes */
	ext4_dir_en_set_inode(en, child->index);
	ext4_dir_en_set_entry_len(en, entry_len);
	ext4_dir_en_set_name_len(sb, en, (uint16_t)name_len);

	/* Write name */
	memcpy(en->name, name, name_len);
}

struct ext4_dir_insert_hint {
	uint32_t offset;
	uint16_t rec_len;
	uint16_t split_sz;
	uint8_t kind;
};

/* Scan one linear directory leaf block without modifying it.
 * Detects an existing entry with the same name and whether the block has
 * space for an entry of @name_len bytes (with the same rules used by
 * ext4_dir_try_insert_entry()). When @slot is non-NULL, records the first
 * insertion point so the caller can insert without scanning the block again. */
static int ext4_dir_scan_block(struct ext4_sblock *sb,
			       struct ext4_block *block,
			       const char *name, uint32_t name_len,
			       bool *found, bool *has_space,
			       struct ext4_dir_insert_hint *slot)
{
	uint32_t block_size = ext4_sb_get_block_size(sb);
	uint16_t required_len = sizeof(struct ext4_fake_dir_entry) + name_len;
	struct ext4_dir_en *start = (void *)block->data;
	struct ext4_dir_en *stop = (void *)(block->data + block_size);

	if ((required_len % 4) != 0)
		required_len += 4 - (required_len % 4);

	while (start < stop) {
		uint32_t inode = ext4_dir_en_get_inode(start);
		uint16_t rec_len = ext4_dir_en_get_entry_len(start);
		uint8_t itype = ext4_dir_en_get_inode_type(sb, start);

		if (rec_len == 0)
			return EINVAL;

		if (inode == 0) {
			if ((itype != EXT4_DIRENTRY_DIR_CSUM) &&
			    (rec_len >= required_len)) {
				*has_space = true;
				if (slot && slot->kind == 0) {
					slot->offset = (uint32_t)((uint8_t *)start -
								block->data);
					slot->rec_len = rec_len;
					slot->kind = 1;
				}
			}
		} else {
			uint16_t used_len =
			    ext4_dir_en_get_name_len(sb, start);
			uint16_t sz;
			uint16_t free_space;

			if ((used_len == name_len) &&
			    (memcmp(start->name, name, name_len) == 0)) {
				*found = true;
				return EOK;
			}

			sz = sizeof(struct ext4_fake_dir_entry) + used_len;
			if ((used_len % 4) != 0)
				sz += 4 - (used_len % 4);

			if (rec_len >= sz) {
				free_space = rec_len - sz;
				if (free_space >= required_len) {
					*has_space = true;
					if (slot && slot->kind == 0) {
						slot->offset =
						    (uint32_t)((uint8_t *)start -
							       block->data);
						slot->rec_len = rec_len;
						slot->split_sz = (uint16_t)sz;
						slot->kind = 2;
					}
				}
			}
		}

		start = (void *)((uint8_t *)start + rec_len);
	}

	return EOK;
}

static inline void ext4_dir_bloom_set(struct ext4_fs *fs, const char *name,
				      uint32_t name_len);
static inline bool ext4_dir_bloom_maybe(struct ext4_fs *fs, const char *name,
					uint32_t name_len);
static inline void ext4_dir_bloom_add(struct ext4_fs *fs, const char *name,
				      uint32_t name_len);

static int ext4_dir_insert_with_hint(struct ext4_sblock *sb,
				     struct ext4_inode_ref *parent,
				     struct ext4_block *block,
				     const struct ext4_dir_insert_hint *slot,
				     struct ext4_inode_ref *child,
				     const char *name, uint32_t name_len,
				     uint64_t fblock)
{
	uint32_t new_offset;
	if (slot->kind == 1) {
		struct ext4_dir_en *e = (void *)(block->data + slot->offset);
		ext4_dir_write_entry(sb, e, slot->rec_len, child, name,
				     name_len);
		new_offset = slot->offset;
	} else if (slot->kind == 2) {
		struct ext4_dir_en *e = (void *)(block->data + slot->offset);
		struct ext4_dir_en *ne =
		    (void *)((uint8_t *)e + slot->split_sz);
		ext4_dir_en_set_entry_len(e, slot->split_sz);
		ext4_dir_write_entry(sb, ne,
				     (uint16_t)(slot->rec_len - slot->split_sz),
				     child, name, name_len);
		new_offset = slot->offset + slot->split_sz;
	} else {
		return ENOSPC;
	}
	ext4_dir_set_csum_lazy(parent, block);
	struct ext4_fs *fs = parent->fs;
	fs->ins_hint_state = 1;
	fs->ins_hint_parent = parent->index;
	fs->ins_hint_fblock = fblock;
	fs->ins_hint_offset = new_offset;
	ext4_dir_bloom_add(fs, name, name_len);
	ext4_dir_cache_put(fs, parent->index, name, name_len, fblock,
			   new_offset, child->index);
	return EOK;
}

static uint32_t ext4_dir_name_hash(const char *name, uint32_t len)
{
	uint32_t h = 2166136261u;
	uint32_t i;
	for (i = 0; i < len; ++i) {
		h ^= (uint8_t)name[i];
		h *= 16777619u;
	}
	return h;
}

#define EXT4_DIR_BLOOM_BITS (sizeof(((struct ext4_fs *)0)->dir_bloom_bits) * 8u)

static inline uint32_t ext4_dir_bloom_mix(uint32_t h, uint32_t i,
					  uint32_t name_len)
{
	uint32_t x = h + i * 0x9e3779b1u + name_len * 0x85ebca6bu;
	x ^= x >> 16;
	x *= 0x7feb352du;
	x ^= x >> 15;
	return x & (EXT4_DIR_BLOOM_BITS - 1u);
}

static inline void ext4_dir_bloom_set(struct ext4_fs *fs, const char *name,
				      uint32_t name_len)
{
	uint32_t h = ext4_dir_name_hash(name, name_len);
	for (uint32_t i = 0; i < 3; i++) {
		uint32_t bit = ext4_dir_bloom_mix(h, i, name_len);
		fs->dir_bloom_bits[bit >> 5] |= 1u << (bit & 31u);
	}
}

static inline bool ext4_dir_bloom_maybe(struct ext4_fs *fs, const char *name,
					uint32_t name_len)
{
	uint32_t h = ext4_dir_name_hash(name, name_len);
	for (uint32_t i = 0; i < 3; i++) {
		uint32_t bit = ext4_dir_bloom_mix(h, i, name_len);
		if (!(fs->dir_bloom_bits[bit >> 5] & (1u << (bit & 31u))))
			return false;
	}
	return true;
}

static inline void ext4_dir_bloom_add(struct ext4_fs *fs, const char *name,
				      uint32_t name_len)
{
	ext4_dir_bloom_set(fs, name, name_len);
	if (fs->dir_bloom_state == 1) {
		fs->dir_bloom_count++;
		if (fs->dir_bloom_count > 4096)
			fs->dir_bloom_state = 0;
	}
}

static uint32_t ext4_dir_cache_index(uint32_t parent, uint32_t hash)
{
	return (hash ^ (parent * 2654435761u)) &
	       (EXT4_DIR_ENTRY_CACHE_SIZE - 1u);
}

void ext4_dir_cache_clear(struct ext4_fs *fs)
{
	memset(fs->dir_entry_cache, 0, sizeof(fs->dir_entry_cache));
	fs->dir_bloom_state = 0;
	fs->dir_bloom_parent = 0;
	fs->dir_bloom_count = 0;
	fs->ins_hint_state = 0;
	fs->ins_hint_parent = 0;
	fs->rm_hint_state = 0;
	fs->rm_hint_parent = 0;
}

void ext4_dir_cache_put(struct ext4_fs *fs, uint32_t parent, const char *name,
			uint32_t name_len, uint64_t fblock, uint32_t offset,
			uint32_t ino)
{
	if (name_len > 255 || !fblock)
		return;
	uint32_t h = ext4_dir_name_hash(name, name_len);
	struct ext4_dir_entry_cache_slot *s =
	    &fs->dir_entry_cache[ext4_dir_cache_index(parent, h)];
	s->parent = parent;
	s->hash = h;
	s->fblock = fblock;
	s->offset = offset;
	s->ino = ino;
	s->name_len = (uint16_t)name_len;
}

static inline bool ext4_dir_name_eq(const char *a, const char *b, uint32_t len)
{
	if (len == 1)
		return a[0] == b[0];
	if (len == 2)
		return a[0] == b[0] && a[1] == b[1];
	if (len <= 8) {
		uint32_t i;
		for (i = 0; i < len; ++i)
			if (a[i] != b[i])
				return false;
		return true;
	}
	return memcmp(a, b, len) == 0;
}

struct ext4_dir_scan_hint {
	uint32_t offset;
	uint32_t cap;
	uint8_t kind;
};

static int ext4_dir_scan_block_find(struct ext4_sblock *sb,
				    struct ext4_block *block,
				    size_t name_len, const char *name,
				    struct ext4_dir_en **res_entry,
				    struct ext4_dir_en **prev_entry,
				    struct ext4_dir_scan_hint *hint)
{
	uint32_t block_size = ext4_sb_get_block_size(sb);
	struct ext4_dir_en *de = (struct ext4_dir_en *)block->data;
	uint8_t *limit = (uint8_t *)block->data + block_size;
	struct ext4_dir_en *prev = NULL;

	*res_entry = NULL;
	if (prev_entry)
		*prev_entry = NULL;

	while ((uint8_t *)de < limit) {
		if ((uint8_t *)de + sizeof(struct ext4_fake_dir_entry) > limit)
			break;
		uint16_t de_len = ext4_dir_en_get_entry_len(de);
		if (de_len < sizeof(struct ext4_fake_dir_entry) ||
		    (uint8_t *)de + de_len > limit)
			return EINVAL;

		uint32_t inode = ext4_dir_en_get_inode(de);
		if (inode != 0) {
			uint16_t el = ext4_dir_en_get_name_len(sb, de);
			if (el == name_len &&
			    (uint32_t)el <= (uint32_t)de_len -
				(uint32_t)sizeof(struct ext4_fake_dir_entry) &&
			    ext4_dir_name_eq(name, (const char *)de->name,
					     (uint32_t)name_len)) {
				*res_entry = de;
				if (prev_entry)
					*prev_entry = prev;
				return EOK;
			}
		}
		prev = de;
		de = (struct ext4_dir_en *)((uint8_t *)de + de_len);
	}

	if (hint && prev) {
		uint16_t rec_len = ext4_dir_en_get_entry_len(prev);
		uint32_t inode = ext4_dir_en_get_inode(prev);
		uint32_t off = (uint32_t)((uint8_t *)prev - block->data);
		if (inode == 0) {
			uint8_t itype = ext4_dir_en_get_inode_type(sb, prev);
			if (itype != EXT4_DIRENTRY_DIR_CSUM) {
				hint->cap = rec_len;
				hint->offset = off;
				hint->kind = 2;
			}
		} else {
			uint16_t el = ext4_dir_en_get_name_len(sb, prev);
			uint32_t sz = sizeof(struct ext4_fake_dir_entry) + el;
			if (sz & 3u)
				sz += 4u - (sz & 3u);
			if ((uint32_t)rec_len > sz) {
				hint->cap = (uint32_t)rec_len - sz;
				hint->offset = off;
				hint->kind = 3;
			}
		}
	}

	return ENOENT;
}

static int ext4_dir_bloom_build(struct ext4_inode_ref *parent,
				uint32_t required_len)
{
	struct ext4_fs *fs = parent->fs;
	struct ext4_sblock *sb = &fs->sb;
	uint32_t block_size = ext4_sb_get_block_size(sb);
	uint64_t inode_size = ext4_inode_get_size(sb, parent->inode);
	uint32_t total_blocks = (uint32_t)(inode_size / block_size);

	memset(fs->dir_bloom_bits, 0, sizeof(fs->dir_bloom_bits));
	fs->dir_bloom_parent = parent->index;
	fs->dir_bloom_count = 0;
	fs->dir_bloom_state = 1;
	fs->ins_hint_state = 0;
	fs->ins_hint_parent = parent->index;

	for (uint32_t iblock = 0; iblock < total_blocks; ++iblock) {
		ext4_fsblk_t fblock;
		int r = ext4_fs_get_inode_dblk_idx(parent, iblock, &fblock,
						   false);
		if (r != EOK)
			return r;
		struct ext4_block b;
		r = ext4_trans_block_get(fs->bdev, &b, fblock);
		if (r != EOK)
			return r;
		uint8_t *p = b.data;
		uint8_t *end = b.data + block_size;
		while (p + sizeof(struct ext4_fake_dir_entry) <= end) {
			struct ext4_dir_en *e = (void *)p;
			uint16_t rec_len = ext4_dir_en_get_entry_len(e);
			if (rec_len < sizeof(struct ext4_fake_dir_entry) ||
			    p + rec_len > end)
				break;
			uint32_t inode = ext4_dir_en_get_inode(e);
			if (inode != 0) {
				uint16_t nl = ext4_dir_en_get_name_len(sb, e);
				if (nl <= rec_len -
					      sizeof(struct ext4_fake_dir_entry)) {
					ext4_dir_bloom_set(
					    fs, (const char *)e->name, nl);
					if (!fs->ins_hint_state) {
						uint32_t sz =
						    sizeof(struct
							   ext4_fake_dir_entry) +
						    nl;
						if (sz & 3u)
							sz += 4u - (sz & 3u);
						if (rec_len >= sz &&
						    rec_len - sz >=
							required_len) {
							fs->ins_hint_state = 1;
							fs->ins_hint_fblock =
							    fblock;
							fs->ins_hint_offset =
							    (uint32_t)(p -
								       b.data);
						}
					}
				}
			} else if (!fs->ins_hint_state) {
				uint8_t itype =
				    ext4_dir_en_get_inode_type(sb, e);
				if (itype != EXT4_DIRENTRY_DIR_CSUM &&
				    rec_len >= required_len) {
					fs->ins_hint_state = 1;
					fs->ins_hint_fblock = fblock;
					fs->ins_hint_offset =
					    (uint32_t)(p - b.data);
				}
			}
			p += rec_len;
		}
		r = ext4_block_set(fs->bdev, &b);
		if (r != EOK)
			return r;
	}
	return EOK;
}

static int ext4_dir_try_insert_from_hint(struct ext4_inode_ref *parent,
					 struct ext4_inode_ref *child,
					 const char *name, uint32_t name_len,
					 uint32_t required_len)
{
	struct ext4_fs *fs = parent->fs;
	struct ext4_sblock *sb = &fs->sb;
	uint32_t block_size = ext4_sb_get_block_size(sb);
	if (!fs->ins_hint_state || fs->ins_hint_parent != parent->index)
		return ENOTSUP;
	uint64_t fblock = fs->ins_hint_fblock;
	uint32_t offset = fs->ins_hint_offset;
	struct ext4_block b;
	int r = ext4_trans_block_get(fs->bdev, &b, fblock);
	if (r != EOK)
		return r;
	if (offset + sizeof(struct ext4_fake_dir_entry) > block_size) {
		ext4_block_set(fs->bdev, &b);
		return ENOTSUP;
	}
	struct ext4_dir_en *e = (void *)(b.data + offset);
	uint16_t rec_len = ext4_dir_en_get_entry_len(e);
	uint32_t inode = ext4_dir_en_get_inode(e);
	uint32_t new_offset;
	if (inode == 0) {
		uint8_t itype = ext4_dir_en_get_inode_type(sb, e);
		if (itype == EXT4_DIRENTRY_DIR_CSUM ||
		    rec_len < required_len) {
			ext4_block_set(fs->bdev, &b);
			return ENOTSUP;
		}
		ext4_dir_write_entry(sb, e, rec_len, child, name, name_len);
		new_offset = offset;
	} else {
		uint16_t used_len = ext4_dir_en_get_name_len(sb, e);
		uint32_t sz = sizeof(struct ext4_fake_dir_entry) + used_len;
		if (sz & 3u)
			sz += 4u - (sz & 3u);
		if (used_len > rec_len - sizeof(struct ext4_fake_dir_entry) ||
		    rec_len < sz || rec_len - sz < required_len) {
			ext4_block_set(fs->bdev, &b);
			return ENOTSUP;
		}
		struct ext4_dir_en *ne = (void *)((uint8_t *)e + sz);
		ext4_dir_en_set_entry_len(e, (uint16_t)sz);
		ext4_dir_write_entry(sb, ne, (uint16_t)(rec_len - sz), child,
				     name, name_len);
		new_offset = offset + sz;
	}
	ext4_dir_set_csum_lazy(parent, &b);
	fs->ins_hint_offset = new_offset;
	ext4_dir_bloom_add(fs, name, name_len);
	ext4_dir_cache_put(fs, parent->index, name, name_len, fblock,
			   new_offset, child->index);
	r = ext4_block_set(fs->bdev, &b);
	return r;
}

int ext4_dir_add_entry(struct ext4_inode_ref *parent, const char *name,
		       uint32_t name_len, struct ext4_inode_ref *child)
{
	int r;
	struct ext4_fs *fs = parent->fs;
	struct ext4_sblock *sb = &parent->fs->sb;
	bool hint_ok = false;
	uint64_t hint_fblock = 0;
	uint32_t hint_offset = 0;
	uint32_t hint_cap = 0;
	uint32_t hint_new_off = 0;
	uint8_t hint_kind = 0;

	if (fs->dir_hint_state && fs->dir_hint_parent == parent->index &&
	    fs->dir_hint_name_len == name_len &&
	    name_len <= sizeof(fs->dir_hint_name) &&
	    memcmp(fs->dir_hint_name, name, name_len) == 0) {
		hint_ok = true;
		hint_fblock = fs->dir_hint_fblock;
		hint_offset = fs->dir_hint_offset;
		hint_cap = fs->dir_hint_cap;
		hint_kind = fs->dir_hint_state;
	}
	ext4_fs_invalidate_dir_hint(fs);

#if CONFIG_DIR_INDEX_ENABLE
	/* Index adding (if allowed) */
	if ((ext4_sb_feature_com(sb, EXT4_FCOM_DIR_INDEX)) &&
	    (ext4_inode_has_flag(parent->inode, EXT4_INODE_FLAG_INDEX))) {
		struct ext4_dir_search_result existing;

		/* Reject duplicate names before touching the htree. */
		r = ext4_dir_find_entry(&existing, parent, name, name_len);
		if (r == EOK) {
			ext4_dir_destroy_result(parent, &existing);
			return EEXIST;
		}
		if (r != ENOENT)
			return r;

		if ((ext4_sb_feature_com(sb, EXT4_FCOM_DIR_INDEX)) &&
		    (ext4_inode_has_flag(parent->inode,
					 EXT4_INODE_FLAG_INDEX))) {
			r = ext4_dir_dx_add_entry(parent, child, name,
						  name_len);

			/* Check if index is not corrupted */
			if (r != EXT4_ERR_BAD_DX_DIR) {
				if (r != EOK)
					return r;
				fs->dir_bloom_state = 0;
				fs->ins_hint_state = 0;
				return EOK;
			}

			/* Needed to clear dir index flag if corrupted */
			ext4_inode_clear_flag(parent->inode,
					      EXT4_INODE_FLAG_INDEX);
			parent->dirty = true;
			fs->dir_bloom_state = 0;
			fs->ins_hint_state = 0;
		}
	}
#endif

	/* Linear algorithm */
	uint32_t iblock = 0;
	ext4_fsblk_t fblock = 0;
	uint32_t block_size = ext4_sb_get_block_size(sb);
	uint64_t inode_size = ext4_inode_get_size(sb, parent->inode);
	uint32_t total_blocks = (uint32_t)(inode_size / block_size);

	{
		uint32_t required_len =
		    sizeof(struct ext4_fake_dir_entry) + name_len;
		if (required_len % 4)
			required_len += 4 - (required_len % 4);
		if (!fs->dir_bloom_state ||
		    fs->dir_bloom_parent != parent->index ||
		    fs->dir_bloom_count > 4096) {
			r = ext4_dir_bloom_build(parent, required_len);
			if (r != EOK)
				return r;
		}
		if (!ext4_dir_bloom_maybe(fs, name, name_len)) {
			r = ext4_dir_try_insert_from_hint(parent, child,
							  name, name_len,
							  required_len);
			if (r == EOK)
				return EOK;
			if (r != ENOTSUP)
				return r;
		}
	}

	if (hint_ok && (hint_kind == 2 || hint_kind == 3)) {
		uint16_t required_len =
		    sizeof(struct ext4_fake_dir_entry) + name_len;
		if ((required_len % 4) != 0)
			required_len += 4 - (required_len % 4);

		if (required_len <= hint_cap &&
		    hint_offset + sizeof(struct ext4_fake_dir_entry) <=
			block_size) {
			struct ext4_block hb;
			int hr = ext4_trans_block_get(fs->bdev, &hb,
						      hint_fblock);
			if (hr == EOK) {
				bool done = false;
				struct ext4_dir_en *e =
				    (void *)(hb.data + hint_offset);

				if (hint_kind == 2) {
					uint32_t inode =
					    ext4_dir_en_get_inode(e);
					uint16_t rec_len =
					    ext4_dir_en_get_entry_len(e);
					uint8_t itype =
					    ext4_dir_en_get_inode_type(sb, e);
					if (inode == 0 &&
					    itype != EXT4_DIRENTRY_DIR_CSUM &&
					    rec_len >= required_len &&
					    hint_offset + rec_len <= block_size) {
						ext4_dir_write_entry(sb, e,
								     rec_len,
								     child,
								     name,
								     name_len);
						ext4_dir_set_csum_lazy(parent,
								       &hb);
						hint_new_off = hint_offset;
						done = true;
					}
				} else {
					uint32_t inode =
					    ext4_dir_en_get_inode(e);
					if (inode != 0) {
						uint16_t used_len =
						    ext4_dir_en_get_name_len(
							sb, e);
						uint16_t rec_len =
						    ext4_dir_en_get_entry_len(e);
						if (rec_len >=
						    sizeof(struct
							   ext4_fake_dir_entry)) {
							uint32_t sz =
							    sizeof(struct
								   ext4_fake_dir_entry) +
							    used_len;
							if (sz & 3u)
								sz += 4u -
								      (sz & 3u);
							if (used_len <=
								rec_len -
								    sizeof(struct ext4_fake_dir_entry) &&
							    hint_offset + rec_len <=
								block_size &&
							    rec_len >= sz &&
							    (uint32_t)rec_len - sz >=
								required_len) {
								struct ext4_dir_en *ne =
								    (void *)((uint8_t *)e + sz);
								ext4_dir_en_set_entry_len(
								    e, (uint16_t)sz);
								ext4_dir_write_entry(
								    sb, ne,
								    (uint16_t)(rec_len - sz),
								    child, name,
								    name_len);
								ext4_dir_set_csum_lazy(
								    parent, &hb);
								hint_new_off =
								    hint_offset +
								    sz;
								done = true;
							}
						}
					}
				}

				int hsr = ext4_block_set(fs->bdev, &hb);
				if (done) {
					fs->dir_bloom_state = 0;
					fs->ins_hint_state = 1;
					fs->ins_hint_parent = parent->index;
					fs->ins_hint_fblock = hint_fblock;
					fs->ins_hint_offset = hint_new_off;
					if (hsr == EOK)
						ext4_dir_cache_put(
						    fs, parent->index, name,
						    name_len, hint_fblock,
						    hint_new_off, child->index);
					return hsr;
				}
				if (hsr != EOK)
					return hsr;
			}
		}
	}

	bool has_space = false;
	ext4_fsblk_t space_fblock = 0;

	/* Fast path for the common single-block directory. */
	if (total_blocks == 1) {
		bool found = false;
		bool block_has_space = false;
		struct ext4_block block;
		int rs;

		r = ext4_fs_get_inode_dblk_idx(parent, 0, &fblock, false);
		if (r != EOK)
			return r;
		r = ext4_trans_block_get(fs->bdev, &block, fblock);
		if (r != EOK)
			return r;
		if (!ext4_dir_verify_block(parent, &block))
			ext4_dbg(DEBUG_DIR,
				 DBG_WARN "Leaf block checksum failed."
				 "Inode: %" PRIu32"\n", parent->index);
		struct ext4_dir_insert_hint slot = {0, 0, 0, 0};
		r = ext4_dir_scan_block(sb, &block, name, name_len,
					&found, &block_has_space, &slot);
		if (r != EOK) {
			rs = ext4_block_set(fs->bdev, &block);
			return r;
		}
		if (found) {
			rs = ext4_block_set(fs->bdev, &block);
			return rs != EOK ? rs : EEXIST;
		}
		if (block_has_space) {
			r = ext4_dir_insert_with_hint(sb, parent, &block,
						      &slot, child, name,
						      name_len, fblock);
			if (r == ENOSPC) {
				fs->ins_hint_state = 0;
				r = ext4_dir_try_insert_entry(
				    sb, parent, &block, child, name, name_len);
			}
			rs = ext4_block_set(fs->bdev, &block);
			if (r == EOK)
				return rs;
			if (r != ENOSPC)
				return r;
			if (rs != EOK)
				return rs;
			goto append_dir_block;
		}
		rs = ext4_block_set(fs->bdev, &block);
		if (rs != EOK)
			return rs;
		goto append_dir_block;
	}

	/* Single pass: reject duplicate names and remember a block with space */
	struct ext4_dir_insert_hint space_slot = {0, 0, 0, 0};
	for (iblock = 0; iblock < total_blocks; ++iblock) {
		bool found = false;
		bool block_has_space = false;
		struct ext4_dir_insert_hint block_slot = {0, 0, 0, 0};
		struct ext4_block block;
		int rs;

		r = ext4_fs_get_inode_dblk_idx(parent, iblock, &fblock, false);
		if (r != EOK)
			return r;

		r = ext4_trans_block_get(fs->bdev, &block, fblock);
		if (r != EOK)
			return r;

		if (!ext4_dir_verify_block(parent, &block)) {
			ext4_dbg(DEBUG_DIR,
				 DBG_WARN "Leaf block checksum failed."
				 "Inode: %" PRIu32", "
				 "Block: %" PRIu32"\n",
				 parent->index,
				 iblock);
		}

		r = ext4_dir_scan_block(sb, &block, name, name_len,
					&found, &block_has_space, &block_slot);
		rs = ext4_block_set(fs->bdev, &block);
		if (r != EOK)
			return r;
		if (rs != EOK)
			return rs;
		if (found)
			return EEXIST;
		if (block_has_space && !has_space) {
			has_space = true;
			space_fblock = fblock;
			space_slot = block_slot;
		}
	}

	if (has_space) {
		struct ext4_block block;
		int rs;

		r = ext4_trans_block_get(fs->bdev, &block, space_fblock);
		if (r != EOK)
			return r;

		if (!ext4_dir_verify_block(parent, &block)) {
			ext4_dbg(DEBUG_DIR,
				 DBG_WARN "Leaf block checksum failed."
				 "Inode: %" PRIu32"\n",
				 parent->index);
		}

		r = ext4_dir_insert_with_hint(sb, parent, &block, &space_slot,
					      child, name, name_len,
					      space_fblock);
		if (r == ENOSPC) {
			fs->ins_hint_state = 0;
			r = ext4_dir_try_insert_entry(sb, parent, &block,
						      child, name, name_len);
		}
		rs = ext4_block_set(fs->bdev, &block);
		if (r == EOK && rs == EOK)
			return EOK;
		if (r != EOK && r != ENOSPC)
			return r;
		if (rs != EOK)
			return rs;
	}

	/* No free block found - needed to allocate next data block */
append_dir_block:

	iblock = 0;
	fblock = 0;
	r = ext4_fs_append_inode_dblk(parent, &fblock, &iblock);
	if (r != EOK)
		return r;

	/* Load new block */
	struct ext4_block b;

	r = ext4_trans_block_get_noread(fs->bdev, &b, fblock);
	if (r != EOK)
		return r;

	/* Fill block with zeroes */
	memset(b.data, 0, block_size);
	struct ext4_dir_en *blk_en = (void *)b.data;

	/* Save new block */
	if (ext4_sb_feature_ro_com(sb, EXT4_FRO_COM_METADATA_CSUM)) {
		uint16_t el = block_size - sizeof(struct ext4_dir_entry_tail);
		ext4_dir_write_entry(sb, blk_en, el, child, name, name_len);
		ext4_dir_init_entry_tail(EXT4_DIRENT_TAIL(b.data, block_size));
	} else {
		ext4_dir_write_entry(sb, blk_en, block_size, child, name,
				name_len);
	}

	ext4_dir_set_csum_lazy(parent, &b);
	fs->ins_hint_state = 1;
	fs->ins_hint_parent = parent->index;
	fs->ins_hint_fblock = fblock;
	fs->ins_hint_offset = 0;
	ext4_dir_bloom_add(fs, name, name_len);
	ext4_dir_cache_put(fs, parent->index, name, name_len, fblock, 0,
			   child->index);
	r = ext4_block_set(fs->bdev, &b);

	return r;
}

/* Validate the next entry after the previous removed one.  A miss only
 * disables the shortcut for this lookup; the caller then uses the regular
 * directory search, so names and slots keep their Linux/ext4 semantics. */
static int ext4_dir_cursor_find(struct ext4_dir_search_result *result,
				struct ext4_inode_ref *parent,
				const char *name, uint32_t name_len)
{
	struct ext4_fs *fs = parent->fs;
	struct ext4_sblock *sb = &fs->sb;
	if (!fs->rm_hint_state || fs->rm_hint_parent != parent->index)
		return ENOENT;

	uint32_t block_size = ext4_sb_get_block_size(sb);
	uint64_t inode_size = ext4_inode_get_size(sb, parent->inode);
	uint32_t total_blocks = (uint32_t)(inode_size / block_size);
	uint32_t iblock = fs->rm_hint_iblock;
	uint32_t offset = fs->rm_hint_offset;
	if (offset >= block_size) {
		++iblock;
		offset = 0;
	}
	if (iblock >= total_blocks ||
	    offset + sizeof(struct ext4_fake_dir_entry) > block_size)
		return ENOENT;

	ext4_fsblk_t fblock;
	int r = ext4_fs_get_inode_dblk_idx(parent, iblock, &fblock, false);
	if (r != EOK)
		return ENOENT;
	struct ext4_block b;
	r = ext4_trans_block_get(fs->bdev, &b, fblock);
	if (r != EOK)
		return ENOENT;
	if (!ext4_dir_verify_block(parent, &b)) {
		ext4_dbg(DEBUG_DIR, DBG_WARN "Leaf block checksum failed."
			 "Inode: %" PRIu32", Block: %" PRIu32"\n",
			 parent->index, iblock);
	}

	struct ext4_dir_en *e = (void *)(b.data + offset);
	uint16_t rec_len = ext4_dir_en_get_entry_len(e);
	uint32_t inode = ext4_dir_en_get_inode(e);
	if (rec_len < sizeof(struct ext4_fake_dir_entry) ||
	    offset + rec_len > block_size || inode == 0)
		goto miss;
	uint16_t el = ext4_dir_en_get_name_len(sb, e);
	if (el != name_len ||
	    (uint32_t)el > (uint32_t)rec_len -
			   (uint32_t)sizeof(struct ext4_fake_dir_entry) ||
	    !ext4_dir_name_eq(name, (const char *)e->name, name_len))
		goto miss;

	result->block = b;
	result->dentry = e;
	result->prev = NULL;
	result->iblock = iblock;
	if (offset > 0) {
		uint32_t poff = fs->rm_hint_prev_offset;
		if (poff < offset &&
		    poff + sizeof(struct ext4_fake_dir_entry) <= block_size) {
			struct ext4_dir_en *p = (void *)(b.data + poff);
			uint16_t plen = ext4_dir_en_get_entry_len(p);
			if (plen >= sizeof(struct ext4_fake_dir_entry) &&
			    poff + plen <= block_size && poff + plen == offset)
				result->prev = p;
		}
	}
	return EOK;

miss:
	ext4_block_set(fs->bdev, &b);
	return ENOENT;
}

int ext4_dir_find_entry(struct ext4_dir_search_result *result,
			struct ext4_inode_ref *parent, const char *name,
			uint32_t name_len)
{
	int r;
	struct ext4_sblock *sb = &parent->fs->sb;
	struct ext4_fs *fs = parent->fs;

	/* Entry clear */
	result->block.lb_id = 0;
	result->dentry = NULL;
	result->prev = NULL;
	result->iblock = 0xFFFFFFFFu;

	if (fs->dir_hint_state &&
	    fs->dir_hint_parent == parent->index &&
	    fs->dir_hint_name_len == name_len &&
	    name_len <= sizeof(fs->dir_hint_name) &&
	    memcmp(fs->dir_hint_name, name, name_len) == 0)
		return ENOENT;

#if CONFIG_DIR_INDEX_ENABLE
	/* Index search */
	if ((ext4_sb_feature_com(sb, EXT4_FCOM_DIR_INDEX)) &&
	    (ext4_inode_has_flag(parent->inode, EXT4_INODE_FLAG_INDEX))) {
		r = ext4_dir_dx_find_entry(result, parent, name_len, name);
		/* Check if index is not corrupted */
		if (r != EXT4_ERR_BAD_DX_DIR) {
			if (r != EOK)
				return r;

			return EOK;
		}

		/* Needed to clear dir index flag if corrupted */
		ext4_inode_clear_flag(parent->inode, EXT4_INODE_FLAG_INDEX);
		parent->dirty = true;
	}
#endif

	/* Linear algorithm */

	uint32_t iblock;
	ext4_fsblk_t fblock;
	uint32_t block_size = ext4_sb_get_block_size(sb);
	uint64_t inode_size = ext4_inode_get_size(sb, parent->inode);
	uint32_t total_blocks = (uint32_t)(inode_size / block_size);

	if (ext4_dir_cursor_find(result, parent, name, name_len) == EOK)
		return EOK;

	if (name_len <= 255) {
		uint32_t h = ext4_dir_name_hash(name, name_len);
		struct ext4_dir_entry_cache_slot *cs =
		    &fs->dir_entry_cache[ext4_dir_cache_index(parent->index, h)];
		if (cs->parent == parent->index && cs->hash == h &&
		    cs->fblock && cs->name_len == name_len) {
			struct ext4_block cb;
			int cr = ext4_trans_block_get(parent->fs->bdev, &cb,
						      cs->fblock);
			if (cr == EOK) {
				bool hit = false;
				if (cs->offset +
					sizeof(struct ext4_fake_dir_entry) <=
				    block_size) {
					struct ext4_dir_en *e =
					    (void *)(cb.data + cs->offset);
					uint32_t ino =
					    ext4_dir_en_get_inode(e);
					uint16_t rec_len =
					    ext4_dir_en_get_entry_len(e);
					if (ino != 0 && ino == cs->ino &&
					    rec_len >=
						sizeof(struct
						       ext4_fake_dir_entry)) {
						uint16_t el =
						    ext4_dir_en_get_name_len(
							sb, e);
						if (el == name_len &&
						    el <= rec_len -
							sizeof(struct ext4_fake_dir_entry) &&
						    ext4_dir_name_eq(
							name,
							(const char *)e->name,
							name_len)) {
							result->block = cb;
							result->dentry = e;
							hit = true;
						}
					}
				}
				if (hit)
					return EOK;
				cr = ext4_block_set(parent->fs->bdev, &cb);
				if (cr != EOK)
					return cr;
			}
		}
	}

	struct ext4_dir_scan_hint hint = {0, 0, 0};
	ext4_fsblk_t best_fblock = 0;

	/* Walk through all data blocks */
	for (iblock = 0; iblock < total_blocks; ++iblock) {
		/* Load block address */
		r = ext4_fs_get_inode_dblk_idx(parent, iblock, &fblock, false);
		if (r != EOK)
			return r;

		/* Load data block */
		struct ext4_block b;
		r = ext4_trans_block_get(parent->fs->bdev, &b, fblock);
		if (r != EOK)
			return r;

		if (!ext4_dir_verify_block(parent, &b)) {
			ext4_dbg(DEBUG_DIR,
				 DBG_WARN "Leaf block checksum failed."
				 "Inode: %" PRIu32", "
				 "Block: %" PRIu32"\n",
				 parent->index,
				 iblock);
		}

		/* Try to find entry in block */
		struct ext4_dir_en *res_entry = NULL;
		struct ext4_dir_en *prev_entry = NULL;
		struct ext4_dir_scan_hint block_hint = {0, 0, 0};
		r = ext4_dir_scan_block_find(sb, &b, name_len, name,
					     &res_entry, &prev_entry,
					     &block_hint);
		if (r == EOK) {
			result->block = b;
			result->dentry = res_entry;
			result->prev = prev_entry;
			result->iblock = iblock;
			return EOK;
		}

		if (block_hint.kind != 0 && block_hint.cap > hint.cap) {
			hint = block_hint;
			best_fblock = fblock;
		}

		/* Entry not found - put block and continue to the next block */

		r = ext4_block_set(parent->fs->bdev, &b);
		if (r != EOK)
			return r;
	}

	if (name_len <= sizeof(fs->dir_hint_name)) {
		memcpy(fs->dir_hint_name, name, name_len);
		fs->dir_hint_name_len = name_len;
		fs->dir_hint_parent = parent->index;
		fs->dir_hint_fblock = best_fblock;
		fs->dir_hint_offset = hint.offset;
		fs->dir_hint_cap = hint.cap;
		fs->dir_hint_state = hint.kind ? hint.kind : 1;
	}

	return ENOENT;
}

int ext4_dir_remove_found_entry(struct ext4_inode_ref *parent,
				struct ext4_dir_search_result *result)
{
	struct ext4_sblock *sb = &parent->fs->sb;

	if (!ext4_inode_is_type(sb, parent->inode, EXT4_INODE_MODE_DIRECTORY))
		return ENOTDIR;
	if (!result->dentry || !result->block.lb_id)
		return ENOENT;

	ext4_fs_invalidate_dir_hint(parent->fs);
	parent->fs->ins_hint_state = 0;

	/* Store entry position and original length before modifying the slot. */
	uint32_t pos = (uint8_t *)result->dentry - result->block.data;
	uint16_t del_len = ext4_dir_en_get_entry_len(result->dentry);

	/* Invalidate entry */
	ext4_dir_en_set_inode(result->dentry, 0);

	uint32_t pred_off = 0;

	/*
	 * If entry is not the first in block, it must be merged
	 * with previous entry
	 */
	if (pos != 0) {
		uint32_t offset = 0;
		bool merged = false;

		if (result->prev &&
		    (uint8_t *)result->prev >= result->block.data &&
		    (uint8_t *)result->prev <
			result->block.data + ext4_sb_get_block_size(sb)) {
			offset = (uint32_t)((uint8_t *)result->prev -
					    result->block.data);
			uint16_t prev_len =
			    ext4_dir_en_get_entry_len(result->prev);
			if (offset + prev_len == pos) {
				ext4_dir_en_set_entry_len(result->prev,
							  prev_len + del_len);
				pred_off = offset;
				merged = true;
			}
		}

		if (!merged) {
		/* Start from the first entry in block */
		struct ext4_dir_en *tmp_de = (void *)result->block.data;
		uint16_t de_len = ext4_dir_en_get_entry_len(tmp_de);

		/* Find direct predecessor of removed entry */
		while ((offset + de_len) < pos) {
			offset += ext4_dir_en_get_entry_len(tmp_de);
			tmp_de = (void *)(result->block.data + offset);
			de_len = ext4_dir_en_get_entry_len(tmp_de);
		}

		ext4_assert(de_len + offset == pos);

		/* Add to removed entry length to predecessor's length */
		ext4_dir_en_set_entry_len(tmp_de, de_len + del_len);
		pred_off = offset;
		}
	}

	ext4_dir_set_csum_lazy(parent, &result->block);

	struct ext4_fs *fs = parent->fs;
	if (result->iblock != 0xFFFFFFFFu) {
		fs->rm_hint_parent = parent->index;
		fs->rm_hint_iblock = result->iblock;
		fs->rm_hint_fblock = result->block.lb_id;
		fs->rm_hint_offset = pos + del_len;
		fs->rm_hint_prev_offset = pred_off;
		fs->rm_hint_state = 1;
	} else {
		fs->rm_hint_state = 0;
	}
	return EOK;
}

int ext4_dir_remove_entry(struct ext4_inode_ref *parent, const char *name,
			  uint32_t name_len)
{
	struct ext4_sblock *sb = &parent->fs->sb;
	/* Check if removing from directory */
	if (!ext4_inode_is_type(sb, parent->inode, EXT4_INODE_MODE_DIRECTORY))
		return ENOTDIR;

	/* Try to find entry */
	struct ext4_dir_search_result result;
	int rc = ext4_dir_find_entry(&result, parent, name, name_len);
	if (rc != EOK)
		return rc;

	rc = ext4_dir_remove_found_entry(parent, &result);
	if (rc != EOK) {
		ext4_dir_destroy_result(parent, &result);
		return rc;
	}

	return ext4_dir_destroy_result(parent, &result);
}

int ext4_dir_try_insert_entry(struct ext4_sblock *sb,
			      struct ext4_inode_ref *inode_ref,
			      struct ext4_block *dst_blk,
			      struct ext4_inode_ref *child, const char *name,
			      uint32_t name_len)
{
	/* Compute required length entry and align it to 4 bytes */
	uint32_t block_size = ext4_sb_get_block_size(sb);
	uint16_t required_len = sizeof(struct ext4_fake_dir_entry) + name_len;

	if ((required_len % 4) != 0)
		required_len += 4 - (required_len % 4);

	/* Initialize pointers, stop means to upper bound */
	struct ext4_dir_en *start = (void *)dst_blk->data;
	struct ext4_dir_en *stop = (void *)(dst_blk->data + block_size);

	/*
	 * Walk through the block and check for invalid entries
	 * or entries with free space for new entry
	 */
	while (start < stop) {
		uint32_t inode = ext4_dir_en_get_inode(start);
		uint16_t rec_len = ext4_dir_en_get_entry_len(start);
		uint8_t itype = ext4_dir_en_get_inode_type(sb, start);

		/* If invalid and large enough entry, use it */
		if ((inode == 0) && (itype != EXT4_DIRENTRY_DIR_CSUM) &&
		    (rec_len >= required_len)) {
			ext4_dir_write_entry(sb, start, rec_len, child, name,
					     name_len);
			ext4_dir_set_csum_lazy(inode_ref, dst_blk);

			return EOK;
		}

		/* Valid entry, try to split it */
		if (inode != 0) {
			uint16_t used_len;
			used_len = ext4_dir_en_get_name_len(sb, start);

			uint16_t sz;
			sz = sizeof(struct ext4_fake_dir_entry) + used_len;

			if ((used_len % 4) != 0)
				sz += 4 - (used_len % 4);

			uint16_t free_space = rec_len - sz;

			/* There is free space for new entry */
			if (free_space >= required_len) {
				/* Cut tail of current entry */
				struct ext4_dir_en * new_entry;
				new_entry = (void *)((uint8_t *)start + sz);
				ext4_dir_en_set_entry_len(start, sz);
				ext4_dir_write_entry(sb, new_entry, free_space,
						     child, name, name_len);

				ext4_dir_set_csum_lazy(inode_ref, dst_blk);
				return EOK;
			}
		}

		/* Jump to the next entry */
		start = (void *)((uint8_t *)start + rec_len);
	}

	/* No free space found for new entry */
	return ENOSPC;
}

int ext4_dir_find_in_block(struct ext4_block *block, struct ext4_sblock *sb,
			   size_t name_len, const char *name,
			   struct ext4_dir_en **res_entry)
{
	/* Start from the first entry in block */
	struct ext4_dir_en *de = (struct ext4_dir_en *)block->data;

	/* Set upper bound for cycling */
	uint8_t *addr_limit = block->data + ext4_sb_get_block_size(sb);

	/* Walk through the block and check entries */
	while ((uint8_t *)de < addr_limit) {
		/* Termination condition */
		if ((uint8_t *)de + name_len > addr_limit)
			break;

		/* Valid entry - check it */
		if (ext4_dir_en_get_inode(de) != 0) {
			/* For more efficient compare only lengths firstly*/
			uint16_t el = ext4_dir_en_get_name_len(sb, de);
			if (el == name_len) {
				/* Compare names */
				if (memcmp(name, de->name, name_len) == 0) {
					*res_entry = de;
					return EOK;
				}
			}
		}

		uint16_t de_len = ext4_dir_en_get_entry_len(de);

		/* Corrupted entry */
		if (de_len == 0)
			return EINVAL;

		/* Jump to next entry */
		de = (struct ext4_dir_en *)((uint8_t *)de + de_len);
	}

	/* Entry not found */
	return ENOENT;
}

int ext4_dir_destroy_result(struct ext4_inode_ref *parent,
			    struct ext4_dir_search_result *result)
{
	if (result->block.lb_id)
		return ext4_block_set(parent->fs->bdev, &result->block);

	return EOK;
}

/**
 * @}
 */
