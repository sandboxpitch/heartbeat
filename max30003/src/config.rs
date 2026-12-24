use crate::reg;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    pub sample_rate: SampleRate,
    pub gain: Gain,
    pub high_pass: HighPass,
    pub polarity: Polarity,
    #[doc(alias = "EN_RBIAS")]
    pub lead_bias: Option<LeadBias>,
    pub fifo_threshold: FifoThreshold,
    #[doc(alias = "EN_RTOR")]
    pub r2r: Option<R2r>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sample_rate: SampleRate::default(),
            gain: Gain::default(),
            high_pass: HighPass::default(),
            polarity: Polarity::default(),
            // Figure 12's two-electrode circuit has no other bias to hold the
            // inputs within VMID ± 150 mV (p. 18).
            lead_bias: Some(LeadBias {
                resistance: LeadBiasResistance::default(),
                ecgp: true,
                ecgn: true,
            }),
            fifo_threshold: FifoThreshold::default(),
            // INT2B carries only RRINT.
            r2r: Some(R2r::default()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ConfigWords {
    pub(crate) cnfg_ecg: u32,
}

impl Config {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "init doesn't write the config words yet")
    )]
    pub(crate) const fn encode(&self) -> ConfigWords {
        ConfigWords {
            cnfg_ecg: self.cnfg_ecg(),
        }
    }

    const fn cnfg_ecg(&self) -> u32 {
        let (_, rate) = self.sample_rate.fmstr_and_rate();
        reg::cnfg_ecg::RATE.place(rate)
            | reg::cnfg_ecg::GAIN.place(self.gain as u32)
            | reg::cnfg_ecg::DHPF.place(self.high_pass as u32)
            | reg::cnfg_ecg::DLPF.place(self.sample_rate.dlpf())
    }
}

/// FMSTR and RATE together, carrying the low-pass options Table 29 supports at
/// that rate: the chip silently falls back to DLPF = 01 for any other (p. 38).
#[doc(alias("RATE", "FMSTR"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SampleRate {
    Sps512(LowPass512),
    Sps256(LowPass256),
    Sps128(LowPass128),
    Sps500(LowPass512),
    Sps250(LowPass256),
    Sps125(LowPass128),
    Sps200(LowPass200),
    Sps199_8(LowPass200),
}

impl Default for SampleRate {
    fn default() -> Self {
        Self::Sps128(LowPass128::default())
    }
}

impl SampleRate {
    const fn fmstr_and_rate(self) -> (u32, u32) {
        // (FMSTR, RATE), Table 29.
        match self {
            Self::Sps512(_) => (0b00, 0b00),
            Self::Sps256(_) => (0b00, 0b01),
            Self::Sps128(_) => (0b00, 0b10),
            Self::Sps500(_) => (0b01, 0b00),
            Self::Sps250(_) => (0b01, 0b01),
            Self::Sps125(_) => (0b01, 0b10),
            Self::Sps200(_) => (0b10, 0b10),
            Self::Sps199_8(_) => (0b11, 0b10),
        }
    }

    const fn dlpf(self) -> u32 {
        match self {
            Self::Sps512(low_pass) | Self::Sps500(low_pass) => low_pass as u32,
            Self::Sps256(low_pass) | Self::Sps250(low_pass) => low_pass as u32,
            Self::Sps128(low_pass) | Self::Sps125(low_pass) => low_pass as u32,
            Self::Sps200(low_pass) | Self::Sps199_8(low_pass) => low_pass as u32,
        }
    }
}

#[doc(alias = "DLPF")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LowPass512 {
    Bypass = 0b00,
    #[default]
    Hz40 = 0b01,
    Hz100 = 0b10,
    Hz150 = 0b11,
}

#[doc(alias = "DLPF")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LowPass256 {
    Bypass = 0b00,
    #[default]
    Hz40 = 0b01,
    Hz100 = 0b10,
}

#[doc(alias = "DLPF")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LowPass200 {
    Bypass = 0b00,
    #[default]
    Hz40 = 0b01,
}

#[doc(alias = "DLPF")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LowPass128 {
    Bypass = 0b00,
    #[default]
    Hz28 = 0b01,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Gain {
    #[default]
    X20 = 0b00,
    X40 = 0b01,
    X80 = 0b10,
    X160 = 0b11,
}

#[doc(alias = "DHPF")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum HighPass {
    Bypass = 0,
    /// Table 28's corner; p. 19 says 0.4 Hz.
    #[default]
    Hz0_5 = 1,
}

