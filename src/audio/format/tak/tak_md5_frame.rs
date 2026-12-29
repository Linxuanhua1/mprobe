use super::TakParseFrame;

#[derive(Debug)]
pub struct TakMd5Frame {
    md5: [u8; 16],
}

impl TakParseFrame for TakMd5Frame {
    fn parse(payload: &[u8]) -> Self {
        let md5: [u8; 16] = payload
            .get(..16)
            .expect("payload too short for md5 (expected at least 16 bytes)")
            .try_into()
            .unwrap();

        TakMd5Frame { md5 }
    }
}
