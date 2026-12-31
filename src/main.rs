//! SPDX-License-Identifier: GPL-2.0-or-later
use sneezyboy::{builder::{self, CopierHeader, Options}, mapper::Mapping};
use std::{env, fs, path::PathBuf, process::ExitCode};

const USAGE: &str = "Usage:
  sneezyboy inspect ROM [--header auto|present|absent] [--map auto|lo|hi]
  sneezyboy build ROM --core snezzi.gba --out output.gba [--dat snezzi.dat]
                [--header auto|present|absent] [--map auto|lo|hi]
No ROMs or core binaries are bundled. The build command uses the unmodified
legacy ARM core; it does not yet run a Rust CPU on GBA.";

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let Some(command) = args.next() else { println!("{USAGE}"); return Ok(()); };
    if command == "--help" || command == "-h" { println!("{USAGE}"); return Ok(()); }
    if command != "inspect" && command != "build" { return Err("unknown command".into()); }
    let rom = PathBuf::from(args.next().ok_or("missing ROM path")?);
    let mut opts = Options::default();
    let (mut core, mut out, mut dat): (Option<PathBuf>, Option<PathBuf>, Option<PathBuf>) = (None, None, None);
    while let Some(flag) = args.next() {
        let v = args.next().ok_or("option requires a value")?;
        match flag.to_str() {
            Some("--core") => core = Some(v.into()),
            Some("--out") => out = Some(v.into()),
            Some("--dat") => dat = Some(v.into()),
            Some("--header") => opts.copier_header = match v.to_str() {
                Some("auto") => CopierHeader::Auto,
                Some("present") => CopierHeader::Present,
                Some("absent") => CopierHeader::Absent,
                _ => return Err("invalid --header value".into()),
            },
            Some("--map") => opts.mapping = match v.to_str() {
                Some("auto") => None,
                Some("lo") => Some(Mapping::LoRom),
                Some("hi") => Some(Mapping::HiRom),
                _ => return Err("invalid --map value".into()),
            },
            _ => return Err(format!("unknown option {:?}", flag).into()),
        }
    }
    let bytes = fs::read(&rom)?;
    let info = builder::inspect(&bytes, opts)?;
    println!("Payload: {} bytes\nCopier header: {}\nCRC32: {:08X}\nLegacy mapping: {:?}\nMap mode: {:02X}\nCartridge type: {:02X}\nSRAM code: {}\nSRAM allocation: {:?}\nChecksum pair valid: {}\nPadded size: {:?}\nLegacy builder size/SRAM fit: {}",
        info.payload_bytes, info.copier_header, info.crc32, info.mapping, info.map_mode,
        info.cartridge_type, info.sram_code, info.sram_bytes, info.checksum_pair_valid,
        info.padded_bytes, info.fits_legacy_builder());
    if !info.checksum_pair_valid { eprintln!("Warning: checksum pair not valid at chosen header; verify --map and --header."); }
    if matches!(info.cartridge_type, 0x43 | 0x45) {
        eprintln!("Warning: S-DD1 marker detected; the legacy runtime cannot support it.");
    }
    if command == "inspect" {
        if core.is_some() || out.is_some() || dat.is_some() { return Err("build-only option on inspect".into()); }
        return Ok(());
    }
    let core = fs::read(core.ok_or("build requires --core")?)?;
    let dest = out.ok_or("build requires --out")?;
    let dat_text = dat.map(fs::read_to_string).transpose()?;
    let result = builder::build(&core, &bytes, opts, dat_text.as_deref())?;
    // Do not silently overwrite any existing destination, including the source.
    use std::io::Write;
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&dest)?;
    file.write_all(&result.image)?;
    println!("Memory table: {:#x}\nIWRAM: {} bytes\nSNES offset: {:#x}\nPatch entries: {}\nWrote {} bytes to {}",
        result.layout.map_offset, result.layout.iwram_bytes, result.layout.rom_offset,
        result.patches, result.image.len(), dest.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => { eprintln!("Error: {error}\n{USAGE}"); ExitCode::FAILURE }
    }
}