#[doc(alias = "POL")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Polarity {
    #[default]
    NonInverted = 0,
    Inverted = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct LeadBias {
    pub resistance: LeadBiasResistance,
    #[doc(alias = "RBIASP")]
    pub ecgp: bool,
    #[doc(alias = "RBIASN")]
    pub ecgn: bool,
}

#[doc(alias = "RBIASV")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LeadBiasResistance {
    MOhm50 = 0b00,
    #[default]
    MOhm100 = 0b01,
    MOhm200 = 0b10,
}

/// EINT leaves (32 − records) / sample rate to drain the FIFO before it
/// overflows: 125 ms at 128 sps with 16 records, 31 ms at 512 sps.
#[doc(alias = "EFIT")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FifoThreshold {
    efit: u32,
}

impl FifoThreshold {
    #[must_use]
    pub const fn new<const RECORDS: u8>() -> Self {
        const FIFO_DEPTH: u8 = 32;
        const { assert!(RECORDS >= 1 && RECORDS <= FIFO_DEPTH) };
        Self {
            efit: const { (RECORDS - 1) as u32 },
        }
    }
}

impl Default for FifoThreshold {
    fn default() -> Self {
        const RECORDS: u8 = 16;
        Self::new::<RECORDS>()
    }
}

#[doc(alias("CNFG_RTOR1", "CNFG_RTOR2"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct R2r {
    pub window: R2rWindow,
    pub gain: R2rGain,
    #[doc(alias = "PAVG")]
    pub peak_averaging: R2rAveraging,
    pub peak_threshold: PeakThreshold,
    pub min_hold_off: MinHoldOff,
    #[doc(alias = "RAVG")]
    pub interval_averaging: R2rAveraging,
    pub hold_off_scale: HoldOffScale,
}

/// Averages over about one QRS width; one period is the R-to-R timing
/// resolution, about 8 ms (Table 22).
#[doc(alias = "WNDW")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct R2rWindow {
    wndw: u32,
}

impl R2rWindow {
    /// Even `PERIODS` from 6 to 28.
    #[must_use]
    pub const fn new<const PERIODS: u8>() -> Self {
        const MIN: u8 = 6;
        const MAX: u8 = 28;
        const STEP: u8 = 2;
        const { assert!(PERIODS >= MIN && PERIODS <= MAX && PERIODS.is_multiple_of(STEP)) };
        Self {
            wndw: const { ((PERIODS - MIN) / STEP) as u32 },
        }
    }
}

impl Default for R2rWindow {
    fn default() -> Self {
        const PERIODS: u8 = 12;
        Self::new::<PERIODS>()
    }
}

#[doc(alias = "RGAIN")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum R2rGain {
    X1 = 0b0000,
    X2 = 0b0001,
    X4 = 0b0010,
    X8 = 0b0011,
    X16 = 0b0100,
    X32 = 0b0101,
    X64 = 0b0110,
    X128 = 0b0111,
    X256 = 0b1000,
    X512 = 0b1001,
    X1024 = 0b1010,
    X2048 = 0b1011,
    X4096 = 0b1100,
    X8192 = 0b1101,
    X16384 = 0b1110,
    #[default]
    AutoScale = 0b1111,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct R2rAveraging {
    code: u32,
}

impl R2rAveraging {
    /// `FACTOR` of 2, 4, 8 or 16.
    #[must_use]
    pub const fn new<const FACTOR: u8>() -> Self {
        const MIN: u8 = 2;
        const MAX: u8 = 16;
        const { assert!(FACTOR >= MIN && FACTOR <= MAX && FACTOR.is_power_of_two()) };
        Self {
            code: const { FACTOR.trailing_zeros() - 1 },
        }
    }
}

impl Default for R2rAveraging {
    fn default() -> Self {
        const FACTOR: u8 = 8;
        Self::new::<FACTOR>()
    }
}

#[doc(alias = "PTSF")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PeakThreshold {
    ptsf: u32,
}

impl PeakThreshold {
    /// `SIXTEENTHS` of the peak average, from 1 to 16.
    #[must_use]
    pub const fn new<const SIXTEENTHS: u8>() -> Self {
        const MAX: u8 = 16;
        const { assert!(SIXTEENTHS >= 1 && SIXTEENTHS <= MAX) };
        Self {
            ptsf: const { (SIXTEENTHS - 1) as u32 },
        }
    }
}

impl Default for PeakThreshold {
    fn default() -> Self {
        const SIXTEENTHS: u8 = 4;
        Self::new::<SIXTEENTHS>()
    }
}

