#[inline]
pub fn read_u16_le(buf: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([buf[offset], buf[offset + 1]])
}

#[inline]
pub fn read_u24_le(buf: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([buf[offset], buf[offset + 1], buf[offset + 2], 0])
}

#[inline]
pub fn read_u32_le(buf: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        buf[offset],
        buf[offset + 1],
        buf[offset + 2],
        buf[offset + 3],
    ])
}

#[inline]
pub fn format_binary(buf: &[u8]) -> String {
    buf.iter()
        .map(|b| format!("{b:08b}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    // TODO: 应该设置一个Result返回Ok和Err，因为n不能大于64位的最大上限
    pub fn read_bits(&mut self, n: usize) -> Option<u64> {
        if self.pos + n > self.data.len() * 8 {
            return None;
        }

        let mut val = 0u64;
        let mut remaining = n;
        let mut shift = 0;

        while remaining > 0 {
            let byte_idx = self.pos / 8;
            let bit_idx = self.pos % 8;
            let take = remaining.min(8 - bit_idx);

            let mask = (1u16 << take) - 1;
            let bits = ((self.data[byte_idx] >> bit_idx) as u16) & mask;

            val |= (bits as u64) << shift;

            self.pos += take;
            shift += take;
            remaining -= take;
        }

        Some(val)
    }

    pub fn read_bytes(&mut self, n: usize) -> Option<u64>{
        self.read_bits(n*8)
    }

    pub fn read_bool(&mut self) -> Option<bool> {
        self.read_bits(1).map(|v| v != 0)
    }
}
