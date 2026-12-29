use thiserror::Error;
use super::format::ape::ApeParseError;
use super::format::tak::TakParseError;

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
}
