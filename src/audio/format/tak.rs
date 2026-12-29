mod tak_encoderinfo_frame;
mod tak_lastframeinfo_frame;
mod tak_md5_frame;
mod tak_simplewavedata_frame;
mod tak_streaminfo_frame;

use crc::{CRC_24_OPENPGP, Crc};
use std::io::{Read, Seek, SeekFrom};
use strum::{FromRepr, VariantArray};
use thiserror::Error;

use crate::binary::read_u24_le;
use crate::audio::audio_model::AudioInfo;
use crate::audio::error::ParseError;

use tak_encoderinfo_frame::TakEncoderInfoFrame;
use tak_lastframeinfo_frame::TakLastFrameInfoFrame;
use tak_md5_frame::TakMd5Frame;
use tak_simplewavedata_frame::TakSimpleWaveDataFrame;
use tak_streaminfo_frame::TakStreamInfoFrame;

const TAK_META_CRC24: Crc<u32> = Crc::<u32>::new(&CRC_24_OPENPGP);

trait TakParseFrame {
    fn parse(payload: &[u8]) -> Self;
}

#[derive(Debug, Eq, PartialEq, VariantArray, FromRepr)]
#[repr(u8)]
pub enum TakMetaId {
    EndFrame = 0, // 元数据帧的结束帧
    StreamInfo = 1,
    SeekTable = 2,
    SimpleWaveData = 3,
    EncoderInfo = 4,
    UnusedSpace = 5,
    Md5 = 6,
    LastFrameInfo = 7, // 最后一个音频帧的位置
}

#[derive(Debug)]
pub enum TakFrame {
    StreamInfoFrame(TakStreamInfoFrame),
    SimpleWaveDataFrame(TakSimpleWaveDataFrame),
    EncoderInfoFrame(TakEncoderInfoFrame),
    Md5Frame(TakMd5Frame),
    LastFrameInfoFrame(TakLastFrameInfoFrame),
    Unsupported(TakMetaId),
}

impl TakFrame {
    pub fn tak_crc24(data: &[u8]) -> u32 {
        TAK_META_CRC24.checksum(data)
    }
}

#[derive(Debug, Error)]
pub enum TakParseError {
    #[error("Unknown meta id {0}")]
    UnknownMetaId(u8),

    #[error(
        "Crc verificaiton error. The stored crc24 value is {stored}, but the calculated crc24 value is {calculated}."
    )]
    CrcVerificaitonError { stored: u32, calculated: u32 },
}

#[derive(Debug)]
pub struct TakInfo {
    frames: Vec<TakFrame>,
}

impl TakInfo {
    fn new() -> Self {
        TakInfo {
            frames: Vec::with_capacity(5),
        }
    }

    fn add_frame(&mut self, frame: TakFrame) {
        self.frames.push(frame);
    }

    pub fn read_tak_info(
        reader: &mut (impl Read + Seek),
        pos: u64,
    ) -> Result<AudioInfo, ParseError> {
        reader.seek(SeekFrom::Start(4))?;
        let mut tak_info = Self::new();
        loop {
            let mut streaminfo_header = [0u8; 4];
            reader.read_exact(&mut streaminfo_header)?;

            let meta_id: TakMetaId = TakMetaId::from_repr(streaminfo_header[0])
                .ok_or(TakParseError::UnknownMetaId(streaminfo_header[0]))?;
            if meta_id == TakMetaId::EndFrame {
                break;
            }

            let length: u32 = read_u24_le(&streaminfo_header, 1);

            let mut data = vec![0u8; length as usize];
            reader.read_exact(&mut data)?;

            // 计算 CRC24 校验码
            let payload = &data[..(length - 3) as usize];
            let crc24 = TakFrame::tak_crc24(&payload);

            let stored_crc24 = &data[(length - 3) as usize..];
            let stored_crc24 = read_u24_le(stored_crc24, 0);

            if crc24 != stored_crc24 {
                return Err(TakParseError::CrcVerificaitonError {
                    stored: stored_crc24,
                    calculated: crc24,
                }
                .into());
            }

            #[cfg(debug_assertions)]
            println!("meta_id: {meta_id:?}, payload: {payload:x?}");

            let meta_frame = match meta_id {
                TakMetaId::StreamInfo => {
                    TakFrame::StreamInfoFrame(TakStreamInfoFrame::parse(payload))
                }
                TakMetaId::SimpleWaveData => {
                    TakFrame::SimpleWaveDataFrame(TakSimpleWaveDataFrame::parse(payload))
                }
                TakMetaId::EncoderInfo => {
                    TakFrame::EncoderInfoFrame(TakEncoderInfoFrame::parse(payload))
                }
                TakMetaId::Md5 => TakFrame::Md5Frame(TakMd5Frame::parse(payload)),
                TakMetaId::LastFrameInfo => {
                    TakFrame::LastFrameInfoFrame(TakLastFrameInfoFrame::parse(payload))
                }
                TakMetaId::SeekTable => TakFrame::Unsupported(TakMetaId::SeekTable),
                TakMetaId::EndFrame => TakFrame::Unsupported(TakMetaId::EndFrame),
                TakMetaId::UnusedSpace => TakFrame::Unsupported(TakMetaId::UnusedSpace),
            };

            #[cfg(debug_assertions)]
            println!("{meta_frame:#?}");

            tak_info.add_frame(meta_frame);
        }
        Ok(AudioInfo::Tak(tak_info))
    }
}

#[cfg(test)]
mod tak_tests {
    use super::*;
    use std::fs::File;
    use std::io::BufReader;

    fn open_file() -> File {
        File::open(r"C:\Users\Linxuanhua\Desktop\musicbox-rs\probe\test_probe\test_5.1.tak")
            .unwrap()
    }

    #[test]
    fn test_parse_tak_file() {
        let pos = 0;
        let tak_file = open_file();
        let mut reader = BufReader::new(&tak_file);
        let result = TakInfo::read_tak_info(&mut reader, pos).unwrap();
        // println!("{:#?}", result);
    }
}
