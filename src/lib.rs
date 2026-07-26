pub mod raw_hid;
pub mod via;

extern crate hidapi;

use std::fmt;

use crate::raw_hid::*;
use crate::via::*;

use hidapi::{DeviceInfo, HidApi, HidDevice};

#[derive(Debug)]
pub struct QmkError;

impl fmt::Display for QmkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "QMK Error")
    }
}

impl std::error::Error for QmkError {}

#[derive(Clone, Copy, Debug, PartialEq, clap::ValueEnum)]
pub enum Color {
    /// 0° and 255° => 0
    Red,
    /// Yellow (120°) => 43
    Yellow,
    /// Green (120°) => 85
    Green,
    /// Cyan (180°) => 125
    Cyan,
    /// Blue (240°) => 170
    Blue,
    /// Purple (300°) => 213
    Purple,
    /// Saturation 0
    White,
}

pub const CORNE_VENDOR_ID: u16 = 0x4653;
pub const CORNE_PRODUCT_ID: u16 = 0x0001;
const CORNE_RAW_INTERFACE: i32 = 0x01;

/// Format BCD version
///
/// # Examples
///
/// ```
/// use corne_hid::format_bcd;
///
/// let ver = format_bcd(0x0213);
/// assert_eq!(ver, "2.1.3");
/// ```
pub fn format_bcd(bcd: u16) -> String {
    let bytes = bcd.to_be_bytes();
    let major = bytes[0];
    let minor = (bytes[1] & 0xF0) >> 4;
    let patch = bytes[1] & 0x0F;
    format!("{major}.{minor}.{patch}")
}

const NOT_SET: &str = "NOT SET";

pub fn find_corne_devices(api: &HidApi, list: bool, verbose: bool) -> Vec<DeviceInfo> {
    let mut found = vec![];

    for dev_info in api.device_list() {
        let vid = dev_info.vendor_id();
        let pid = dev_info.product_id();
        let interface = dev_info.interface_number();
        let usage_page = dev_info.usage_page();

        if vid != CORNE_VENDOR_ID || pid != CORNE_PRODUCT_ID || usage_page != RAW_USAGE_PAGE {
            continue;
        }

        if list || verbose {
            println!("{vid:04x}:{pid:04x}");
            let fw_ver = dev_info.release_number();
            println!(
                "  Manufacturer: {:?}",
                dev_info.manufacturer_string().unwrap_or(NOT_SET)
            );
            println!(
                "  Product:      {:?}",
                dev_info.product_string().unwrap_or(NOT_SET)
            );
            println!("  FW Version:   {}", format_bcd(fw_ver));
            println!(
                "  Serial No:    {:?}",
                dev_info.serial_number().unwrap_or(NOT_SET)
            );

            if verbose {
                println!("  VID/PID:      {vid:04x}:{pid:04x}");
                println!("  Interface:    {}", dev_info.interface_number());
                println!("  Path:         {:?}", dev_info.path());
                println!("  Usage Page:   0x{usage_page:04X} (RAW_USAGE_PAGE)");
            }
        }

        if interface != CORNE_RAW_INTERFACE {
            println!(
                "Ignoring Corne interface {interface}; expected RAW HID interface {CORNE_RAW_INTERFACE}"
            );
        } else {
            found.push(dev_info.clone());
        }
    }

    found
}

pub fn save(save: bool, dev: &HidDevice) {
    if !save {
        return;
    }

    save_rgb(dev).unwrap();
}

pub fn color_as_hue(color: Color) -> u8 {
    match color {
        Color::Red => 0,
        Color::Yellow => 43,
        Color::Green => 85,
        Color::Cyan => 125,
        Color::Blue => 170,
        Color::Purple => 213,
        Color::White => 0, // Doesn't matter, only hue needs to be 0
    }
}
