# parimana

**parimana** (often spelled _parimāṇa_ in Sanskrit and Hindi) literally means measurement, quantity, amount, or dimension.

**parimana** is short for "unit converter".

This is a simple unit converter for the terminal, built with Rust. It converts temperature and length units, and keeps a history of every successful conversion.

## Requirements

- Rust (edition 2024, so Rust 1.85 or newer)

## Setup

```bash
git clone <repo-url>
cd parimana
cargo build --release
```

The binary is built at `./target/release/parimana`.

## Install

To run `parimana` from any directory, install it into Cargo's bin folder (`~/.cargo/bin`):

```bash
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH`, then check the install:

```bash
parimana --version
```

To remove it:

```bash
cargo uninstall parimana
```

## Usage

```bash
cargo run -- <command>
```

| Command                                              | Description               |
| ---------------------------------------------------- | ------------------------- |
| `convert --from <unit> --to <unit> --value <number>` | Convert a value           |
| `list`                                               | Show all supported units  |
| `history`                                            | Show previous conversions |

Supported units:

| Category             | Units                             |
| -------------------- | --------------------------------- |
| `suhu` (temperature) | `celsius`, `fahrenheit`, `kelvin` |
| `panjang` (length)   | `cm`, `inch`, `km`, `miles`       |

Unit names are case-insensitive (`Celsius` works too). Negative values are allowed (`--value -40`).

## Example

```bash
$ cargo run -- convert --from celsius --to fahrenheit --value 100
100.0 °C = 212.0 °F

$ cargo run -- convert --from kelvin --to celsius --value 273.15
273.15 K = 0.0 °C

$ cargo run -- convert --from cm --to km --value 16000
16000.0 cm = 0.16 km

$ cargo run -- convert --from cm --to inch --value 100
100.0 cm = 39.3701 inch

$ cargo run -- list
Satuan yang didukung:
1. [suhu] celsius
2. [suhu] fahrenheit
3. [suhu] kelvin
4. [panjang] cm
5. [panjang] inch
6. [panjang] km
7. [panjang] miles

$ cargo run -- history
Riwayat Konversi:
1. 100.0 °C = 212.0 °F
2. 273.15 K = 0.0 °C
3. 16000.0 cm = 0.16 km
4. 100.0 cm = 39.3701 inch
```

Use the compiled binary directly (no `cargo run --`):

```bash
./target/release/parimana list
```

Or, after `cargo install --path .`:

```bash
parimana list
```

## Data format

Every successful conversion is appended to `conversion.json`:

```json
{
  "conversions": [
    { "value": 100.0, "from": "celsius", "to": "fahrenheit", "result": 212.0 }
  ]
}
```

## Testing

```bash
cargo test
```

## Notes

- An unknown unit returns `Error: [ERROR] Satuan asal 'kelvi' tidak dikenali.` (or `Satuan tujuan` for `--to`).
- Converting between categories returns `Error: [ERROR] Tidak dapat mengonversi satuan yang berbeda kategori: [panjang] cm → [suhu] celsius`.
- Failed conversions are not saved to the history.
- `conversion.json` is created in the directory you run the command from, so the installed `parimana` keeps a separate history per directory.
- If `conversion.json` is corrupted, `parimana` shows an error instead of overwriting it. Fix or delete the file to continue.
