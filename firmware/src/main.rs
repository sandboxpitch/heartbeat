#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_nrf::config::Config;
use panic_probe as _;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let _peripherals = embassy_nrf::init(Config::default());
    // Nothing to spawn yet.
    let _ = spawner;
}
