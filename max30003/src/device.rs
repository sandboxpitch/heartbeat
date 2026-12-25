use crate::Config;
use crate::DeviceInfo;
use crate::DeviceStatus;
use crate::Error;
use crate::reg;
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::spi::{Operation, SpiDevice};

const PLL_LOCK_TIMEOUT_MS: u32 = 1000;
const PLL_POLL_INTERVAL_MS: u32 = 10;
const MAX_PLL_POLLS: u32 = PLL_LOCK_TIMEOUT_MS / PLL_POLL_INTERVAL_MS;
/// The value of a 1-bit `EN_*` field that switches on what the field controls.
const ENABLED: u32 = 1;

#[derive(Debug)]
pub struct Max30003<SPI> {
    spi: SPI,
    config: Config,
}

impl<SPI: SpiDevice> Max30003<SPI> {
    #[must_use]
    pub const fn new(spi: SPI, config: Config) -> Self {
        Self { spi, config }
    }

    pub async fn init(
        &mut self,
        delay: &mut impl DelayNs,
    ) -> Result<DeviceInfo, Error<SPI::Error>> {
        // The enables share their register with INTB_TYPE, whose reset value
        // is 0b11 (p. 28).
        const OPEN_DRAIN_WITH_PULLUP: u32 = 0b11;
        const EN_INT_WORD: u32 = reg::en_int::EN_EINT.place(ENABLED)
            | reg::en_int::EN_EOVF.place(ENABLED)
            | reg::en_int::EN_FSTINT.place(ENABLED)
            | reg::en_int::EN_DCLOFFINT.place(ENABLED)
            | reg::en_int::EN_PLLINT.place(ENABLED)
            | reg::en_int::INTB_TYPE.place(OPEN_DRAIN_WITH_PULLUP);
        const EN_INT2_WORD: u32 = reg::en_int::EN_RRINT.place(ENABLED)
            | reg::en_int::INTB_TYPE.place(OPEN_DRAIN_WITH_PULLUP);

        self.reset_to_defaults().await?;
        let dev_info = self.verify_device().await?;
        for (addr, word) in self.config.encode().registers() {
            self.write_reg(addr, word).await?;
        }
        self.wait_for_pll_lock(delay).await?;
        self.restart_ecg().await?;
        // After SYNCH, so INTB stays high through the FIFO overflow and PLLINT
        // left over from the PLL wait.
        self.write_reg(reg::EN_INT, EN_INT_WORD).await?;
        self.write_reg(reg::EN_INT2, EN_INT2_WORD).await?;
        Ok(dev_info)
    }

    #[doc(alias = "SW_RST")]
    pub async fn reset_to_defaults(&mut self) -> Result<(), Error<SPI::Error>> {
        self.send_cmd(reg::SW_RST).await?;
        // INFO reads back invalid data if it is the first command after SW_RST.
        self.send_cmd(reg::NO_OP).await
    }

    pub async fn verify_device(&mut self) -> Result<DeviceInfo, Error<SPI::Error>> {
        let word = self.read_reg(reg::INFO).await?;
        DeviceInfo::new(word).ok_or(Error::WrongDevice(word))
    }

    async fn wait_for_pll_lock(
        &mut self,
        delay: &mut impl DelayNs,
    ) -> Result<(), Error<SPI::Error>> {
        for _ in 0..MAX_PLL_POLLS {
            delay.delay_ms(PLL_POLL_INTERVAL_MS).await;
            let status = self.read_status().await?;
            if !status.is_pll_unlocked() {
                return Ok(());
            }
        }
        Err(Error::PllTimeout)
    }

    async fn read_status(&mut self) -> Result<DeviceStatus, Error<SPI::Error>> {
        let status_word = self.read_reg(reg::STATUS).await?;
        Ok(DeviceStatus::new(status_word))
    }

    #[doc(alias = "SYNCH")]
    pub async fn restart_ecg(&mut self) -> Result<(), Error<SPI::Error>> {
        self.send_cmd(reg::SYNCH).await
    }

    #[doc(alias = "EN_ECG")]
    pub async fn start(&mut self, delay: &mut impl DelayNs) -> Result<(), Error<SPI::Error>> {
        let words = self.config.encode();
        self.write_reg(reg::CNFG_GEN, words.cnfg_gen).await?;
        // In case EN_RTOR was dropped while EN_ECG was off; p. 40 doesn't say
        // whether it is, so this is unverified.
        self.write_reg(reg::CNFG_RTOR1, words.cnfg_rtor1).await?;
        self.wait_for_pll_lock(delay).await?;
        self.restart_ecg().await
    }

