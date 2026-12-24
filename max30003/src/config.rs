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
    pub(crate) cnfg_gen: u32,
    pub(crate) cnfg_emux: u32,
    pub(crate) cnfg_ecg: u32,
    pub(crate) mngr_int: u32,
    pub(crate) cnfg_rtor1: u32,
    pub(crate) cnfg_rtor2: u32,
}

impl ConfigWords {
    const REGISTER_COUNT: usize = 6;

    pub(crate) const fn registers(self) -> [(u8, u32); Self::REGISTER_COUNT] {
        // CNFG_GEN first, in case EN_RTOR is dropped like EN_RBIAS when EN_ECG
        // isn't set yet (pp. 33, 40).
        [
            (reg::CNFG_GEN, self.cnfg_gen),
            (reg::CNFG_EMUX, self.cnfg_emux),
            (reg::CNFG_ECG, self.cnfg_ecg),
            (reg::MNGR_INT, self.mngr_int),
            (reg::CNFG_RTOR1, self.cnfg_rtor1),
            (reg::CNFG_RTOR2, self.cnfg_rtor2),
        ]
    }
}

impl Config {
    pub(crate) const fn encode(&self) -> ConfigWords {
        ConfigWords {
            cnfg_gen: self.cnfg_gen(),
            cnfg_emux: self.cnfg_emux(),
            cnfg_ecg: self.cnfg_ecg(),
            mngr_int: self.mngr_int(),
            cnfg_rtor1: self.cnfg_rtor1(),
            cnfg_rtor2: self.cnfg_rtor2(),
        }
    }

    const fn cnfg_gen(&self) -> u32 {
        const ULP_LON_DISABLED: u32 = 0;
        const ECG_ENABLED: u32 = 1;
        const DCLOFF_DISABLED: u32 = 0;
        const RBIAS_ENABLED: u32 = 1;
        let (fmstr, _) = self.sample_rate.fmstr_and_rate();
        let bias = match self.lead_bias {
            None => 0,
            Some(bias) => {
                reg::cnfg_gen::EN_RBIAS.place(RBIAS_ENABLED)
                    | reg::cnfg_gen::RBIASV.place(bias.resistance as u32)
                    | reg::cnfg_gen::RBIASP.place(bias.ecgp as u32)
                    | reg::cnfg_gen::RBIASN.place(bias.ecgn as u32)
            }
        };
        reg::cnfg_gen::EN_ULP_LON.place(ULP_LON_DISABLED)
            | reg::cnfg_gen::FMSTR.place(fmstr)
            | reg::cnfg_gen::EN_ECG.place(ECG_ENABLED)
            | reg::cnfg_gen::EN_DCLOFF.place(DCLOFF_DISABLED)
            | bias
    }

    const fn cnfg_emux(&self) -> u32 {
        // OPENP and OPENN reset to 1, isolating the electrodes (p. 36).
        const CONNECTED: u32 = 0;
        const NO_CALIBRATION: u32 = 0;
        reg::cnfg_emux::POL.place(self.polarity as u32)
            | reg::cnfg_emux::OPENP.place(CONNECTED)
            | reg::cnfg_emux::OPENN.place(CONNECTED)
            | reg::cnfg_emux::CALP_SEL.place(NO_CALIBRATION)
            | reg::cnfg_emux::CALN_SEL.place(NO_CALIBRATION)
    }

    const fn cnfg_ecg(&self) -> u32 {
        let (_, rate) = self.sample_rate.fmstr_and_rate();
        reg::cnfg_ecg::RATE.place(rate)
            | reg::cnfg_ecg::GAIN.place(self.gain as u32)
            | reg::cnfg_ecg::DHPF.place(self.high_pass as u32)
            | reg::cnfg_ecg::DLPF.place(self.sample_rate.dlpf())
    }

    const fn mngr_int(&self) -> u32 {
        // Otherwise FSTINT holds INTB low for the whole fast recovery (p. 29).
        const CLR_FAST_ON_STATUS_READ: u32 = 1;
        // Keeps the ECG side's STATUS reads from clearing INT2B (p. 29).
        const CLR_RRINT_ON_RTOR_READ: u32 = 0b01;
        // 0 is for debug only (p. 29).
        const CLR_SAMP_SELF: u32 = 1;
        const SAMP_EVERY_SAMPLE: u32 = 0;
        reg::mngr_int::EFIT.place(self.fifo_threshold.efit)
            | reg::mngr_int::CLR_FAST.place(CLR_FAST_ON_STATUS_READ)
            | reg::mngr_int::CLR_RRINT.place(CLR_RRINT_ON_RTOR_READ)
            | reg::mngr_int::CLR_SAMP.place(CLR_SAMP_SELF)
            | reg::mngr_int::SAMP_IT.place(SAMP_EVERY_SAMPLE)
    }

