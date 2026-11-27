use crate::assets::sound::AudioData;
use crate::assets::sound::AudioMetadata;
use std::io::{Read, Seek};

pub trait AudioStreamReader: Read + Seek + Send {}
impl<T: Read + Seek + Send> AudioStreamReader for T {}

#[derive(Debug, Clone)]
pub enum DataSource {
    WAVFile,
    OGGFile,
}
pub struct AudioSource {
    pub data: AudioData,
    pub metadata: AudioMetadata,
    pub current_pos: f32,
    pub source_type: DataSource,
    pub source_handle: Option<Box<dyn AudioStreamReader>>,
    /* pub source */
}
