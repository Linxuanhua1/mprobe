// use deku::prelude::*;
// use std::io::{Read, Seek, SeekFrom};

// use crate::audio::AudioContainerParser;
// use crate::audio::binary::{read_u16_le, read_u32_le};
// use crate::audio::error::{FieldValue, ParseError};
// use crate::audio::model::{AudioContainer, AudioStreamInfo, BitDepth, LosslessCodec, SampleRate};

// const APE_FORMAT_FLAG_8_BIT: u16 = 1 << 0;
// const APE_FORMAT_FLAG_24_BIT: u16 = 1 << 3;
// const APE_FORMAT_FLAG_FLOATING_POINT: u16 = 1 << 12;

// #[derive(Debug, Copy, Clone, PartialEq, Eq, DekuRead)]
// #[deku(endian = "little")]
// pub struct ApeFile {
//     magic: [u8; 4],
//     encoder_version: u16,

//     #[deku(ctx = "*encoder_version")]
//     stream_info: ApeHeader,
// }

// #[derive(Debug, Copy, Clone, PartialEq, Eq, DekuRead)]
// #[deku(
//     ctx = "endian: deku::ctx::Endian, encoder_version: u16",
//     endian = "endian",
//     id = "encoder_version"
// )]
// pub enum ApeHeader {
//     #[deku(id_pat = "0..=3970")]
//     Legacy(ApeStreamInfo),

//     // 采用保守版本匹配，防止新版本改动，文件头定义有变动
//     #[deku(id_pat = "3980..=3990")]
//     V398(ApeStreamInfoV398),
// }

// #[derive(Debug, Copy, Clone, PartialEq, Eq, DekuRead)]
// #[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
// pub struct ApeStreamInfo {
//     compression_level: u16,
//     format_flag: u16,
//     channels: u16,
//     #[deku(map = "|v: u32| SampleRate::try_from(v).map_err(|e| DekuError::Parse(e.to_string().into()))")]
//     sample_rate: SampleRate,
//     header_bytes: u32,
//     terminating_bytes: u32,
//     total_frames: u32,
//     final_frame_blocks: u32,
// }

// #[derive(Debug, Copy, Clone, PartialEq, Eq, DekuRead)]
// #[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
// pub struct ApeStreamInfoV398 {
//     desc: ApeDescV398,
//     header: ApeHeaderV398,
// }

// #[derive(Debug, Copy, Clone, PartialEq, Eq, DekuRead)]
// #[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
// pub struct ApeDescV398 {
//     program_version: u16,
//     descriptor_bytes: u32,
//     header_bytes: u32,
//     seektable_bytes: u32,
//     header_data_bytes: u32,
//     ape_frame_data_bytes: u32,
//     ape_frame_data_bytes_high: u32,
//     terminating_data_bytes: u32,
//     file_md5: [u8; 16],
// }

// #[derive(Debug, Copy, Clone, PartialEq, Eq, DekuRead)]
// #[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
// pub struct ApeHeaderV398 {
//     compression_level: u16,
//     format_flag: u16,
//     blocks_per_frame: u32,
//     final_frame_blocks: u32,
//     total_frames: u32,
//     bits_per_sample: u16,
//     channels: u16,
//     #[deku(map = "|v: u32| SampleRate::try_from(v).map_err(|e| DekuError::Parse(e.to_string().into()))")]
//     sample_rate: SampleRate,
// }

// pub struct ApeParser;

// impl AudioContainerParser for ApeParser {
//     const CONTAINER: AudioContainer = AudioContainer::Ape;

//     fn parse(
//         &self,
//         reader: &mut (impl Read + Seek),
//         pos: u64,
//     ) -> Result<AudioStreamInfo, ParseError> {

//         let mut common_header = [0u8; 6];
//         reader.read_exact(&mut common_header)?;
//         let version = read_u16_le(&common_header, 4);

//         // 回到开头，交给对应版本的解析函数完整读取
//         reader.seek(SeekFrom::Start(pos))?;

//         let (channels, sample_rate, bit_depth) = if version <= 3970 {
//             parse_ape_old(reader)?
//         } else {
//             parse_ape_new(reader)?
//         };

