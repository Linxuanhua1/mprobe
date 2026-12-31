use super::format::{ApeInfo, TakInfo, TtaInfo};
use strum::{VariantArray, FromRepr};
use thiserror::Error;
use super::format::{ApeParseError, TakParseError, TtaParseError};

#[derive(Debug)]
pub enum AudioInfo {
    Ape(ApeInfo),
    Tak(TakInfo),
    Tta(TtaInfo),
}

#[derive(Debug, FromRepr)]
#[repr(u8)]
pub enum BitDepth {
    B1 = 1,
    B8 = 8,
    B16 = 16,
    B24 = 24,
    B32 = 32,
    B64 = 64,
}

#[derive(Debug)]
pub enum Sampling {
    Pcm {bit_depth: BitDepth, format: PcmSampleFormat},
    Pdm {bit_depth: BitDepth}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcmSampleFormat {
    SignedInt,
    UnsignedInt,
    Float,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SampleRate(pub u32);

impl SampleRate {
    pub const PCM_44100: Self = Self(44_100);
    pub const PCM_48000: Self = Self(48_000);
    pub const PCM_88200: Self = Self(88_200);
    pub const PCM_96000: Self = Self(96_000);
    pub const PCM_176400: Self = Self(176_400);
    pub const PCM_192000: Self = Self(192_000);
    pub const PCM_352800: Self = Self(352_800);
    pub const PCM_384000: Self = Self(384_000);

    pub const DSD64: Self = Self(2_822_400);
    pub const DSD128: Self = Self(5_644_800);
    pub const DSD256: Self = Self(11_289_600);
    pub const DSD512: Self = Self(22_579_200);
    pub const DSD1024: Self = Self(45_158_400);

    pub const fn hz(self) -> u32 {
        self.0
    }
}

#[derive(VariantArray, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioContainer {
    Tak,
    Tta,
    Ape,
    M4a,
    Flac,
    Wav,
    Aiff,
    WavPack,
    Dsf,
    Dff,
    Mp3,
    Aac,
    Wma,
}

impl AudioContainer {
    /// 从魔术头识别音频容器类型
    pub fn detect(magic_header: &[u8]) -> Option<AudioContainer> {
        match magic_header {
            [b'f', b'L', b'a', b'C', ..] => return Some(AudioContainer::Flac),
            [b'M', b'A', b'C', b' ' | b'F', ..] => return Some(AudioContainer::Ape),
            [b'F', b'R', b'M', b'8', ..] => return Some(AudioContainer::Dff),
            [b'D', b'S', b'D', b' ', ..] => return Some(AudioContainer::Dsf),
            [b'w', b'v', b'p', b'k', ..] => return Some(AudioContainer::WavPack),
            [b't', b'B', b'a', b'K', ..] => return Some(AudioContainer::Tak),
            [b'T', b'T', b'A', b'1', ..] => return Some(AudioContainer::Tta),

            _ => return None,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endianness {
    LittleEndian,
    BigEndian,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    Flac,
    Alac,
    Ape,
    Tak,
    Tta,
    WavPack,
    RawPcm {endian: Endianness},
    Dsd,
    Mp3,
    Aac,
    Wma,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionType {
    Lossless,
    Lossy,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("缺少必要的参数，用法: <program> <input_file>")]
    MissingArgument,
    #[error("不支持的音频容器")]
    UnsupportedAudioContainer,
    #[error("不支持的采样率：{0} Hz")]
    UnsupportedSampleRate(u32),
    #[error("不支持的位深：{0} bit")]
    UnsupportedBitDepth(u16),

    #[error("文件读取失败：{0}")]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    ApeParseError(#[from] ApeParseError),

    #[error(transparent)]
    TakParseError(#[from] TakParseError),

    #[error(transparent)]
    TtaParseError(#[from] TtaParseError),
}
