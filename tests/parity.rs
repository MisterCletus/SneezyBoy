//! Synthetic test materials only. SPDX-License-Identifier: GPL-2.0-or-later
use sneezyboy::{
    apu::LegacyApu,
    builder::{self, build, inspect, CopierHeader, Options},
    cpu::{self, State},
    mapper::{legacy_map, translate, Mapping, ENTRY_COUNT},
    opcode,
    video,
};

#[test]
fn crc_standard_vector() {
    assert_eq!(builder::crc32(b"123456789"), 0xcbf4_3926);
}

#[test]
fn mapper_matches_original_c_oracle() {
    // Captured from the original v0.26 formmemorymap compiled with GCC
    // -fwrapv on little-endian x86, SHA-256 input recorded in provenance.
    for (mapping, bytes, sram, crc) in [
        (Mapping::LoRom, 32768, 1, 0x5bc7_523a),
        (Mapping::LoRom, 4194304, 2048, 0x66d6_8663),
        (Mapping::HiRom, 65536, 4096, 0x5491_dfd7),
        (Mapping::HiRom, 8388608, 8192, 0xbac9_1e50),
        (Mapping::LoRom, 8388608, 8192, 0x30c3_c59e),
    ] {
        let words = legacy_map(mapping, bytes, 0xe0000, sram).unwrap();
        let raw: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        assert_eq!(builder::crc32(&raw), crc, "{mapping:?} {bytes}");
        assert_eq!(words[ENTRY_COUNT], (sram - 1) as u32);
        assert_eq!(words[ENTRY_COUNT + 1], 0x080e_0000);
    }
}
#[test]
fn map_page_boundaries() {
    let m = legacy_map(Mapping::LoRom, 0x400000, 0xe0000, 8192).unwrap();
    for (sn, gba) in [
        (0x7e1234, 0x02001234),
        (0x7f1234, 0x02011234),
        (0x002100, 0x80002100),
        (0x306001, 0x80006001),
        (0x008000, 0x080e0000),
        (0x018000, 0x080e8000),
    ] {
        assert_eq!(translate(&m, sn), Some(gba));
    }
    assert_eq!(translate(&m, 0x1000000), None);
    assert!(legacy_map(Mapping::LoRom, 12 * 1024 * 1024, 0xe0000, 1).is_none());
}

fn synthetic_rom(size: usize, header: usize) -> Vec<u8> {
    let mut v = vec![0x55; size];
    v[header+21] = 0x20;
    v[header+22] = 0;
    v[header+24] = 1;
    v[header+28..header+32].copy_from_slice(&[0xcb, 0xed, 0x34, 0x12]);
    v
}
fn synthetic_core() -> Vec<u8> {
    let mut core = vec![0; 24000];
    core[16..24].copy_from_slice(b"SMEMMAP0");
    core[10000..10011].copy_from_slice(b".IWRAMSTART");
    core[20000..20009].copy_from_slice(b".IWRAMEND");
    core
}
#[test]
fn inspect_and_build_with_header_and_patches() {
    let rom = synthetic_rom(0x8000, 0x7fc0);
    let mut file = vec![0; 512];
    file.extend_from_slice(&rom);
    let dat = format!("{:08X}|Synthetic|10=ABCD,12=EF ", builder::crc32(&rom));
    let result = build(&synthetic_core(), &file, Options::default(), Some(&dat)).unwrap();
    assert!(result.info.copier_header);
    assert_eq!(result.info.mapping, Mapping::LoRom);
    assert_eq!(result.info.crc32, builder::crc32(&rom));
    assert_eq!(result.layout.rom_offset, 0x10000);
    assert_eq!(result.layout.iwram_bytes, 10000);
    assert_eq!(result.image.len(), 0x18000);
    assert_eq!(&result.image[0x10010..0x10013], &[0xab, 0xcd, 0xef]);
    assert_eq!(result.patches, 2);
    let expected = legacy_map(Mapping::LoRom, rom.len(), 0x10000, 2048).unwrap();
    let actual = &result.image[24..24 + expected.len()*4];
    let expected_bytes: Vec<u8> = expected.iter().flat_map(|p| p.to_le_bytes()).collect();
    assert_eq!(actual, expected_bytes.as_slice());
}
#[test]
fn unsupported_rom_and_malformed_inputs_are_rejected() {
    let huge = synthetic_rom(12 * 1024 * 1024, 0x7fc0);
    assert!(!inspect(&huge, Options::default()).unwrap().fits_legacy_builder());
    assert!(build(&synthetic_core(), &huge, Options::default(), None).is_err());
    let mut rom = synthetic_rom(0x8000, 0x7fc0);
    rom[0x7fc0 + 22] = 0x43;
    assert!(build(&synthetic_core(), &rom, Options::default(), None).is_err());
    rom[0x7fc0 + 22] = 0;
    let dat = format!("{:08X}|Synthetic|8000=FF", builder::crc32(&rom));
    assert!(build(&synthetic_core(), &rom, Options::default(), Some(&dat)).is_err());
    assert!(build(&[0; 128], &rom, Options::default(), None).is_err());
    assert!(inspect(&rom, Options { mapping: Some(Mapping::HiRom), copier_header: CopierHeader::Absent }).is_err());
}
#[test]
fn legacy_apu_rotates_expected_values() {
    let mut apu = LegacyApu::default();
    assert!(apu.write(0, 0xff));
    assert!(apu.write(1, 0x12));
    let got: Vec<u8> = (0..7).map(|_| apu.read(0xabcd)).collect();
    assert_eq!(got, [0xff, 0xaa, 0xbb, 0xcd, 0xab, 0, 0x13]);
    assert!(!apu.write(4, 0));
}
#[test]
fn mode_flags_and_decoder() {
    let mut s = State::default();
    s.rep(cpu::M | cpu::X);
    assert_eq!(s.p & (cpu::M | cpu::X), cpu::M | cpu::X);
    s.xce(); // C initially clear -> native mode; C becomes old E.
    s.rep(cpu::M | cpu::X);
    s.load_a(0xabcd);
    s.x = 0x789a;
    s.sep(cpu::M | cpu::X);
    s.load_a(0x80);
    assert_eq!(s.a, 0xab80);
    assert_eq!(s.x, 0x9a);
    assert_ne!(s.p & cpu::N, 0);
    assert_eq!(s.decoder(0xa9).handler, "LDA_m1x1I");
    assert_eq!(opcode::decode(false, true, 0xa9).handler, "LDA_m0x1I");
    assert_eq!(opcode::decode(false, false, 0x42).handler, "RES_m0x0");
    assert_eq!(cpu::decode_legacy_idle(0x42, 0xfb), Some(cpu::IdleBranch { branch_opcode: 0xf0, displacement: -5 }));
    assert_eq!(cpu::decode_legacy_idle(0xdb, 0x81), Some(cpu::IdleBranch { branch_opcode: 0xf0, displacement: 1 }));
}
#[test]
fn planar_conversion_left_to_right() {
    let mut tile = [0u8; 32];
    tile[0] = 0x80; tile[1] = 0x40; tile[16] = 0x80; tile[17] = 0x40;
    assert_eq!(video::tile4(&tile).unwrap()[0], 0xa5);
    assert_eq!(video::tile4(&tile[..16]).unwrap()[0], 0x21);
    let mut tile8 = [0u8; 64];
    tile8[49] = 0x80;
    assert_eq!(video::tile8(&tile8).unwrap()[0], 128);
    assert!(video::tile8(&tile).is_none());
}
