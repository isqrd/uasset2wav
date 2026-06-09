pub fn find_audio_data(data: &[u8]) -> Option<&[u8]> {
    // Search for RIFF...WAVE
    for i in 0..data.len().saturating_sub(12) {
        if &data[i..i+4] == b"RIFF" && &data[i+8..i+12] == b"WAVE" {
            let size = u32::from_le_bytes([data[i+4], data[i+5], data[i+6], data[i+7]]) as usize;
            if i + 8 + size <= data.len() {
                return Some(&data[i..i+8+size]);
            }
        }
    }
    
    // Search for OggS
    for i in 0..data.len().saturating_sub(4) {
        if &data[i..i+4] == b"OggS" {
            // Ogg files don't have a total size in the header, we can just return from OggS to the end of data.
            // Usually, there's only one OGG in a SoundWave export/ubulk data chunk.
            return Some(&data[i..]);
        }
    }
    
    None
}
