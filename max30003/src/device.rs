use crate::Error;
use crate::reg;
use embedded_hal_async::spi::{Operation, SpiDevice};

const DATA_WORD_LEN: usize = 3;

const fn read_cmd_word(addr: u8) -> u8 {
    const READ: u8 = 1;
    (addr << 1) | READ
}

const fn write_cmd_word(addr: u8) -> u8 {
    const WRITE: u8 = 0;
    (addr << 1) | WRITE
}

#[derive(Debug)]
pub struct Max30003<SPI> {
    spi: SPI,
}

impl<SPI: SpiDevice> Max30003<SPI> {
    #[must_use]
    pub const fn new(spi: SPI) -> Self {
        Self { spi }
    }

    pub fn release(self) -> SPI {
        self.spi
    }

    async fn read_reg(&mut self, addr: u8) -> Result<u32, Error<SPI::Error>> {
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

    async fn write_reg(
        &mut self,
        addr: u8,
        data: [u8; DATA_WORD_LEN],
    ) -> Result<(), Error<SPI::Error>> {
        let [d0, d1, d2] = data;
        self.spi.write(&[write_cmd_word(addr), d0, d1, d2]).await?;
        Ok(())
    }

    async fn send_cmd(&mut self, addr: u8) -> Result<(), Error<SPI::Error>> {
        // Execution occurs only if DIN[23:0] = 0x000000.
        const DATA: [u8; DATA_WORD_LEN] = [0; DATA_WORD_LEN];
        self.write_reg(addr, DATA).await
    }

    #[doc(alias = "SYNCH")]
    pub async fn restart_ecg(&mut self) -> Result<(), Error<SPI::Error>> {
        self.send_cmd(reg::SYNCH).await
    }

    #[doc(alias = "SW_RST")]
    pub async fn reset_to_defaults(&mut self) -> Result<(), Error<SPI::Error>> {
        self.send_cmd(reg::SW_RST).await?;
        // INFO reads back invalid data if it is the first command after SW_RST.
        self.send_cmd(reg::NO_OP).await
    }

    #[doc(alias = "FIFO_RST")]
    pub async fn clear_fifo(&mut self) -> Result<(), Error<SPI::Error>> {
        self.send_cmd(reg::FIFO_RST).await
    }

    pub async fn verify_device(&mut self) -> Result<(), Error<SPI::Error>> {
        let word = self.read_reg(reg::INFO).await?;
        let pattern = reg::info::PATTERN.extract(word);
        if pattern != reg::info::PATTERN_VALUE {
            return Err(Error::WrongDevice(word));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal_mock::eh1::spi::{Mock, Transaction};

    #[test]
    fn read_cmd_word_shifts_addr_and_sets_rw_bit() {
        assert_eq!(read_cmd_word(reg::INFO), 0x1F);
    }

    #[test]
    fn write_cmd_word_shifts_addr_and_clears_rw_bit() {
        assert_eq!(write_cmd_word(reg::INFO), 0x1E);
    }

    #[test]
    fn restart_ecg_writes_zero_data_word_to_synch() {
        let expectations = [
            Transaction::transaction_start(),
            Transaction::write_vec(vec![write_cmd_word(0x09), 0x00, 0x00, 0x00]),
            Transaction::transaction_end(),
        ];
        let spi = Mock::new(&expectations);
        let mut dev = Max30003::new(spi);

        embassy_futures::block_on(dev.restart_ecg()).unwrap();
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
        let mut dev = Max30003::new(Mock::new(&expectations));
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
        let mut dev = Max30003::new(Mock::new(&expectations));

        embassy_futures::block_on(dev.write_reg(reg::SYNCH, [0xAB, 0xCD, 0xEF])).unwrap();
        dev.release().done();
    }

    #[test]
    fn verify_device_accepts_pattern_0101() {
        const CASES: [(&str, [u8; DATA_WORD_LEN]); 2] = [
            ("rest clear", [0x50, 0x00, 0x00]),
            ("rest set", [0x5F, 0xFF, 0xFF]),
        ];
        for (case, reply) in CASES {
            let expectations = [
                Transaction::transaction_start(),
                Transaction::write(0x1F),
                Transaction::read_vec(reply.to_vec()),
                Transaction::transaction_end(),
            ];
            let mut dev = Max30003::new(Mock::new(&expectations));
            let result = embassy_futures::block_on(dev.verify_device());

            assert!(result.is_ok(), "{case}: {result:?}");
            dev.release().done();
        }
    }

    #[test]
    fn verify_device_rejects_other_patterns_with_info_word() {
        const CASES: [(&str, [u8; DATA_WORD_LEN], u32); 4] = [
            ("MISO stuck low", [0x00, 0x00, 0x00], 0x00_00_00),
            ("MISO floating high", [0xFF, 0xFF, 0xFF], 0xFF_FF_FF),
            ("pattern shifted one bit", [0xA0, 0x00, 0x00], 0xA0_00_00),
            ("other chip", [0x12, 0x34, 0x56], 0x12_34_56),
        ];
        for (case, reply, info) in CASES {
            let expectations = [
                Transaction::transaction_start(),
                Transaction::write(0x1F),
                Transaction::read_vec(reply.to_vec()),
                Transaction::transaction_end(),
            ];
            let mut dev = Max30003::new(Mock::new(&expectations));
            let result = embassy_futures::block_on(dev.verify_device());

            assert!(
                matches!(result, Err(Error::WrongDevice(word)) if word == info),
                "{case}: {result:?}"
            );
            dev.release().done();
        }
    }
}