    const fn cnfg_rtor1(&self) -> u32 {
        const RTOR_ENABLED: u32 = 1;
        let Some(r2r) = self.r2r else {
            return 0;
        };
        reg::cnfg_rtor1::WNDW.place(r2r.window.wndw)
            | reg::cnfg_rtor1::GAIN.place(r2r.gain as u32)
            | reg::cnfg_rtor1::EN_RTOR.place(RTOR_ENABLED)
            | reg::cnfg_rtor1::PAVG.place(r2r.peak_averaging.code)
            | reg::cnfg_rtor1::PTSF.place(r2r.peak_threshold.ptsf)
    }

    const fn cnfg_rtor2(&self) -> u32 {
        let Some(r2r) = self.r2r else {
            return 0;
        };
        reg::cnfg_rtor2::HOFF.place(r2r.min_hold_off.hoff)
            | reg::cnfg_rtor2::RAVG.place(r2r.interval_averaging.code)
            | reg::cnfg_rtor2::RHSF.place(r2r.hold_off_scale.rhsf)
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

    fn with(change: impl FnOnce(&mut Config)) -> Config {
        let mut cfg = Config::default();
        change(&mut cfg);
        cfg
    }

    fn rate(sample_rate: SampleRate) -> Config {
        with(|c| c.sample_rate = sample_rate)
    }

    fn bias(change: impl FnOnce(&mut LeadBias)) -> Config {
        with(|c| change(c.lead_bias.as_mut().expect("default has a lead bias")))
    }

    fn r2r(change: impl FnOnce(&mut R2r)) -> Config {
        with(|c| change(c.r2r.as_mut().expect("default has R-to-R on")))
    }

    #[test]
    fn cnfg_gen_encoding() {
        // EN_ULP_LON[23:22], FMSTR[21:20], EN_ECG[19], EN_DCLOFF[13:12], EN_RBIAS[5:4],
        // RBIASV[3:2], RBIASP[1], RBIASN[0] (Table 20).
        #[expect(
            clippy::mistyped_literal_suffixes,
            reason = "0x08_00_16 is grouped in bytes, not suffixed i16"
        )]
        let cases = [
            (Config::default(), 0x08_00_17),
            (rate(SampleRate::Sps512(LowPass512::Hz40)), 0x08_00_17),
            (rate(SampleRate::Sps256(LowPass256::Hz40)), 0x08_00_17),
            (rate(SampleRate::Sps500(LowPass512::Hz40)), 0x18_00_17),
            (rate(SampleRate::Sps250(LowPass256::Hz40)), 0x18_00_17),
            (rate(SampleRate::Sps125(LowPass128::Hz28)), 0x18_00_17),
            (rate(SampleRate::Sps200(LowPass200::Hz40)), 0x28_00_17),
            (rate(SampleRate::Sps199_8(LowPass200::Hz40)), 0x38_00_17),
            (with(|c| c.lead_bias = None), 0x08_00_00),
            (
                bias(|b| b.resistance = LeadBiasResistance::MOhm50),
                0x08_00_13,
            ),
            (
                bias(|b| b.resistance = LeadBiasResistance::MOhm200),
                0x08_00_1B,
            ),
            (bias(|b| b.ecgp = false), 0x08_00_15),
            (bias(|b| b.ecgn = false), 0x08_00_16),
        ];
        for (cfg, word) in cases {
            assert_eq!(cfg.encode().cnfg_gen, word, "{cfg:?}");
        }
    }

    #[test]
    fn cnfg_emux_encoding() {
        // POL[23], OPENP[21], OPENN[20], CALP_SEL[19:18], CALN_SEL[17:16] (Table 25).
        let cases = [
            (Config::default(), 0x00_00_00),
            (with(|c| c.polarity = Polarity::Inverted), 0x80_00_00),
        ];
        for (cfg, word) in cases {
            assert_eq!(cfg.encode().cnfg_emux, word, "{cfg:?}");
        }
    }

    #[test]
    fn cnfg_ecg_encoding() {
        // RATE[23:22], GAIN[17:16], DHPF[14], DLPF[13:12] (Table 27).
        let cases = [
            (Config::default(), 0x80_50_00),
            (with(|c| c.gain = Gain::X40), 0x81_50_00),
            (with(|c| c.gain = Gain::X80), 0x82_50_00),
            (with(|c| c.gain = Gain::X160), 0x83_50_00),
            (with(|c| c.high_pass = HighPass::Bypass), 0x80_10_00),
            (rate(SampleRate::Sps512(LowPass512::Bypass)), 0x00_40_00),
            (rate(SampleRate::Sps512(LowPass512::Hz40)), 0x00_50_00),
            (rate(SampleRate::Sps512(LowPass512::Hz100)), 0x00_60_00),
            (rate(SampleRate::Sps512(LowPass512::Hz150)), 0x00_70_00),
            (rate(SampleRate::Sps256(LowPass256::Bypass)), 0x40_40_00),
            (rate(SampleRate::Sps256(LowPass256::Hz40)), 0x40_50_00),
            (rate(SampleRate::Sps256(LowPass256::Hz100)), 0x40_60_00),
            (rate(SampleRate::Sps128(LowPass128::Bypass)), 0x80_40_00),
            (rate(SampleRate::Sps500(LowPass512::Hz150)), 0x00_70_00),
            (rate(SampleRate::Sps250(LowPass256::Hz100)), 0x40_60_00),
            (rate(SampleRate::Sps125(LowPass128::Hz28)), 0x80_50_00),
            (rate(SampleRate::Sps200(LowPass200::Bypass)), 0x80_40_00),
            (rate(SampleRate::Sps200(LowPass200::Hz40)), 0x80_50_00),
            (rate(SampleRate::Sps199_8(LowPass200::Hz40)), 0x80_50_00),
        ];
        for (cfg, word) in cases {
            assert_eq!(cfg.encode().cnfg_ecg, word, "{cfg:?}");
        }
    }

    #[test]
    fn mngr_int_encoding() {
        // EFIT[23:19], CLR_FAST[6], CLR_RRINT[5:4], CLR_SAMP[2], SAMP_IT[1:0] (Table 11).
        let cases = [
            (Config::default(), 0x78_00_54),
            (
                with(|c| c.fifo_threshold = FifoThreshold::new::<1>()),
                0x00_00_54,
            ),
            (
                with(|c| c.fifo_threshold = FifoThreshold::new::<32>()),
                0xF8_00_54,
            ),
        ];
        for (cfg, word) in cases {
            assert_eq!(cfg.encode().mngr_int, word, "{cfg:?}");
        }
    }

    #[test]
    fn cnfg_rtor1_encoding() {
        // WNDW[23:20], GAIN[19:16], EN_RTOR[15], PAVG[13:12], PTSF[11:8] (Table 30).
        let cases = [
            (Config::default(), 0x3F_A3_00),
            (with(|c| c.r2r = None), 0x00_00_00),
            (r2r(|r| r.window = R2rWindow::new::<6>()), 0x0F_A3_00),
            (r2r(|r| r.window = R2rWindow::new::<28>()), 0xBF_A3_00),
            (r2r(|r| r.gain = R2rGain::X1), 0x30_A3_00),
            (r2r(|r| r.gain = R2rGain::X2), 0x31_A3_00),
            (r2r(|r| r.gain = R2rGain::X4), 0x32_A3_00),
            (r2r(|r| r.gain = R2rGain::X8), 0x33_A3_00),
            (r2r(|r| r.gain = R2rGain::X16), 0x34_A3_00),
            (r2r(|r| r.gain = R2rGain::X32), 0x35_A3_00),
            (r2r(|r| r.gain = R2rGain::X64), 0x36_A3_00),
            (r2r(|r| r.gain = R2rGain::X128), 0x37_A3_00),
            (r2r(|r| r.gain = R2rGain::X256), 0x38_A3_00),
            (r2r(|r| r.gain = R2rGain::X512), 0x39_A3_00),
            (r2r(|r| r.gain = R2rGain::X1024), 0x3A_A3_00),
            (r2r(|r| r.gain = R2rGain::X2048), 0x3B_A3_00),
            (r2r(|r| r.gain = R2rGain::X4096), 0x3C_A3_00),
            (r2r(|r| r.gain = R2rGain::X8192), 0x3D_A3_00),
            (r2r(|r| r.gain = R2rGain::X16384), 0x3E_A3_00),
            (
                r2r(|r| r.peak_averaging = R2rAveraging::new::<2>()),
                0x3F_83_00,
            ),
            (
                r2r(|r| r.peak_averaging = R2rAveraging::new::<16>()),
                0x3F_B3_00,
            ),
            (
                r2r(|r| r.peak_threshold = PeakThreshold::new::<1>()),
                0x3F_A0_00,
            ),
            (
                r2r(|r| r.peak_threshold = PeakThreshold::new::<16>()),
                0x3F_AF_00,
            ),
        ];
        for (cfg, word) in cases {
            assert_eq!(cfg.encode().cnfg_rtor1, word, "{cfg:?}");
        }
    }

    #[test]
    fn cnfg_rtor2_encoding() {
        // HOFF[21:16], RAVG[13:12], RHSF[10:8] (Table 30).
        let cases = [
            (Config::default(), 0x20_24_00),
            (with(|c| c.r2r = None), 0x00_00_00),
            (r2r(|r| r.min_hold_off = MinHoldOff::new::<0>()), 0x00_24_00),
            (
                r2r(|r| r.min_hold_off = MinHoldOff::new::<63>()),
                0x3F_24_00,
            ),
            (
                r2r(|r| r.interval_averaging = R2rAveraging::new::<2>()),
                0x20_04_00,
            ),
            (
                r2r(|r| r.interval_averaging = R2rAveraging::new::<16>()),
                0x20_34_00,
            ),
            (
                r2r(|r| r.hold_off_scale = HoldOffScale::new::<0>()),
                0x20_20_00,
            ),
            (
                r2r(|r| r.hold_off_scale = HoldOffScale::new::<7>()),
                0x20_27_00,
            ),
        ];
        for (cfg, word) in cases {
            assert_eq!(cfg.encode().cnfg_rtor2, word, "{cfg:?}");
        }
    }
}