    #[doc(alias = "EN_ECG")]
    pub async fn stop(&mut self) -> Result<(), Error<SPI::Error>> {
        let ecg_off_word = self.config.encode().cnfg_gen & !reg::cnfg_gen::EN_ECG.place(ENABLED);
        self.write_reg(reg::CNFG_GEN, ecg_off_word).await
    }

    #[doc(alias = "FIFO_RST")]
    pub async fn clear_fifo(&mut self) -> Result<(), Error<SPI::Error>> {
        self.send_cmd(reg::FIFO_RST).await
    }

    async fn send_cmd(&mut self, addr: u8) -> Result<(), Error<SPI::Error>> {
        const EXEC_DATA: u32 = 0;
        self.write_reg(addr, EXEC_DATA).await
    }

    async fn read_reg(&mut self, addr: u8) -> Result<u32, Error<SPI::Error>> {
        const DATA_WORD_LEN: usize = 3;
        let mut data: [u8; DATA_WORD_LEN] = [0; DATA_WORD_LEN];
        self.spi
            .transaction(&mut [
                Operation::Write(&[read_cmd_word(addr)]),
                Operation::Read(&mut data),
            ])
            .await?;
        let [d0, d1, d2] = data;
        Ok(u32::from_be_bytes([0, d0, d1, d2]))
    }

    async fn write_reg(&mut self, addr: u8, data: u32) -> Result<(), Error<SPI::Error>> {
        let [_, d0, d1, d2] = u32::to_be_bytes(data);
        self.spi.write(&[write_cmd_word(addr), d0, d1, d2]).await?;
        Ok(())
    }

    pub fn release(self) -> SPI {
        self.spi
    }
}

const fn read_cmd_word(addr: u8) -> u8 {
    const READ: u8 = 1;
    (addr << 1) | READ
}

