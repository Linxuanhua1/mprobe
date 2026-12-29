use super::TakParseFrame;
use crate::binary::BitReader;

#[derive(Debug)]
pub struct TakLastFrameInfoFrame {
    last_frame_pos: u64,
    last_frame_size: u32,
}

impl TakParseFrame for TakLastFrameInfoFrame {
    fn parse(payload: &[u8]) -> Self {
        let mut bit_reader = BitReader::new(payload);
        let last_frame_pos = bit_reader.read_bits(40).unwrap();
        let last_frame_size = bit_reader.read_bits(24).unwrap() as u32;

        Self {
            last_frame_pos,
            last_frame_size,
        }
    }
}
