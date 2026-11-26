use std::{error::Error, fmt::Display, fs::File, io::Read, path::Path};

use crate::log_info;

pub struct GLTF {}

impl GLTF {
    pub fn from_glb<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        let mut file = File::open(path)?;
        let bytes = &mut Vec::with_capacity(file.metadata()?.len() as usize);
        file.read_to_end(bytes)?;

        let glb_magic: u32 = *bytemuck::from_bytes(&bytes[0..4]);

        if glb_magic != 0x46546C67 {
            return Err(InvalidMagicError.into());
        }

        let glb_version: u32 = *bytemuck::from_bytes(&bytes[4..8]);

        if glb_version != 2 {
            return Err(InvalidGLBVersionError.into());
        }

        let mut index: usize = 12;
        loop {
            let chunk_length: u32 = *bytemuck::from_bytes(&bytes[index..index + 4]);
            index += 4;
            let chunk_type: u32 = *bytemuck::from_bytes(&bytes[index..index + 4]);
            index += 4;

            match chunk_type {
                // JSON
                0x4E4F534A => {
                    log_info!("Found JSON chunk");
                    let mut json_data: Vec<u8> = Vec::with_capacity(chunk_length as usize);
                    for i in 0..chunk_length as usize {
                        json_data.push(bytes[index + i]);
                    }
                    index += chunk_length as usize;

                    let json_value = serde_json::json!(String::from_utf8(json_data)?);

                    log_info!("{}", json_value);
                }
                // BIN
                0x004E4942 => {
                    log_info!("Found BIN chunk, ignoring because not implemented lol");
                    break;
                }
                _ => {
                    log_info!("Found unknown chunk, ignoring");
                    break;
                }
            }
        }

        return Ok(Self {});
    }
}

#[derive(Debug, Clone)]
struct InvalidMagicError;

impl Display for InvalidMagicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid magic identifier for GLB")
    }
}

impl Error for InvalidMagicError {}

#[derive(Debug, Clone)]
struct InvalidGLBVersionError;

impl Display for InvalidGLBVersionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid version number for GLB")
    }
}

impl Error for InvalidGLBVersionError {}
