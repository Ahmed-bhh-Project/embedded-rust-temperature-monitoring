<div align="center">

# 🌡️ Embedded Rust Temperature Monitoring

### Bare-Metal Temperature Acquisition System on ATmega328P

[![Language](https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-ATmega328P-blue?style=for-the-badge&logo=arduino)](https://www.microchip.com/en-us/product/atmega328p)
[![Simulation](https://img.shields.io/badge/Simulation-Proteus-green?style=for-the-badge)](https://www.labcenter.com/)
[![License](https://img.shields.io/badge/License-MIT-yellow?style=for-the-badge)](LICENSE)

*A fully interrupt-driven, bare-metal Rust firmware for real-time temperature monitoring using the LM35 sensor and dual 7-segment displays, validated on Proteus simulation.*

---

</div>

## 📽️ Project Presentation

> A complete walkthrough of the project architecture, design choices, and implementation details.

<div align="center">

[![Project Presentation](https://img.shields.io/badge/▶%20Watch%20Presentation-Video-red?style=for-the-badge&logo=youtube)](https://github.com/Ahmed-bhh-Project/embedded-rust-temperature-monitoring/blob/main/Video_presentation.mp4)

> **[⬇️ Download / View Presentation Video](https://github.com/Ahmed-bhh-Project/embedded-rust-temperature-monitoring/blob/main/Video_presentation.mp4)**

</div>

---

## 🎥 Live Demo

> Watch the system running in real-time inside the Proteus simulation environment.

<div align="center">

[![Demo](https://img.shields.io/badge/▶%20Watch%20Demo-Live%20System-brightgreen?style=for-the-badge&logo=youtube)](https://github.com/Ahmed-bhh-Project/embedded-rust-temperature-monitoring/blob/main/Demo.mp4)

> **[⬇️ Download / View Demo Video](https://github.com/Ahmed-bhh-Project/embedded-rust-temperature-monitoring/blob/main/Demo.mp4)**

</div>

---

## 📖 Overview

This project implements a **bare-metal Rust** temperature monitoring system targeting the **ATmega328P** microcontroller (the same MCU found in the Arduino Uno). The system reads analog temperature data from an **LM35 precision sensor** via the on-chip ADC, converts it to a Celsius value, and displays the result on **dual BCD-driven 7-segment displays**.

The entire firmware is written **without any operating system or HAL abstraction layer**, relying exclusively on direct register manipulation, hardware interrupts, and Rust's zero-cost abstractions to guarantee both **memory safety** and **real-time performance**. The full circuit is validated in **Proteus** simulation.

---

## ✨ Key Features

| Feature | Details |
|---|---|
| **Language** | Bare-metal Rust (`#![no_std]`, `#![no_main]`) |
| **Target MCU** | ATmega328P @ 16 MHz |
| **Temperature Sensor** | LM35 — 10 mV/°C, connected to ADC0 (PC0) |
| **Display** | Dual 7-segment via BCD output on PORTB |
| **ADC** | 10-bit, external AREF = 4V, interrupt-driven |
| **Sampling Rate** | Every 100 ms (Timer1 overflow at prescaler 256) |
| **Push Button** | PD2 / INT0 — toggles LED on falling edge |
| **UART** | 9600 baud, RX-only on PD1 with interrupt |
| **Simulation** | Full Proteus schematic (`.pdsprj`) included |

---

## 🏗️ System Architecture

```
                    ┌─────────────────────────────────┐
                    │         ATmega328P               │
                    │                                  │
  LM35 Sensor ─────► ADC0 (PC0)    PORTB (B0-B7) ────► Dual 7-Segment
  (10 mV/°C)        │    │              BCD Output      (Tens | Units)
                    │    ▼                              │
                    │  ADC ISR ──► Temperature Calc     │
                    │    ▲              │               │
                    │    │             ▼               │
  Timer1 OVF ISR ──┘    └─── Start ADC Conversion      │
  (every 100 ms)                                        │
                    │                                  │
  Button (PD2) ─────► INT0 ISR ──► Toggle LED (PD3) ──► LED D1
                    │                                  │
  UART RX (PD1) ────► USART_RX ISR                    │
                    └─────────────────────────────────┘
```

### Interrupt Flow

```
Timer1 Overflow (100 ms)
        │
        ▼
  Trigger ADC Start
        │
        ▼
  ADC Conversion Complete (ADC ISR)
        │
        ├─ Read raw 10-bit value
        ├─ Compute: temp (°C) = (adc_value × 25) >> 6
        └─ Store in global Mutex<RefCell<u8>>
              │
              ▼
        Main Loop reads temperature
              │
              ▼
        Split into tens / units (BCD)
              │
              ▼
        Write to PORTB → 7-Segment Displays
```

---

## 🧮 Temperature Conversion Formula

The LM35 outputs **10 mV per °C**. With AREF = 4 V and 10-bit ADC resolution:

```
ADC Resolution = 4V / 1024 ≈ 3.906 mV/step

Temperature (°C) = ADC_value × (4000 mV / 1024) / 10 mV
                 = ADC_value × 25 / 64
                 = (ADC_value × 25) >> 6   ← integer arithmetic
```

This gives a valid range of **0°C to 99°C**, clamped in firmware.

---

## 📁 Repository Structure

```
embedded-rust-temperature-monitoring/
│
├── main.rs                  # Full bare-metal Rust firmware (222 lines)
├── RUST.pdsprj              # Proteus simulation project file
├── Presentation.pdf         # Detailed project report / documentation
├── Video_presentation.mp4   # Project walkthrough video
└── Demo.mp4                 # Live simulation demo video
```

---

## ⚙️ Hardware Configuration

### GPIO Mapping

| Pin | Direction | Function |
|-----|-----------|----------|
| `PC0` (ADC0) | Input (Analog) | LM35 temperature signal |
| `PB0–PB3` | Output | BCD — Units digit |
| `PB4–PB7` | Output | BCD — Tens digit |
| `PD2` (INT0) | Input + Pull-up | Push button (active low) |
| `PD3` | Output | LED D1 indicator |
| `PD1` (TXD) | — | UART TX (unused) |
| `PD0` (RXD) | Input | UART RX |

### Timer1 Configuration

```
Clock = 16 MHz
Prescaler = 256 → Tick period = 16 µs
Timer preload = 59286

Overflow period = (65535 − 59286 + 1) × 16 µs ≈ 100 ms
```

### ADC Configuration

```
Reference    : External AREF = 4 V
Resolution   : 10-bit (0–1023)
Prescaler    : 128 → ADC clock = 125 kHz
Channel      : ADC0 (PC0)
Trigger      : Software (ADSC set in Timer1 ISR)
```

---

## 🔧 Build & Flash Instructions

### Prerequisites

Install the Rust AVR toolchain:

```bash
# Install rustup if not already installed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add the AVR target
rustup override set nightly
rustup component add rust-src --toolchain nightly

# Install AVR tools
sudo apt install gcc-avr avr-libc avrdude    # Ubuntu/Debian
brew install avr-gcc avr-libc avrdude        # macOS
```

### Project Setup

Create a `Cargo.toml` for the project (bare-metal AVR):

```toml
[package]
name = "rust-temp-monitor"
version = "0.1.0"
edition = "2021"

[dependencies]
avr-device = { version = "0.5", features = ["atmega328p"] }
panic-halt = "0.2"

[profile.release]
opt-level = "s"   # Optimize for size
lto = true
```

Add a `.cargo/config.toml`:

```toml
[build]
target = "avr-atmega328p"

[target.avr-atmega328p]
linker = "avr-gcc"
```

### Build

```bash
cargo build --release
```

### Flash to Hardware

```bash
avrdude -p m328p -c arduino -P /dev/ttyUSB0 -b 115200 \
        -U flash:w:target/avr-atmega328p/release/rust-temp-monitor.elf
```

### Simulate (Proteus)

Open `RUST.pdsprj` in **Proteus Design Suite 8+** and press **Play** to run the simulation.

---

## 🧠 Implementation Highlights

### `#![no_std]` Bare-Metal Rust

The firmware runs **without the Rust standard library**, using only `core` — a requirement for microcontroller targets with no operating system and extremely limited RAM/Flash.

### Interrupt-Safe Global State

Shared mutable state between the main loop and ISRs is handled safely using Rust's `Mutex<RefCell<T>>` pattern from `avr-device`, eliminating data races at compile time:

```rust
static TEMPERATURE: Mutex<RefCell<u8>> = Mutex::new(RefCell::new(0));

// Safe access inside ISR
interrupt::free(|cs| {
    TEMPERATURE.borrow(cs).replace(temp);
});
```

### BCD Display Driver

The dual 7-segment display is driven directly from PORTB using **Binary-Coded Decimal (BCD)**:

```rust
let dizaines = (temp / 10) & 0x0F;   // High nibble → tens
let unites   = (temp % 10) & 0x0F;   // Low nibble  → units
let portb_value = (dizaines << 4) | unites;
dp.PORTB.portb.write(|w| unsafe { w.bits(portb_value) });
```

---

## 📚 References

- [avr-device crate](https://github.com/Rahix/avr-device) — PAC (Peripheral Access Crate) for AVR
- [ATmega328P Datasheet](https://ww1.microchip.com/downloads/en/DeviceDoc/Atmel-7810-Automotive-Microcontrollers-ATmega328P_Datasheet.pdf) — Microchip
- [LM35 Datasheet](https://www.ti.com/lit/ds/symlink/lm35.pdf) — Texas Instruments
- [The Embedded Rust Book](https://docs.rust-embedded.org/book/) — Official guide
- [avr-hal](https://github.com/Rahix/avr-hal) — Higher-level AVR abstractions for reference

---

## 📄 Documentation

A full technical report covering the system design, circuit schematic, firmware architecture, and test results is available:

📘 **[View Full Report (PDF)](https://github.com/Ahmed-bhh-Project/embedded-rust-temperature-monitoring/blob/main/Presentation.pdf)**

---

<div align="center">

Made with 🦀 Rust · Validated on Proteus · ATmega328P

*© 2025 Ahmed-bhh-Project — All rights reserved*

</div>
