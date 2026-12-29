use strum::{FromRepr, VariantArray};

use super::TakParseFrame;
use crate::audio::audio_model::{BitDepth, SampleRate};
use crate::binary::BitReader;

/*
tak streaminfo frame包括一下几个部分
streaminfo frame最少13Bytes，最多26Bytes
1、EncoderInfo 10bits
前6位是编码器版本，后4位是解码器需求信息。
2、SizeInfo 39bits
前4位是单个帧的持续时间，后35位是整个音频有多少采样点。
3、AudioFormat 31bits
位1-3是音频数据类型
指明内部存储的音频是用什么方式采样的，比如0代表pcm，当前只有0是有效值，别的值都是保留值。
位4-21是采样率
位22-26是采样位深
位27-30是声道数
位31是是否有扩展字段
4、TtakAudioFormatEx 12-102bits
当AudioFormat的位31位1时，说明有扩展帧
位1-5是音频采样位深里的实际有效位深，比如24位的音频，里面有20位是有效信息，剩下4位是0
位6是检测音频是否指定了音响分配的信息
位7-12|102是说明当前音频的多声道每个声道是输出给哪个位置音响
*/


#[derive(Debug, VariantArray, FromRepr)]
#[repr(u8)]
pub enum TakCodec {
    Takv1 = 0,
    Takv2 = 2,
    Takv2MultiChannel = 4,
}

#[derive(Debug, VariantArray, FromRepr)]
#[repr(u8)]
pub enum TakAudioType {
    Pcm = 0,
}

#[derive(Debug, VariantArray, FromRepr)]
#[repr(u8)]
pub enum TakSpeakerAssignment {
    None = 0,
    FrontLeft = 1,
    FrontRight = 2,
    FrontCenter = 3,
    LowFrequency = 4,
    BackLeft = 5,
    BackRight = 6,
    FrontLeftOfCenter = 7,
    FrontRightOfCenter = 8,
    BackCenter = 9,
    SideLeft = 10,
    SideRight = 11,
    TopCenter = 12,
    TopFrontLeft = 13,
    TopFrontCenter = 14,
    TopFrontRight = 15,
    TopBackLeft = 16,
    TopBackCenter = 17,
    TOpBackRight = 18,
}

#[derive(Debug, VariantArray, FromRepr)]
#[repr(u8)]
pub enum TakProfile {
    P0 = 0,
    P1 = 1,
    P2 = 2,
    P3 = 3,
    P4 = 4,
}

#[derive(Debug, VariantArray, FromRepr)]
#[repr(u8)]
pub enum TakAudioFrameSize {
    Ms94 = 0,
    Ms125 = 1,
    Ms188 = 2,
    Ms250 = 3,
    Sample4096 = 4,
    Sample8192 = 5,
    Sample16384 = 6,
    Sample512 = 7,
    Sample1024 = 8,
    Sample2048 = 9,
}

#[derive(Debug)]
pub struct TakStreamInfoFrame {
    codec: TakCodec,
    profile: TakProfile,
    frame_size: TakAudioFrameSize,
    sample_num: u64,
    audio_type: TakAudioType,
    sample_rate: SampleRate,
    bit_depth: BitDepth,
    channels: u8,
    valid_bits_per_sample: Option<u8>,
    speaker_assignment: Option<Vec<TakSpeakerAssignment>>,
}

impl TakParseFrame for TakStreamInfoFrame {
    fn parse(payload: &[u8]) -> Self {
        let mut bit_reader = BitReader::new(payload);
        let codec = TakCodec::from_repr(bit_reader.read_bits(6).unwrap() as u8).unwrap();
        let profile = TakProfile::from_repr(bit_reader.read_bits(4).unwrap() as u8).unwrap();

        let frame_size =
            TakAudioFrameSize::from_repr(bit_reader.read_bits(4).unwrap() as u8).unwrap();
        let sample_num = bit_reader.read_bits(35).unwrap();

        let audio_type = TakAudioType::from_repr(bit_reader.read_bits(3).unwrap() as u8).unwrap();
        let sample_rate = SampleRate((bit_reader.read_bits(18).unwrap() + 6000) as u32);

        let bit_depth = BitDepth::from_repr((bit_reader.read_bits(5).unwrap() + 8) as u8).unwrap();
        let channels = (bit_reader.read_bits(4).unwrap() + 1) as u8;
        let has_audioformatex = bit_reader.read_bool().unwrap();
        
        let mut valid_bits_per_sample = None;
        let mut speaker_assignment= None;

        if has_audioformatex {
            (valid_bits_per_sample, speaker_assignment) =
                Self::parse_speaker_assignment(&mut bit_reader, channels);
        }

        Self {
            codec,
            profile,
            frame_size,
            sample_num,
            audio_type,
            sample_rate,
            bit_depth,
            channels,
            valid_bits_per_sample,
            speaker_assignment,
        }
    }
}

impl TakStreamInfoFrame {
    fn parse_speaker_assignment(
        bit_reader: &mut BitReader,
        channels: u8,
    ) -> (Option<u8>, Option<Vec<TakSpeakerAssignment>>) {
        let valid_bits_per_sample = bit_reader.read_bits(5).unwrap() as u8;
        let has_speaker_assignment = bit_reader.read_bool().unwrap();

        let speaker_assignment = if has_speaker_assignment {
            let assignments: Vec<TakSpeakerAssignment> = (0..channels)
                .map(|_| {
                    let raw = bit_reader.read_bits(6).unwrap() as u8;
                    TakSpeakerAssignment::from_repr(raw)
                        .expect("unknown TakSpeakerAssignment value")
                })
                .collect();

            Some(assignments)
        } else {
            None
        };

        (Some(valid_bits_per_sample), speaker_assignment)
    }
}
