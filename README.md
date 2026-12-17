# SandboxPitch Heartbeat

State-of-the-art firmware for a football performance tracker (yes, some of
you call it soccer; we've logged the incident), written entirely in Rust.

## Hardware

| Part                    | Role            |
| ----------------------- | --------------- |
| Nordic nRF52840         | Microcontroller |
| ST LSM6DSV16X           | IMU             |
| u-blox MAX-M10S         | GNSS receiver   |
| Analog Devices MAX30003 | ECG front end   |
| Winbond W25N02KV        | External flash  |
| ST LIS2MDL (optional)   | Magnetometer    |

## Default configuration on the nRF52840-DK

### Sensor SPI bus (SPIM1)

| Signal | DK pin | Header |
| ------ | ------ | ------ |
| SCK    | P1.15  | D13    |
| MOSI   | P1.13  | D11    |
| MISO   | P1.14  | D12    |

### LSM6DSV16X

| Signal | DK pin | Header |
| ------ | ------ | ------ |
| CS     | P1.11  | D9     |
| INT1   | P1.10  | D8     |
| INT2   | P1.08  | D7     |
| VDD    | VDD    |        |
| GND    | GND    |        |

### MAX30003

| Signal | DK pin | Header |
| ------ | ------ | ------ |
| CS     | P1.12  | D10    |
| INTB   | P1.07  | D6     |
| INT2B  | P1.06  | D5     |
| GND    | GND    |        |

### MAX-M10S (UARTE1)

| Signal               | DK pin | Header |
| -------------------- | ------ | ------ |
| TX (nRF) → RX (GNSS) | P1.02  | D1     |
| RX (nRF) ← TX (GNSS) | P1.01  | D0     |
| PPS                  | P1.04  | D3     |
| RST                  | P1.05  | D4     |
| 3V3                  | VDD    |        |
| GND                  | GND    |        |

### W25N02KV (SPIM2)

| Signal | DK pin | Header |
| ------ | ------ | ------ |
| SCK    | P0.28  | A2     |
| MOSI   | P0.29  | A3     |
| MISO   | P0.30  | A4     |
| CS     | P0.31  | A5     |

## Recommended breakouts

| Board                                                                                                                                       | For  |
| ------------------------------------------------------------------------------------------------------------------------------------------- | ---- |
| [SparkFun GNSS Receiver Breakout - MAX-M10S (Qwiic)](https://www.sparkfun.com/sparkfun-gnss-receiver-breakout-max-m10s-qwiic.html)          | GNSS |
| [ProtoCentral MAX30003 Single-lead ECG Breakout](https://protocentral.com/product/protocentral-max30003-single-lead-ecg-breakout-board-v2/) | ECG  |
| [SparkFun 6DoF IMU Breakout - LSM6DSV16X (Qwiic)](https://www.sparkfun.com/sparkfun-6dof-imu-breakout-lsm6dsv16x-qwiic.html)                | IMU  |

## Commands

### Setup

```sh
cargo install probe-rs-tools flip-link cargo-deny --locked
```

### Libraries (from the repository root)

| Command                                                                | What it does                                    |
| ---------------------------------------------------------------------- | ----------------------------------------------- |
| `cargo test --workspace`                                               | Run all tests on your PC                        |
| `cargo test -p max30003`                                               | Test one driver                                 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Lint                                            |
| `cargo fmt --all`                                                      | Format                                          |
| `cargo doc --workspace --no-deps --open`                               | Build and open the API docs                     |
| `cargo deny check`                                                     | Check licences, sources and security advisories |

### Firmware (from `firmware/`)

| Command                                                 | What it does                        |
| ------------------------------------------------------- | ----------------------------------- |
| `cargo run --release`                                   | Build, flash the DK and stream logs |
| `cargo test -p hil-tests`                               | Run hardware tests on the DK        |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lint                                |
| `cargo build --release`                                 | Build without flashing              |
