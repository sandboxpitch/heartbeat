#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "complete datasheet map; the driver adopts it field by field"
    )
)]

#[derive(Clone, Copy, Debug)]
pub(crate) struct Field {
    pub(crate) msb: u8,
    pub(crate) lsb: u8,
}

impl Field {
    const fn bit(index: u8) -> Self {
        Self {
            msb: index,
            lsb: index,
        }
    }

    const fn bits(msb: u8, lsb: u8) -> Self {
        Self { msb, lsb }
    }

    pub(crate) const fn extract(self, word: u32) -> u32 {
        // Keeps bits `self.msb` down to 0, the field and everything below it
        let mask = !(u32::MAX << 1 << self.msb);
        (word & mask) >> self.lsb
    }

    /// Masks `value` to the field's width, so an oversized value can't spill
    /// into the neighboring fields.
    pub(crate) const fn place(self, value: u32) -> u32 {
        let mask = !(u32::MAX << 1 << self.msb) & (u32::MAX << self.lsb);
        (value << self.lsb) & mask
    }
}

// The datasheet names both 0x00 and 0x7F NO_OP (p. 26).
pub(crate) const NO_OP_7F: u8 = 0x7F;
pub(crate) const NO_OP: u8 = 0x00;

pub(crate) const SW_RST: u8 = 0x08;
pub(crate) const SYNCH: u8 = 0x09;
pub(crate) const FIFO_RST: u8 = 0x0A;

pub(crate) const STATUS: u8 = 0x01;
pub(crate) const EN_INT: u8 = 0x02;
pub(crate) const EN_INT2: u8 = 0x03;
pub(crate) const MNGR_INT: u8 = 0x04;

pub(crate) mod status {
    use super::Field;

    pub(crate) const EINT: Field = Field::bit(23);
    pub(crate) const EOVF: Field = Field::bit(22);
    pub(crate) const FSTINT: Field = Field::bit(21);
    pub(crate) const DCLOFFINT: Field = Field::bit(20);
    pub(crate) const LONINT: Field = Field::bit(11);
    pub(crate) const RRINT: Field = Field::bit(10);
    pub(crate) const SAMP: Field = Field::bit(9);
    pub(crate) const PLLINT: Field = Field::bit(8);
    // LDOFF_* as in Tables 7 and 8; the summary map on p. 24 says LOFF_*.
    pub(crate) const LDOFF_PH: Field = Field::bit(3);
    pub(crate) const LDOFF_PL: Field = Field::bit(2);
    pub(crate) const LDOFF_NH: Field = Field::bit(1);
    pub(crate) const LDOFF_NL: Field = Field::bit(0);
}

pub(crate) mod en_int {
    use super::Field;

    pub(crate) const EN_EINT: Field = Field::bit(23);
    pub(crate) const EN_EOVF: Field = Field::bit(22);
    pub(crate) const EN_FSTINT: Field = Field::bit(21);
    pub(crate) const EN_DCLOFFINT: Field = Field::bit(20);
    pub(crate) const EN_LONINT: Field = Field::bit(11);
    pub(crate) const EN_RRINT: Field = Field::bit(10);
    pub(crate) const EN_SAMP: Field = Field::bit(9);
    pub(crate) const EN_PLLINT: Field = Field::bit(8);
    pub(crate) const INTB_TYPE: Field = Field::bits(1, 0);
}

pub(crate) mod mngr_int {
    use super::Field;

    pub(crate) const EFIT: Field = Field::bits(23, 19);
    pub(crate) const CLR_FAST: Field = Field::bit(6);
    pub(crate) const CLR_RRINT: Field = Field::bits(5, 4);
    pub(crate) const CLR_SAMP: Field = Field::bit(2);
    // SAMP_IT[1:0] as in Tables 11 and 12; the summary map on p. 24 says SAMP_IT[3:0].
    pub(crate) const SAMP_IT: Field = Field::bits(1, 0);
}

pub(crate) const MNGR_DYN: u8 = 0x05;

pub(crate) mod mngr_dyn {
    use super::Field;

    pub(crate) const FAST: Field = Field::bits(23, 22);
    pub(crate) const FAST_TH: Field = Field::bits(21, 16);
}

pub(crate) const INFO: u8 = 0x0F;

pub(crate) mod info {
    use super::Field;

    // p. 32 names it only in prose: "alternating bit pattern".
    pub(crate) const PATTERN: Field = Field::bits(23, 20);
    pub(crate) const PATTERN_VALUE: u32 = 0b0101;
    pub(crate) const REV_ID: Field = Field::bits(19, 16);
}

