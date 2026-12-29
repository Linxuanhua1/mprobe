use crate::binary::read_u24_le;
use super::TakParseFrame;

#[derive(Debug)]
pub struct TakSimpleWaveDataFrame {
    head_size: u32,
    tail_size: u32,
    wav_head_info: Vec<u8>,
    wav_tail_info: Vec<u8>,
}

impl TakParseFrame for TakSimpleWaveDataFrame {
    fn parse(payload: &[u8]) -> Self {
        let head_size = read_u24_le(payload, 0);
        let tail_size = read_u24_le(payload, 3);
        let wav_head_info = &payload[6..(6 + head_size) as usize];
        let wav_tail_info =
            &payload[(6 + head_size) as usize..(6 + head_size + tail_size) as usize];

        TakSimpleWaveDataFrame {
            head_size,
            tail_size,
            wav_head_info: wav_head_info.to_vec(),
            wav_tail_info: wav_tail_info.to_vec(),
        }
    }
}
