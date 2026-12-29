use strum::{FromRepr, VariantArray};

use super::TakParseFrame;
use crate::binary::BitReader;

#[derive(Debug, FromRepr, VariantArray)]
#[repr(u8)]
pub enum TakEvaluation {
    Standard = 0,
    Extra = 1,
    Max = 2,
}

#[derive(Debug, FromRepr, VariantArray)]
#[repr(u8)]
pub enum TakPreset {
    P0 = 0,
    P1 = 1,
    P2 = 2,
    P3 = 3,
    P4 = 4,
}

#[derive(Debug)]
pub struct TakEncoderInfoFrame {
    version: String,
    preset: TakPreset,
    evaluation: TakEvaluation,
}

impl TakParseFrame for TakEncoderInfoFrame {
    fn parse(payload: &[u8]) -> Self {
        let mut bit_reader = BitReader::new(payload);
        bit_reader.read_bits(24);
        let version = format!("{}.{}.{}", payload[2], payload[1], payload[0]);
        let preset = TakPreset::from_repr(bit_reader.read_bits(4).unwrap() as u8).unwrap();
        let evaluation = TakEvaluation::from_repr(bit_reader.read_bits(2).unwrap() as u8).unwrap();

        TakEncoderInfoFrame {
            version,
            preset,
            evaluation,
        }
    }
}