pub(crate) const CNFG_GEN: u8 = 0x10;
pub(crate) const CNFG_CAL: u8 = 0x12;
pub(crate) const CNFG_EMUX: u8 = 0x14;
pub(crate) const CNFG_ECG: u8 = 0x15;
pub(crate) const CNFG_RTOR1: u8 = 0x1D;
pub(crate) const CNFG_RTOR2: u8 = 0x1E;

pub(crate) mod cnfg_gen {
    use super::Field;

    pub(crate) const EN_ULP_LON: Field = Field::bits(23, 22);
    pub(crate) const FMSTR: Field = Field::bits(21, 20);
    pub(crate) const EN_ECG: Field = Field::bit(19);
    pub(crate) const EN_DCLOFF: Field = Field::bits(13, 12);
    // DCLOFF_* as in Table 21; Table 20 and the summary map drop the prefix.
    pub(crate) const DCLOFF_IPOL: Field = Field::bit(11);
    pub(crate) const DCLOFF_IMAG: Field = Field::bits(10, 8);
    pub(crate) const DCLOFF_VTH: Field = Field::bits(7, 6);
    pub(crate) const EN_RBIAS: Field = Field::bits(5, 4);
    pub(crate) const RBIASV: Field = Field::bits(3, 2);
    pub(crate) const RBIASP: Field = Field::bit(1);
    pub(crate) const RBIASN: Field = Field::bit(0);
}

pub(crate) mod cnfg_cal {
    use super::Field;

    pub(crate) const EN_VCAL: Field = Field::bit(22);
    pub(crate) const VMODE: Field = Field::bit(21);
    pub(crate) const VMAG: Field = Field::bit(20);
    pub(crate) const FCAL: Field = Field::bits(14, 12);
    pub(crate) const FIFTY: Field = Field::bit(11);
    pub(crate) const THIGH: Field = Field::bits(10, 0);
}

pub(crate) mod cnfg_emux {
    use super::Field;

    pub(crate) const POL: Field = Field::bit(23);
    pub(crate) const OPENP: Field = Field::bit(21);
    pub(crate) const OPENN: Field = Field::bit(20);
    pub(crate) const CALP_SEL: Field = Field::bits(19, 18);
    pub(crate) const CALN_SEL: Field = Field::bits(17, 16);
}

pub(crate) mod cnfg_ecg {
    use super::Field;

    pub(crate) const RATE: Field = Field::bits(23, 22);
    pub(crate) const GAIN: Field = Field::bits(17, 16);
    pub(crate) const DHPF: Field = Field::bit(14);
    pub(crate) const DLPF: Field = Field::bits(13, 12);
}

pub(crate) mod cnfg_rtor1 {
    use super::Field;

    pub(crate) const WNDW: Field = Field::bits(23, 20);
    // GAIN as in Tables 30 and 31; the summary map on p. 25 says RGAIN.
    pub(crate) const GAIN: Field = Field::bits(19, 16);
    pub(crate) const EN_RTOR: Field = Field::bit(15);
    pub(crate) const PAVG: Field = Field::bits(13, 12);
    pub(crate) const PTSF: Field = Field::bits(11, 8);
}

pub(crate) mod cnfg_rtor2 {
    use super::Field;

    pub(crate) const HOFF: Field = Field::bits(21, 16);
    pub(crate) const RAVG: Field = Field::bits(13, 12);
    pub(crate) const RHSF: Field = Field::bits(10, 8);
}

pub(crate) const ECG_FIFO_BURST: u8 = 0x20;
pub(crate) const ECG_FIFO: u8 = 0x21;
pub(crate) const RTOR: u8 = 0x25;

// Each 3-byte word of an ECG_FIFO or ECG_FIFO_BURST read (Table 32).
pub(crate) mod ecg_fifo {
    use super::Field;

    // Table 32 names it only in prose: "ECG Sample Voltage Data".
    pub(crate) const DATA: Field = Field::bits(23, 6);
    pub(crate) const ETAG: Field = Field::bits(5, 3);
    pub(crate) const PTAG: Field = Field::bits(2, 0);
}

pub(crate) mod rtor {
    use super::Field;