//         Ok(AudioStreamInfo::new_lossless(
//             AudioContainer::Ape,
//             LosslessCodec::Ape,
//             bit_depth,
//             channels,
//             sample_rate,
//             None,
//             None,
//         ))
//     }
// }

// /// APE <= 3.97 (APE_HEADER_OLD)
// fn parse_ape_old(reader: &mut impl Read) -> Result<(u16, SampleRate, BitDepth), ParseError> {
//     let mut header = [0u8; 32];
//     reader.read_exact(&mut header)?;

//     let format_flag = read_u16_le(&header, 8);
//     let bit_depth = match format_flag & (APE_FORMAT_FLAG_8_BIT | APE_FORMAT_FLAG_24_BIT) {
//         APE_FORMAT_FLAG_8_BIT => BitDepth::I8,
//         APE_FORMAT_FLAG_24_BIT => BitDepth::I24,
//         0 => BitDepth::I16,
//         _ => {
//             return Err(ParseError::InvalidHeaderField {
//                 field: "APE format_flags",
//                 value: FieldValue::from(format_flag),
//                 reason: "APE_FORMAT_FLAG_8_BIT和APE_FORMAT_FLAG_24_BIT不能同时为1".into(),
//             });
//         }
//     };

//     let channels = read_u16_le(&header, 10);

//     let raw_sample_rate = read_u32_le(&header, 12);
//     let sample_rate = SampleRate::try_from(raw_sample_rate)?;

//     Ok((channels, sample_rate, bit_depth))
// }

// /// APE >= 3.98 (APE_DESCRIPTOR + APE_HEADER)
// fn parse_ape_new(
//     reader: &mut (impl Read + Seek),
// ) -> Result<(u16, SampleRate, BitDepth), ParseError> {
//     let mut desc = [0u8; 12];
//     reader.read_exact(&mut desc)?;
//     let desc_length = read_u32_le(&desc, 8);

//     reader.seek(SeekFrom::Start(u64::from(desc_length)))?;

//     let mut header = [0u8; 24];
//     reader.read_exact(&mut header)?;

//     let format_flag = read_u16_le(&header, 2);
//     let raw_bit_depth = read_u16_le(&header, 16);
//     let channels = read_u16_le(&header, 18);
//     let raw_sample_rate = read_u32_le(&header, 20);

//     let bit_depth = match raw_bit_depth {
//         8 => BitDepth::I8,
//         16 => BitDepth::I16,
//         24 => BitDepth::I24,
//         32 => {
//             if format_flag & APE_FORMAT_FLAG_FLOATING_POINT != 0 {
//                 BitDepth::FL32
//             } else {
//                 BitDepth::I32
//             }
//         }
//         _ => return Err(ParseError::UnsupportedBitDepth(raw_bit_depth)),
//     };
//     let sample_rate = SampleRate::try_from(raw_sample_rate)?;

//     Ok((channels, sample_rate, bit_depth))
// }

// mod test_deku {
//     use std::fs::File;

//     use super::*;

//     #[test]
//     fn test_deku() {
//         let mut reader = File::open(
//             r"C:\Users\Linxuanhua\Desktop\musicbox-rs\probe\test_probe\16bit44.1kHz-new.ape",
//         )
//         .unwrap();
//         let pos = 0;

//         let (_bits_read, header) = ApeFile::from_reader((&mut reader, pos as usize)).unwrap();

//         println!("{:#?}", header);
//     }
// }

use std::{
    ffi::{c_char, c_int},
    fmt,
    num::TryFromIntError,
    path::Path,
};

use crate::audio::audio_model::AudioInfo;

#[repr(C)]
#[derive(Default)]
pub struct ApeInfoC {
    pub file_version: i64,
    pub program_version: i64,
    pub compression_level: i64,
    pub format_flags: i64,

    pub sample_rate: i64,
    pub channels: i64,
    pub bits_per_sample: i64,
    pub bytes_per_sample: i64,
    pub block_align: i64,

