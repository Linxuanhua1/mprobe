use crc::{CRC_32_ISO_HDLC, Crc};
use std::io::{Read, Seek};
use strum::{FromRepr, VariantArray};
use thiserror::Error;

use crate::audio::audio_model::{BitDepth, SampleRate};
use crate::audio::{AudioInfo, ParseError};
use crate::binary::BitReader;

const TTA_HEADER_CRC32: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);

#[derive(Debug, Error)]
pub enum TtaParseError {
    #[error(
        "Crc verificaiton error. The stored crc24 value is {stored}, but the calculated crc24 value is {calculated}."
    )]
    CrcVerificaitonError { stored: u32, calculated: u32 },
}

#[derive(Debug)]
pub struct TtaInfo {
    audio_format: TtaAudioFormat,
    channels: u8,
    bit_depth: BitDepth,
    sample_rate: SampleRate,
    data_length: u32,
}

impl TtaInfo {
    pub fn read_tta_info(
        reader: &mut (impl Read + Seek),
        pos: u64,
    ) -> Result<AudioInfo, ParseError> {
        let mut tta_header = [0u8; 22];
        reader.read_exact(&mut tta_header).unwrap();
        println!("{tta_header:?}");

        let mut bit_reader = BitReader::new(&tta_header);
        bit_reader.read_bytes(4);
        let audio_format =
            TtaAudioFormat::from_repr(bit_reader.read_bytes(2).unwrap() as u8).unwrap();
        let channels = bit_reader.read_bytes(2).unwrap() as u8;
        let bit_depth = BitDepth::from_repr(bit_reader.read_bytes(2).unwrap() as u8).unwrap();
        let sample_rate = SampleRate(bit_reader.read_bytes(4).unwrap() as u32);
        let data_length = bit_reader.read_bytes(4).unwrap() as u32;
        let stored_crc32 = bit_reader.read_bytes(4).unwrap() as u32;

        let cal_crc32 = TTA_HEADER_CRC32.checksum(&tta_header);

        if cal_crc32 != stored_crc32 {
            return Err(TtaParseError::CrcVerificaitonError {
                stored: stored_crc32,
                calculated: cal_crc32,
            }.into());
        }

        Ok(AudioInfo::Tta(TtaInfo {
            audio_format,
            channels,
            bit_depth,
            sample_rate,
            data_length,
        }))
    }
}

#[repr(u8)]
#[derive(Debug, VariantArray, FromRepr)]
enum TtaAudioFormat {
    UnencryptedPCM = 1,
    EncryptedPCM = 2,
}

mod tta_tests {
    use super::TtaInfo;
    use std::fs::File;

    #[test]
    fn test_read_tta_audio() {
        let audio_path = r"C:\Users\Linxuanhua\Desktop\mprobe\test_probe\8bit44.1kHz.tta";
        let mut tta_audio = File::open(audio_path).unwrap();
        let tta_info = TtaInfo::read_tta_info(&mut tta_audio, 0).unwrap();

        println!("{tta_info:#?}");
    }
}