    // Table 32 names it only in prose: "RTOR Interval Timing Data".
    pub(crate) const DATA: Field = Field::bits(23, 10);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Bits the datasheet names in each register, plus INFO's PATTERN; the rest are "x" or fixed.
    const LAYOUTS: [(&str, &[Field], u32); 13] = [
        (
            "STATUS",
            &[
                status::EINT,
                status::EOVF,
                status::FSTINT,
                status::DCLOFFINT,
                status::LONINT,
                status::RRINT,
                status::SAMP,
                status::PLLINT,
                status::LDOFF_PH,
                status::LDOFF_PL,
                status::LDOFF_NH,
                status::LDOFF_NL,
            ],
            0xF0_0F_0F,
        ),
        (
            "EN_INT",
            &[
                en_int::EN_EINT,
                en_int::EN_EOVF,
                en_int::EN_FSTINT,
                en_int::EN_DCLOFFINT,
                en_int::EN_LONINT,
                en_int::EN_RRINT,
                en_int::EN_SAMP,
                en_int::EN_PLLINT,
                en_int::INTB_TYPE,
            ],
            0xF0_0F_03,
        ),
        (
            "MNGR_INT",
            &[
                mngr_int::EFIT,
                mngr_int::CLR_FAST,
                mngr_int::CLR_RRINT,
                mngr_int::CLR_SAMP,
                mngr_int::SAMP_IT,
            ],
            0xF8_00_77,
        ),
        ("MNGR_DYN", &[mngr_dyn::FAST, mngr_dyn::FAST_TH], 0xFF_00_00),
        ("INFO", &[info::PATTERN, info::REV_ID], 0xFF_00_00),
        (
            "CNFG_GEN",
            &[
                cnfg_gen::EN_ULP_LON,
                cnfg_gen::FMSTR,
                cnfg_gen::EN_ECG,
                cnfg_gen::EN_DCLOFF,
                cnfg_gen::DCLOFF_IPOL,
                cnfg_gen::DCLOFF_IMAG,
                cnfg_gen::DCLOFF_VTH,
                cnfg_gen::EN_RBIAS,
                cnfg_gen::RBIASV,
                cnfg_gen::RBIASP,
                cnfg_gen::RBIASN,
            ],
            0xF8_3F_FF,
        ),
        (
            "CNFG_CAL",
            &[
                cnfg_cal::EN_VCAL,
                cnfg_cal::VMODE,
                cnfg_cal::VMAG,
                cnfg_cal::FCAL,
                cnfg_cal::FIFTY,
                cnfg_cal::THIGH,
            ],
            0x70_7F_FF,
        ),
        (
            "CNFG_EMUX",
            &[
                cnfg_emux::POL,
                cnfg_emux::OPENP,
                cnfg_emux::OPENN,
                cnfg_emux::CALP_SEL,
                cnfg_emux::CALN_SEL,
            ],
            0xBF_00_00,
        ),
        (
            "CNFG_ECG",
            &[
                cnfg_ecg::RATE,
                cnfg_ecg::GAIN,
                cnfg_ecg::DHPF,
                cnfg_ecg::DLPF,
            ],
            0xC3_70_00,
        ),
        (
            "CNFG_RTOR1",
            &[
                cnfg_rtor1::WNDW,
                cnfg_rtor1::GAIN,
                cnfg_rtor1::EN_RTOR,
                cnfg_rtor1::PAVG,
                cnfg_rtor1::PTSF,
            ],
            0xFF_BF_00,
        ),
        (
            "CNFG_RTOR2",
            &[cnfg_rtor2::HOFF, cnfg_rtor2::RAVG, cnfg_rtor2::RHSF],
            0x3F_37_00,
        ),
        (
            "ECG_FIFO",
            &[ecg_fifo::DATA, ecg_fifo::ETAG, ecg_fifo::PTAG],
            0xFF_FF_FF,
        ),
        ("RTOR", &[rtor::DATA], 0xFF_FC_00),
    ];

    /// Sets every bit from `field.lsb` up to `field.msb`.
    ///
    /// ```text
    /// mask(cnfg_ecg::GAIN), GAIN is bits 17..16:
    ///
    ///           23   19   15   11   7    3
    /// 1 << 16   0000_0001_0000_0000_0000_0000
    /// 1 << 17   0000_0010_0000_0000_0000_0000
    /// result    0000_0011_0000_0000_0000_0000   = 0x03_00_00
    /// ```
    fn mask(field: Field) -> u32 {
        (field.lsb..=field.msb).fold(0, |mask, bit| mask | 1 << bit)
    }

