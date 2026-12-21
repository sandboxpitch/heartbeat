# SandboxPitch Heartbeat

State-of-the-art firmware for a football performance tracker (yes, some call it
soccer), written entirely in Rust.

## Hardware

| Part                                                                                                        | Role            | Recommended breakout                                                                                         |
| ----------------------------------------------------------------------------------------------------------- | --------------- | ------------------------------------------------------------------------------------------------------------ |
| [Nordic nRF52840](https://docs.nordicsemi.com/bundle/ps_nrf52840/page/keyfeatures_html5.html)               | Microcontroller |                                                                                                              |
| [ST LSM6DSV16X](https://www.st.com/resource/en/datasheet/lsm6dsv16x.pdf)                                    | IMU             | [SparkFun Qwiic](https://www.sparkfun.com/sparkfun-6dof-imu-breakout-lsm6dsv16x-qwiic.html)                  |
| [u-blox MAX-M10S](https://content.u-blox.com/sites/default/files/MAX-M10S_DataSheet_UBX-20035208.pdf)       | GNSS receiver   | [SparkFun Qwiic](https://www.sparkfun.com/sparkfun-gnss-receiver-breakout-max-m10s-qwiic.html)               |
| [Analog Devices MAX30003](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX30003.pdf) | ECG front end   | [ProtoCentral v2](https://protocentral.com/product/protocentral-max30003-single-lead-ecg-breakout-board-v2/) |
| [Winbond W25N02KV](https://www.winbond.com/resource-files/W25N02KVxxIRU_Datasheet_20210625_G.pdf)           | External flash  |                                                                                                              |
| [ST LIS2MDL](https://www.st.com/resource/en/datasheet/lis2mdl.pdf) (optional)                               | Magnetometer    |                                                                                                              |

## Default configuration on the nRF52840-DK

All parts take power and ground from the DK's VDD and GND.

| Part       | Bus    | Signal       | DK pin | Header |
| ---------- | ------ | ------------ | ------ | ------ |
| Sensor bus | SPIM1  | SCK          | P1.15  | D13    |
|            |        | MOSI         | P1.13  | D11    |
|            |        | MISO         | P1.14  | D12    |
| LSM6DSV16X | SPIM1  | CS           | P1.11  | D9     |
|            |        | INT1         | P1.10  | D8     |
|            |        | INT2         | P1.08  | D7     |
| MAX30003   | SPIM1  | CS           | P1.12  | D10    |
|            |        | INTB         | P1.07  | D6     |
|            |        | INT2B        | P1.06  | D5     |
| MAX-M10S   | UARTE1 | TX → GNSS RX | P1.02  | D1     |
|            |        | RX ← GNSS TX | P1.01  | D0     |
|            |        | PPS          | P1.04  | D3     |
|            |        | RST          | P1.05  | D4     |
| W25N02KV   | SPIM2  | SCK          | P0.28  | A2     |
|            |        | MOSI         | P0.29  | A3     |
|            |        | MISO         | P0.30  | A4     |
|            |        | CS           | P0.31  | A5     |

## Commands

## Libraries

Run these from the repository root.

```sh
# Run all tests on your PC, or only one driver's
cargo test --workspace
cargo test -p max30003

# Lint and format
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all

# Build and open the API docs
cargo doc --workspace --no-deps --open

# Check licences, sources and security advisories
cargo deny check
```

## Firmware

Run these from `firmware/`.

```sh
# Build without flashing
cargo build --release

# Build, flash the DK and stream logs
cargo run --release

# Lint
cargo clippy --workspace --all-targets -- -D warnings
```
