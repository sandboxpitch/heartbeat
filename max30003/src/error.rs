#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error<E> {
    Spi(E),
    WrongDevice(u32),
    /// Usually means no 32.768 kHz clock on FCLK.
    PllTimeout,
}

impl<E> From<E> for Error<E> {
    fn from(err: E) -> Self {
        Self::Spi(err)
    }
}
