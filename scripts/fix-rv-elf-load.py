#!/usr/bin/env python3
"""Make the RV QEMU ELF entry and load addresses physical while keeping its VMA."""

import os
import stat
import struct
import sys
import tempfile
from pathlib import Path

ELF_HEADER = struct.Struct("<16sHHIQQQIHHHHHH")
PROGRAM_HEADER = struct.Struct("<IIQQQQQQ")
PT_LOAD = 1
EM_RISCV = 243


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit(f"Usage: {sys.argv[0]} <kernel.elf> <virtual-offset>")

    elf_path = Path(sys.argv[1])
    load_offset = int(sys.argv[2], 0)
    contents = bytearray(elf_path.read_bytes())

    if len(contents) < ELF_HEADER.size:
        raise SystemExit(f"{elf_path}: truncated ELF header")

    (
        ident,
        _elf_type,
        machine,
        _version,
        entry,
        phoff,
        _shoff,
        _flags,
        _ehsize,
        phentsize,
        phnum,
        _shentsize,
        _shnum,
        _shstrndx,
    ) = ELF_HEADER.unpack_from(contents)

    if ident[:4] != b"\x7fELF" or ident[4:6] != b"\x02\x01":
        raise SystemExit(f"{elf_path}: expected a little-endian ELF64 file")
    if machine != EM_RISCV:
        raise SystemExit(f"{elf_path}: expected a RISC-V ELF (machine {EM_RISCV})")
    if phentsize < PROGRAM_HEADER.size or phoff + phentsize * phnum > len(contents):
        raise SystemExit(f"{elf_path}: invalid ELF program header table")
    if load_offset <= 0 or entry < load_offset:
        raise SystemExit(f"{elf_path}: invalid physical load offset {load_offset:#x}")

    struct.pack_into("<Q", contents, 24, entry - load_offset)
    load_count = 0
    for index in range(phnum):
        offset = phoff + index * phentsize
        header = PROGRAM_HEADER.unpack_from(contents, offset)
        program_type, _flags, _file_offset, _vaddr, paddr = header[:5]
        if program_type != PT_LOAD:
            continue
        if paddr < load_offset:
            raise SystemExit(
                f"{elf_path}: PT_LOAD physical address {paddr:#x} is below "
                f"the configured offset {load_offset:#x}"
            )
        struct.pack_into("<Q", contents, offset + 24, paddr - load_offset)
        load_count += 1

    if load_count == 0:
        raise SystemExit(f"{elf_path}: no PT_LOAD segments found")

    mode = stat.S_IMODE(elf_path.stat().st_mode)
    with tempfile.NamedTemporaryFile(dir=elf_path.parent, delete=False) as temporary:
        temporary.write(contents)
        temporary_path = Path(temporary.name)
        os.fchmod(temporary.fileno(), mode)
    try:
        os.replace(temporary_path, elf_path)
    finally:
        temporary_path.unlink(missing_ok=True)


if __name__ == "__main__":
    main()