    /// ORs the masks of `fields`.
    ///
    /// ```text
    /// union(&[cnfg_ecg::RATE, cnfg_ecg::GAIN, cnfg_ecg::DHPF, cnfg_ecg::DLPF]):
    ///
    ///           23   19   15   11   7    3
    /// RATE      1100_0000_0000_0000_0000_0000
    /// GAIN      0000_0011_0000_0000_0000_0000
    /// DHPF      0000_0000_0100_0000_0000_0000
    /// DLPF      0000_0000_0011_0000_0000_0000
    /// result    1100_0011_0111_0000_0000_0000   = 0xC3_70_00
    /// ```
    fn union(fields: &[Field]) -> u32 {
        fields.iter().fold(0, |acc, &field| acc | mask(field))
    }

    #[test]
    fn fields_match_the_datasheet_mask() {
        for (name, fields, datasheet_mask) in LAYOUTS {
            let mismatch = union(fields) ^ datasheet_mask;
            assert_eq!(
                mismatch, 0,
                "{name}: fields and datasheet mask differ in bits {mismatch:#08X}"
            );
        }
    }

    #[test]
    fn fields_do_not_overlap() {
        for (name, fields, _) in LAYOUTS {
            let widths: u32 = fields.iter().map(|&field| mask(field).count_ones()).sum();
            assert_eq!(widths, union(fields).count_ones(), "{name}: fields overlap");
        }
    }

    #[test]
    fn info_pattern_is_0101_in_bits_23_to_20() {
        assert_eq!(info::PATTERN_VALUE << info::PATTERN.lsb, 0x50_00_00);
    }

    #[test]
    fn extract_returns_the_field_shifted_to_bit_0() {
        const CASES: [(&str, Field, u32, u32); 7] = [
            ("moves field to bit 0", info::REV_ID, 0x53_12_34, 0x3),
            ("all bits set", cnfg_ecg::GAIN, 0xFF_FF_FF, 0b11),
            ("field clear, rest set", cnfg_ecg::GAIN, 0xFC_FF_FF, 0),
            ("field at top of word", info::PATTERN, 0x5F_FF_FF, 0b0101),
            ("set bit 0", status::LDOFF_NL, 0xFF_FF_FF, 1),
            ("clear bit 0", status::LDOFF_NL, 0xFF_FF_FE, 0),
            ("widest field", ecg_fifo::DATA, 0xFF_FF_FF, 0x3_FF_FF),
        ];
        for (case, field, word, expected) in CASES {
            assert_eq!(field.extract(word), expected, "{case}");
        }
    }

    #[test]
    fn place_shifts_the_value_into_the_field() {
        const CASES: [(&str, Field, u32, u32); 5] = [
            ("moves value to field", cnfg_ecg::GAIN, 0b10, 0x02_00_00),
            ("set bit 0", status::LDOFF_NL, 1, 0x00_00_01),
            ("field at top of word", info::PATTERN, 0b0101, 0x50_00_00),
            ("too wide, masked", cnfg_ecg::DLPF, 0b111, 0x00_30_00),
            ("widest field", ecg_fifo::DATA, 0x3_FF_FF, 0xFF_FF_C0),
        ];
        for (case, field, value, expected) in CASES {
            assert_eq!(field.place(value), expected, "{case}");
        }
    }

    #[test]
    fn extract_undoes_place() {
        const CASES: [(&str, Field, u32); 5] = [
            ("2-bit field", cnfg_ecg::GAIN, 0b10),
            ("5-bit field", mngr_int::EFIT, 0b1_0110),
            ("bit 0", status::LDOFF_NL, 1),
            ("11-bit field", cnfg_cal::THIGH, 0x5A5),
            ("widest field", ecg_fifo::DATA, 0x2_AA_AA),
        ];
        for (case, field, value) in CASES {
            assert_eq!(field.extract(field.place(value)), value, "{case}");
        }
    }

    #[test]
    fn addresses_are_unique_7_bit_values() {
        const ADDRESSES: [u8; 20] = [
            NO_OP,
            NO_OP_7F,
            SW_RST,
            SYNCH,
            FIFO_RST,
            STATUS,
            EN_INT,
            EN_INT2,
            MNGR_INT,
            MNGR_DYN,
            INFO,
            CNFG_GEN,
            CNFG_CAL,
            CNFG_EMUX,
            CNFG_ECG,
            CNFG_RTOR1,
            CNFG_RTOR2,
            ECG_FIFO_BURST,
            ECG_FIFO,
            RTOR,
        ];
        let mut seen: u128 = 0;
        for addr in ADDRESSES {
            assert!(addr < 0x80, "{addr:#04X} does not fit REG[6:0]");
            let bit = 1 << addr;
            assert_eq!(seen & bit, 0, "{addr:#04X} is used twice");
            seen |= bit;
        }
    }
}
