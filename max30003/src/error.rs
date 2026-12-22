#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error<E> {
    Spi(E),
    WrongDevice,
    
}

impl<E> From<E> for Error<E> {
    fn from(err: E) -> Self {
        Self::Spi(err)
    }
}
