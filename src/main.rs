use clap::Parser;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use unreal_asset::engine_version::EngineVersion;
use unreal_asset::exports::ExportNormalTrait;
use unreal_asset::Asset;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The input .uasset file path
    input: PathBuf,

    /// The output .wav or .ogg file path
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    
    let out_path = args.output.unwrap_or_else(|| args.input.with_extension("wav"));
    
    println!("Loading uasset: {:?}", args.input);
    let mut data_file = File::open(&args.input)?;
    let mut uasset_bytes = Vec::new();
    data_file.read_to_end(&mut uasset_bytes)?;
    
    // Check for .uexp and .ubulk
    let uexp_path = args.input.with_extension("uexp");
    let mut uexp_bytes = Vec::new();
    if uexp_path.exists() {
        println!("Found uexp: {:?}", uexp_path);
        let mut f = File::open(&uexp_path)?;
        f.read_to_end(&mut uexp_bytes)?;
    }
    
    let ubulk_path = args.input.with_extension("ubulk");
    let mut ubulk_bytes = Vec::new();
    if ubulk_path.exists() {
        println!("Found ubulk: {:?}", ubulk_path);
        let mut f = File::open(&ubulk_path)?;
        f.read_to_end(&mut ubulk_bytes)?;
    }
    
    println!("Attempting to parse asset structure...");
    let engine_version = EngineVersion::UNKNOWN;
    
    let data_cursor = std::io::Cursor::new(uasset_bytes.clone());
    let uexp_cursor = if uexp_bytes.is_empty() { None } else { Some(std::io::Cursor::new(uexp_bytes.clone())) };

    let mut parsed_audio = None;
    match Asset::new(data_cursor, uexp_cursor, engine_version) {
        Ok(asset) => {
            for export in &asset.asset_data.exports {
                if let Some(normal_export) = export.get_normal_export() {
                    let class_index = normal_export.base_export.class_index;
                    if class_index.is_import() {
                        let import_index = (-class_index.index - 1) as usize;
                        if let Some(import) = asset.imports.get(import_index) {
                            if import.object_name.get_content() == "SoundWave" {
                                println!("Found SoundWave export!");
                                if let Some(audio) = extract_audio(&normal_export.extras, &ubulk_bytes) {
                                    parsed_audio = Some(audio);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        Err(e) => {
            println!("Could not fully parse asset structure: {}", e);
        }
    }
    
    if let Some(audio) = parsed_audio {
        let mut out_file = File::create(&out_path)?;
        out_file.write_all(&audio)?;
        println!("Successfully extracted audio via parser to {:?}", out_path);
        return Ok(());
    }

    println!("Fallback: Scanning raw binary data for audio signatures...");
    
    if let Some(audio) = scan_for_audio(&ubulk_bytes)
        .or_else(|| scan_for_audio(&uexp_bytes))
        .or_else(|| scan_for_audio(&uasset_bytes)) 
    {
        let mut out_file = File::create(&out_path)?;
        out_file.write_all(&audio)?;
        println!("Successfully extracted audio via raw scan to {:?}", out_path);
        return Ok(());
    }

    println!("No audio data found in the provided files.");
    Ok(())
}

fn extract_audio<'a>(extras: &'a [u8], ubulk: &'a [u8]) -> Option<Vec<u8>> {
    // 1. Check ubulk first (highest priority for large audio files)
    if let Some(data) = scan_for_audio(ubulk) {
        return Some(data);
    }
    
    // 2. Check extras (inline audio)
    if let Some(data) = scan_for_audio(extras) {
        return Some(data);
    }
    
    // 3. Heuristic: Check if extras contains a bulk data pointer
    // We scan extras for the BulkData size/offset pattern just in case it points to a very specific slice
    // But since scan_for_audio didn't find anything in ubulk/extras, it might be an unsupported format.
    
    None
}

fn scan_for_audio(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() { return None; }
    
    // Search for RIFF...WAVE
    for i in 0..data.len().saturating_sub(12) {
        if &data[i..i+4] == b"RIFF" && &data[i+8..i+12] == b"WAVE" {
            let size = u32::from_le_bytes([data[i+4], data[i+5], data[i+6], data[i+7]]) as usize;
            if i + 8 + size <= data.len() {
                return Some(data[i..i+8+size].to_vec());
            }
        }
    }
    
    // Search for OggS
    for i in 0..data.len().saturating_sub(4) {
        if &data[i..i+4] == b"OggS" {
            // Return from OggS to the end of the buffer
            return Some(data[i..].to_vec());
        }
    }
    
    // Search for OPUS (OpusHead)
    for i in 0..data.len().saturating_sub(8) {
        if &data[i..i+8] == b"OpusHead" {
            // Opus might not be in OggS container directly in UE? No, it usually is. 
            // But if we find OpusHead without OggS... just grab from there.
            return Some(data[i..].to_vec());
        }
    }
    
    None
}