const fn write_cmd_word(addr: u8) -> u8 {
    const WRITE: u8 = 0;
    (addr << 1) | WRITE
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal_mock::eh1::delay::{self, CheckedDelay, NoopDelay};
    use embedded_hal_mock::eh1::spi::{Mock, Transaction};

    const PLL_UNLOCKED: u32 = 0x00_01_00;
    const PLL_LOCKED: u32 = 0x00_00_00;
    // SW_RST, SYNCH and FIFO_RST run only with this data word (pp. 30–31).
    const EXEC_DATA: u32 = 0x00_00_00;

    fn new_device(expectations: &[Transaction<u8>]) -> Max30003<Mock<u8>> {
        Max30003::new(Mock::new(expectations), Config::default())
    }

    fn expected_read(addr: u8, word: u32) -> Vec<Transaction<u8>> {
        let [_, d0, d1, d2] = u32::to_be_bytes(word);
        vec![
            Transaction::transaction_start(),
            Transaction::write(read_cmd_word(addr)),
            Transaction::read_vec(vec![d0, d1, d2]),
            Transaction::transaction_end(),
        ]
    }

    fn expected_write(addr: u8, word: u32) -> Vec<Transaction<u8>> {
        let [_, d0, d1, d2] = u32::to_be_bytes(word);
        vec![
            Transaction::transaction_start(),
            Transaction::write_vec(vec![write_cmd_word(addr), d0, d1, d2]),
            Transaction::transaction_end(),
        ]
    }

    #[test]
    fn init_configures_then_synchs_after_pll_lock_then_enables_interrupts() {
        const EN_INT_WORD: u32 = 0xF0_01_03;
        const EN_INT2_WORD: u32 = 0x00_04_03;
        let words = Config::default().encode();
        let expectations = [
            expected_write(reg::SW_RST, EXEC_DATA),
            expected_write(reg::NO_OP, EXEC_DATA),
            expected_read(reg::INFO, 0x53_12_34),
            expected_write(reg::CNFG_GEN, words.cnfg_gen),
            expected_write(reg::CNFG_EMUX, words.cnfg_emux),
            expected_write(reg::CNFG_ECG, words.cnfg_ecg),
            expected_write(reg::MNGR_INT, words.mngr_int),
            expected_write(reg::CNFG_RTOR1, words.cnfg_rtor1),
            expected_write(reg::CNFG_RTOR2, words.cnfg_rtor2),
            expected_read(reg::STATUS, PLL_UNLOCKED),
            expected_read(reg::STATUS, PLL_LOCKED),
            expected_write(reg::SYNCH, EXEC_DATA),
            expected_write(reg::EN_INT, EN_INT_WORD),
            expected_write(reg::EN_INT2, EN_INT2_WORD),
        ]
        .concat();
        let mut dev = new_device(&expectations);
        let info = embassy_futures::block_on(dev.init(&mut NoopDelay::new())).unwrap();

        assert_eq!(info.revision_id(), 0x3);
        dev.release().done();
    }

    #[test]
    fn verify_device_reads_info_and_returns_revision_id() {
        let mut dev = new_device(&expected_read(reg::INFO, 0x53_12_34));
        let info = embassy_futures::block_on(dev.verify_device()).unwrap();

        assert_eq!(info.revision_id(), 0x3);
        dev.release().done();
    }

    #[test]
    fn verify_device_rejects_other_pattern_with_info_word() {
        const OTHER_INFO_WORD: u32 = 0x12_34_56;
        let mut dev = new_device(&expected_read(reg::INFO, OTHER_INFO_WORD));
        let result = embassy_futures::block_on(dev.verify_device());

        assert!(
            matches!(result, Err(Error::WrongDevice(OTHER_INFO_WORD))),
            "{result:?}"
        );
        dev.release().done();
    }

    #[test]
    fn wait_for_pll_lock_times_out_while_pllint_stays_set() {
        let status_reads =
            vec![expected_read(reg::STATUS, PLL_UNLOCKED); MAX_PLL_POLLS as usize].concat();
        let waits =
            vec![delay::Transaction::delay_ms(PLL_POLL_INTERVAL_MS); MAX_PLL_POLLS as usize];
        let mut dev = new_device(&status_reads);
        let mut delay = CheckedDelay::new(&waits);
        let result = embassy_futures::block_on(dev.wait_for_pll_lock(&mut delay));

        assert!(matches!(result, Err(Error::PllTimeout)), "{result:?}");
        dev.release().done();
        delay.done();
    }

    #[test]
    fn restart_ecg_writes_zero_data_word_to_synch() {
        let mut dev = new_device(&expected_write(reg::SYNCH, EXEC_DATA));

        embassy_futures::block_on(dev.restart_ecg()).unwrap();
        dev.release().done();
    }

    #[test]
    fn start_enables_ecg_and_rtor_then_synchs_after_pll_lock() {
        let words = Config::default().encode();
        let expectations = [
            expected_write(reg::CNFG_GEN, words.cnfg_gen),
            expected_write(reg::CNFG_RTOR1, words.cnfg_rtor1),
            expected_read(reg::STATUS, PLL_UNLOCKED),
            expected_read(reg::STATUS, PLL_LOCKED),
            expected_write(reg::SYNCH, EXEC_DATA),
        ]
        .concat();
        let mut dev = new_device(&expectations);

        embassy_futures::block_on(dev.start(&mut NoopDelay::new())).unwrap();
        dev.release().done();
    }

    #[test]
    fn stop_clears_only_en_ecg_in_cnfg_gen() {
        // EN_ECG[19] (Table 20).
        const EN_ECG_BIT: u32 = 0x08_00_00;
        let words = Config::default().encode();
        let mut dev = new_device(&expected_write(reg::CNFG_GEN, words.cnfg_gen & !EN_ECG_BIT));

        embassy_futures::block_on(dev.stop()).unwrap();
        dev.release().done();
    }

    #[test]
    fn read_reg_sends_read_cmd_word_then_reads_data_word() {
        let expectations = [
            Transaction::transaction_start(),
            Transaction::write(0x1F),
            Transaction::read_vec(vec![0x12, 0x34, 0x56]),
            Transaction::transaction_end(),
        ];
        let mut dev = new_device(&expectations);
        let data = embassy_futures::block_on(dev.read_reg(reg::INFO)).unwrap();

        assert_eq!(data, 0x12_34_56);
        dev.release().done();
    }

    #[test]
    fn write_reg_sends_write_cmd_word_then_data_word() {
        let expectations = [
            Transaction::transaction_start(),
            Transaction::write_vec(vec![0x12, 0xAB, 0xCD, 0xEF]),
            Transaction::transaction_end(),
        ];
        let mut dev = new_device(&expectations);

        embassy_futures::block_on(dev.write_reg(reg::SYNCH, 0xAB_CD_EF)).unwrap();
        dev.release().done();
    }

    #[test]
    fn read_cmd_word_shifts_addr_and_sets_rw_bit() {
        assert_eq!(read_cmd_word(reg::INFO), 0x1F);
    }

    #[test]
    fn write_cmd_word_shifts_addr_and_clears_rw_bit() {
        assert_eq!(write_cmd_word(reg::INFO), 0x1E);
    }
}
