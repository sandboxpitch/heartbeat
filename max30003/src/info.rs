use crate::reg;

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DeviceInfo {
    revision_id: u8,
}

impl DeviceInfo {
    pub(crate) fn new(word: u32) -> Option<Self> {
        if reg::info::PATTERN.extract(word) != reg::info::PATTERN_VALUE {
            return None;
        }
        let revision_id = u8::try_from(reg::info::REV_ID.extract(word)).ok()?;
        Some(Self { revision_id })
    }

    #[must_use]
    #[doc(alias = "REV_ID")]
    pub const fn revision_id(self) -> u8 {
        self.revision_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_accepts_pattern_0101_and_reads_revision_id() {
        const CASES: [(&str, u32, u8); 3] = [
            ("rest clear", 0x50_00_00, 0x0),
            ("rest set", 0x5F_FF_FF, 0xF),
            ("revision ID 3", 0x53_12_34, 0x3),
        ];
        for (case, word, revision_id) in CASES {
            let read = DeviceInfo::new(word).map(DeviceInfo::revision_id);
            assert_eq!(read, Some(revision_id), "{case}");
        }
    }

    #[test]
    fn new_rejects_other_patterns() {
        const CASES: [(&str, u32); 4] = [
            ("MISO stuck low", 0x00_00_00),
            ("MISO floating high", 0xFF_FF_FF),
            ("pattern shifted one bit", 0xA0_00_00),
            ("other chip", 0x12_34_56),
        ];
        for (case, word) in CASES {
            assert!(DeviceInfo::new(word).is_none(), "{case}");
        }
    }
}
