use crate::reg;
use crate::reg::Field;

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DeviceStatus(u32);

impl DeviceStatus {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no STATUS read in the driver constructs it yet")
    )]
    pub(crate) const fn new(word: u32) -> Self {
        Self(word)
    }

    #[must_use]
    #[doc(alias = "EINT")]
    pub const fn is_fifo_threshold_reached(self) -> bool {
        self.is_set(reg::status::EINT)
    }

    #[must_use]
    #[doc(alias = "EOVF")]
    pub const fn has_fifo_overflowed(self) -> bool {
        self.is_set(reg::status::EOVF)
    }

    #[must_use]
    #[doc(alias = "FSTINT")]
    pub const fn has_entered_fast_recovery(self) -> bool {
        self.is_set(reg::status::FSTINT)
    }

    #[must_use]
    #[doc(alias = "DCLOFFINT")]
    pub const fn is_lead_off(self) -> bool {
        self.is_set(reg::status::DCLOFFINT)
    }

    #[must_use]
    #[doc(alias = "LONINT")]
    pub const fn is_ulp_lead_on(self) -> bool {
        self.is_set(reg::status::LONINT)
    }

    #[must_use]
    #[doc(alias = "RRINT")]
    pub const fn has_r_event(self) -> bool {
        self.is_set(reg::status::RRINT)
    }

    #[must_use]
    #[doc(alias = "SAMP")]
    pub const fn has_sample_pulse(self) -> bool {
        self.is_set(reg::status::SAMP)
    }

    #[must_use]
    #[doc(alias = "PLLINT")]
    pub const fn is_pll_unlocked(self) -> bool {
        self.is_set(reg::status::PLLINT)
    }

    #[must_use]
    #[doc(alias = "LDOFF_PH")]
    pub const fn is_ecgp_above_threshold(self) -> bool {
        self.is_set(reg::status::LDOFF_PH)
    }

    #[must_use]
    #[doc(alias = "LDOFF_PL")]
    pub const fn is_ecgp_below_threshold(self) -> bool {
        self.is_set(reg::status::LDOFF_PL)
    }

    #[must_use]
    #[doc(alias = "LDOFF_NH")]
    pub const fn is_ecgn_above_threshold(self) -> bool {
        self.is_set(reg::status::LDOFF_NH)
    }

    #[must_use]
    #[doc(alias = "LDOFF_NL")]
    pub const fn is_ecgn_below_threshold(self) -> bool {
        self.is_set(reg::status::LDOFF_NL)
    }

    const fn is_set(self, field: Field) -> bool {
        field.extract(self.0) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Case = (&'static str, fn(DeviceStatus) -> bool, u32);
    // Table 7, one bit per case.
    const BITS: [Case; 12] = [
        ("EINT", DeviceStatus::is_fifo_threshold_reached, 0x80_00_00),
        ("EOVF", DeviceStatus::has_fifo_overflowed, 0x40_00_00),
        (
            "FSTINT",
            DeviceStatus::has_entered_fast_recovery,
            0x20_00_00,
        ),
        ("DCLOFFINT", DeviceStatus::is_lead_off, 0x10_00_00),
        ("LONINT", DeviceStatus::is_ulp_lead_on, 0x00_08_00),
        ("RRINT", DeviceStatus::has_r_event, 0x00_04_00),
        ("SAMP", DeviceStatus::has_sample_pulse, 0x00_02_00),
        ("PLLINT", DeviceStatus::is_pll_unlocked, 0x00_01_00),
        (
            "LDOFF_PH",
            DeviceStatus::is_ecgp_above_threshold,
            0x00_00_08,
        ),
        (
            "LDOFF_PL",
            DeviceStatus::is_ecgp_below_threshold,
            0x00_00_04,
        ),
        (
            "LDOFF_NH",
            DeviceStatus::is_ecgn_above_threshold,
            0x00_00_02,
        ),
        (
            "LDOFF_NL",
            DeviceStatus::is_ecgn_below_threshold,
            0x00_00_01,
        ),
    ];

    /// ORs the bit of every method that returns `true`.
    ///
    /// ```text
    /// bits_of_true_methods(DeviceStatus::new(0x80_02_10)):
    ///
    ///           23   19   15   11   7    3
    /// word      1000_0000_0000_0010_0001_0000   EINT, SAMP and reserved bit 4
    /// EINT      1000_0000_0000_0000_0000_0000   is_fifo_threshold_reached
    /// SAMP      0000_0000_0000_0010_0000_0000   has_sample_pulse
    /// result    1000_0000_0000_0010_0000_0000   = 0x80_02_00
    /// ```
    fn bits_of_true_methods(status: DeviceStatus) -> u32 {
        BITS.iter()
            .filter(|(_, method, _)| method(status))
            .fold(0, |acc, &(_, _, bit)| acc | bit)
    }

    #[test]
    fn each_bit_sets_only_its_own_method() {
        for (name, _, bit) in BITS {
            let bits = bits_of_true_methods(DeviceStatus::new(bit));
            assert_eq!(bits, bit, "{name}: true methods give {bits:#08X}");
        }
    }

    #[test]
    fn reserved_bits_set_no_method() {
        // The bits marked x in Table 7.
        const RESERVED: u32 = 0x0F_F0_F0;
        let bits = bits_of_true_methods(DeviceStatus::new(RESERVED));
        assert_eq!(bits, 0, "true methods give {bits:#08X}");
    }
}
