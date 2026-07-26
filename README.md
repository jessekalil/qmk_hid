# Corne HID

Rust-only command-line configurator for the legacy Vial firmware used by the
foostan Corne keyboard.

This project is an independent, hardware-focused fork of
[FrameworkComputer/qmk_hid](https://github.com/FrameworkComputer/qmk_hid). It
keeps the generic RAW HID transport but replaces the Framework-specific paths
with the protocol required by this Corne firmware.

## Supported Hardware

The tested device reports:

| Property | Value |
| --- | --- |
| Manufacturer | `foostan` |
| Product | `Corne` |
| USB VID:PID | `4653:0001` |
| USB serial | `vial:f64c2b3c` |
| RAW HID usage page | `0xFF60` |
| VIA protocol | `0x0009` |
| Vial protocol | `6` |
| Lighting | Legacy QMK RGBLIGHT |
| RGB brightness limit | `120/255`, displayed as 100% |
| Available effects | `0..34` |

The CLI defaults to VID `4653` and PID `0001`, so those flags are normally not
needed.

## Why This Fork Exists

The upstream `qmk_hid` v0.1.11 client did not interoperate with this firmware:

- hidapi writes require a report ID byte plus the 32-byte RAW HID report;
- this firmware uses legacy RGBLIGHT value IDs `0x80` through `0x83`;
- Vial echoes write commands, so those replies must be drained before a get;
- unsupported reads must time out instead of blocking forever;
- the Corne firmware caps brightness at 120 for USB power safety.

This fork implements those details directly and intentionally does not include
the former Python GUI, Framework factory commands, firmware flashing, modern
VIA RGB Matrix channels, or separate backlight controls.

## Build

Requirements:

- Rust 1.92.0, selected by `rust-toolchain.toml`
- `libudev` development files on Linux

Install the Linux dependency with one of:

```sh
# Arch Linux
sudo pacman -S systemd-libs

# Debian or Ubuntu
sudo apt-get install libudev-dev

# Fedora
sudo dnf install systemd-devel
```

Build the locked release:

```sh
cargo build --release --locked
./target/release/corne_hid --version
```

## Linux Permissions

Vial-compatible keyboards communicate through `hidraw`. If your distribution
does not already grant access, create `/etc/udev/rules.d/59-vial.rules`:

```udev
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{serial}=="*vial:f64c2b3c*", MODE="0660", GROUP="users", TAG+="uaccess", TAG+="udev-acl"
```

Reload the rules and reconnect the keyboard:

```sh
sudo udevadm control --reload-rules
sudo udevadm trigger
```

## Usage

List the detected RAW HID interface:

```sh
corne_hid --list
corne_hid --verbose --list
```

Read the current RGB state:

```sh
corne_hid via --rgb-brightness
corne_hid via --rgb-effect
corne_hid via --rgb-effect-speed
corne_hid via --rgb-hue
corne_hid via --rgb-saturation
```

Apply temporary changes:

```sh
corne_hid via --rgb-color green
corne_hid via --rgb-brightness 100
corne_hid via --rgb-effect 2
```

Persist a change in the keyboard EEPROM:

```sh
corne_hid via --rgb-color green --save
corne_hid via --rgb-effect 2 --save
```

Multiple invocations can be saved together at the end:

```sh
corne_hid via --rgb-color purple
corne_hid via --rgb-brightness 50
corne_hid via --rgb-effect 5
corne_hid via --save
```

Available named colors are `red`, `yellow`, `green`, `cyan`, `blue`, `purple`,
and `white`. Hue and saturation can also be set directly from 0 through 255.

## RGB Effects

| Modes | Effect |
| --- | --- |
| `0` | Off |
| `1` | Static color |
| `2..5` | Breathing, slow to fast |
| `6..8` | Rainbow mood, slow to fast |
| `9..14` | Rainbow swirl, three speeds in both directions |
| `15..20` | Snake, three speeds in both directions |
| `21..23` | Knight rider, slow to fast |
| `24` | Christmas red and green |
| `25..34` | Static gradients, five ranges in both directions |

Modes above 34 are not compiled into the tested firmware. The CLI rejects
them instead of relying on the firmware to clamp them to mode 34.

## Diagnostic And Advanced Commands

Read VIA diagnostic values:

```sh
corne_hid via --info
```

Listen to a QMK console endpoint, if the installed firmware exposes one:

```sh
corne_hid qmk --console
```

The following commands can erase configuration or enter the bootloader. They
are firmware-dependent and should only be used with a known recovery path:

```sh
corne_hid via --eeprom-reset
corne_hid via --bootloader
```

## Development

Run the same checks used by CI:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

## Provenance

The tested baseline is tagged `corne-vial-v0.1.11-tested`. Rust dependencies
and the toolchain were updated to the versions used by upstream qmk_hid
v0.1.13, while the Python GUI and Framework-specific functionality were not
imported.

See [LICENSE.md](LICENSE.md) for the original BSD-3-Clause license and
attribution.