/// One period is the R-to-R timing resolution, about 8 ms (Table 22).
#[doc(alias = "HOFF")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct MinHoldOff {
    hoff: u32,
}

impl MinHoldOff {
    /// `PERIODS` from 0 to 63.
    #[must_use]
    pub const fn new<const PERIODS: u8>() -> Self {
        const MAX: u8 = 63;
        const { assert!(PERIODS <= MAX) };
        Self {
            hoff: PERIODS as u32,
        }
    }
}

impl Default for MinHoldOff {
    fn default() -> Self {
        const PERIODS: u8 = 32;
        Self::new::<PERIODS>()
    }
}

#[doc(alias = "RHSF")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct HoldOffScale {
    rhsf: u32,
}

impl HoldOffScale {
    /// `EIGHTHS` of the average R-to-R interval, from 0 to 7; 0 leaves
    /// [`MinHoldOff`] as the only hold-off.
    #[must_use]
    pub const fn new<const EIGHTHS: u8>() -> Self {
        const MAX: u8 = 7;
        const { assert!(EIGHTHS <= MAX) };
        Self {
            rhsf: EIGHTHS as u32,
        }
    }
}

impl Default for HoldOffScale {
    fn default() -> Self {
        const EIGHTHS: u8 = 4;
        Self::new::<EIGHTHS>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_encodes_cnfg_ecg_reset_value() {
        assert_eq!(Config::default().encode().cnfg_ecg, 0x80_50_00);
    }

    #[test]
    fn each_gain_encodes_its_table_28_code() {
        const CASES: [(Gain, u32); 4] = [
            (Gain::X20, 0b00),
            (Gain::X40, 0b01),
            (Gain::X80, 0b10),
            (Gain::X160, 0b11),
        ];
        for (gain, code) in CASES {
            let cfg = Config {
                gain,
                ..Config::default()
            };
            let word = cfg.encode().cnfg_ecg;
            assert_eq!(reg::cnfg_ecg::GAIN.extract(word), code, "{gain:?}");
        }
    }

    #[test]
    fn each_high_pass_encodes_its_table_28_code() {
        const CASES: [(HighPass, u32); 2] = [(HighPass::Bypass, 0), (HighPass::Hz0_5, 1)];
        for (high_pass, code) in CASES {
            let cfg = Config {
                high_pass,
                ..Config::default()
            };
            let word = cfg.encode().cnfg_ecg;
            assert_eq!(reg::cnfg_ecg::DHPF.extract(word), code, "{high_pass:?}");
        }
    }

    #[test]
    fn each_sample_rate_encodes_its_table_29_rate_and_low_pass() {
        // (sample rate, RATE, DLPF)
        const CASES: [(SampleRate, u32, u32); 15] = [
            (SampleRate::Sps512(LowPass512::Bypass), 0b00, 0b00),
            (SampleRate::Sps512(LowPass512::Hz40), 0b00, 0b01),
            (SampleRate::Sps512(LowPass512::Hz100), 0b00, 0b10),
            (SampleRate::Sps512(LowPass512::Hz150), 0b00, 0b11),
            (SampleRate::Sps256(LowPass256::Bypass), 0b01, 0b00),
            (SampleRate::Sps256(LowPass256::Hz40), 0b01, 0b01),
            (SampleRate::Sps256(LowPass256::Hz100), 0b01, 0b10),
            (SampleRate::Sps128(LowPass128::Bypass), 0b10, 0b00),
            (SampleRate::Sps128(LowPass128::Hz28), 0b10, 0b01),
            (SampleRate::Sps500(LowPass512::Hz150), 0b00, 0b11),
            (SampleRate::Sps250(LowPass256::Hz100), 0b01, 0b10),
            (SampleRate::Sps125(LowPass128::Hz28), 0b10, 0b01),
            (SampleRate::Sps200(LowPass200::Bypass), 0b10, 0b00),
            (SampleRate::Sps200(LowPass200::Hz40), 0b10, 0b01),
            (SampleRate::Sps199_8(LowPass200::Hz40), 0b10, 0b01),
        ];
        for (sample_rate, rate, dlpf) in CASES {
            let cfg = Config {
                sample_rate,
                ..Config::default()
            };
            let word = cfg.encode().cnfg_ecg;
            assert_eq!(reg::cnfg_ecg::RATE.extract(word), rate, "{sample_rate:?}");
            assert_eq!(reg::cnfg_ecg::DLPF.extract(word), dlpf, "{sample_rate:?}");
        }
    }
}
