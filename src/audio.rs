mod audio_model;
mod format;

// re-export
pub use audio_model::{AudioContainer, AudioInfo, ParseError};

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use format::{ApeInfo, TakInfo, TtaInfo};

pub fn probe_audio_stream(file_path: impl AsRef<Path>) -> Result<AudioInfo, ParseError> {
    let audio_file = File::open(file_path.as_ref())?;
    let mut reader = BufReader::new(audio_file);
    let pos: u64 = 0;
    let mut magic = [0u8; 4];
    reader.read_exact(&mut magic)?;

    let audio_container =
        AudioContainer::detect(&magic).ok_or(ParseError::UnsupportedAudioContainer)?;

    // 探测完魔数头后统一归位至音频流开始位置，暂时设置为0
    // 需要再写一个parse id3和apev2的函数
    reader.seek(SeekFrom::Start(0))?;

    return match audio_container {
        AudioContainer::Ape => ApeInfo::read_ape_info(file_path).map_err(Into::into),
        AudioContainer::Tak => TakInfo::read_tak_info(&mut reader, pos),
        // AudioContainer::Tak => TakParser.parse(reader, pos),
        AudioContainer::Tta => TtaInfo::read_tta_info(&mut reader, pos),
        _ => {
            unimplemented!()
        }
    };
}