    pub blocks_per_frame: i64,
    pub final_frame_blocks: i64,
    pub total_frames: i64,
    pub total_blocks: i64,
    pub ape_total_bytes: i64,
    pub wav_header_bytes: i64,
    pub wav_data_bytes: i64,
    pub wav_terminating_bytes: i64,
    pub wav_total_bytes: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct ApeInfo {
    pub file_version: i32,
    pub program_version: i32,
    pub compression_level: i32,
    pub format_flags: u32,

    pub sample_rate: u32,
    pub channels: u32,
    pub bits_per_sample: u32,
    pub bytes_per_sample: u32,
    pub block_align: u32,

    pub blocks_per_frame: u32,
    pub final_frame_blocks: u32,
    pub total_frames: u32,
    pub total_blocks: i64,
    pub ape_total_bytes: i64,
    pub wav_header_bytes: i64,
    pub wav_data_bytes: i64,
    pub wav_terminating_bytes: u32,
    pub wav_total_bytes: i64,
}

unsafe extern "C" {
    fn read_ape_info_utf8(filename_utf8: *const c_char, out: *mut ApeInfoC) -> c_int;
}

impl ApeInfo {
    pub fn read_ape_info(path: impl AsRef<Path>) -> Result<AudioInfo, ApeParseError> {
        let path_utf8 = path.as_ref().to_str().ok_or(ApeParseError::InvalidPath)?;

        let filename =
            std::ffi::CString::new(path_utf8.as_bytes()).map_err(|_| ApeParseError::InvalidPath)?;

        let mut raw = ApeInfoC::default();

        let result = unsafe { read_ape_info_utf8(filename.as_ptr(), &mut raw) };

        if result != 0 {
            return Err(ApeParseError::Sdk(result));
        }

        Ok(AudioInfo::Ape(ApeInfo::try_from(&raw)?))
    }
}

impl TryFrom<&ApeInfoC> for ApeInfo {
    type Error = ApeParseError;

    fn try_from(raw: &ApeInfoC) -> Result<Self, Self::Error> {
        Ok(Self {
            file_version: raw.file_version.try_into()?,
            program_version: raw.program_version.try_into()?,
            compression_level: raw.compression_level.try_into()?,
            format_flags: raw.format_flags.try_into()?,

            sample_rate: raw.sample_rate.try_into()?,
            channels: raw.channels.try_into()?,
            bits_per_sample: raw.bits_per_sample.try_into()?,
            bytes_per_sample: raw.bytes_per_sample.try_into()?,
            block_align: raw.block_align.try_into()?,

            blocks_per_frame: raw.blocks_per_frame.try_into()?,
            final_frame_blocks: raw.final_frame_blocks.try_into()?,
            total_frames: raw.total_frames.try_into()?,
            total_blocks: raw.total_blocks,
            ape_total_bytes: raw.ape_total_bytes,
            wav_header_bytes: raw.wav_header_bytes,
            wav_data_bytes: raw.wav_data_bytes,
            wav_terminating_bytes: raw.wav_terminating_bytes.try_into()?,
            wav_total_bytes: raw.wav_total_bytes,
        })
    }
}

#[derive(Debug, Clone)]
pub enum ApeParseError {
    Sdk(i32),
    InvalidPath,
    IntOverflow(TryFromIntError),
}

impl From<TryFromIntError> for ApeParseError {
    fn from(err: TryFromIntError) -> Self {
        Self::IntOverflow(err)
    }
}

impl fmt::Display for ApeParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sdk(code) => {
                let text = match code {
                    1002 => "Invalid input file",
                    1013 => "Unsupported file type",
                    1014 => "Unsupported file version",
                    1015 => "File is in use",
                    2000 => "Insufficient memory",
                    5000 => "Parameter error",
                    -1 => "Unknown Monkey's Audio error",
                    _ => "Monkey's Audio SDK error",
                };
                write!(f, "{text} (Error code: {code})")
            }
            Self::InvalidPath => write!(f, "Path is not valid UTF-8 or contains interior NUL byte"),
            Self::IntOverflow(e) => write!(f, "Integer conversion overflow: {e}"),
        }
    }
}

impl std::error::Error for ApeParseError {}
