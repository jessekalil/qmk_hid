use clap::{Parser, Subcommand};

extern crate hidapi;

use hidapi::{DeviceInfo, HidApi};

use corne_hid::raw_hid::*;
use corne_hid::via::*;
use corne_hid::*;

const CORNE_RGBLIGHT_LIMIT_VAL: f32 = 120.0;

#[derive(Subcommand, Debug)]
enum Commands {
    Via(ViaSubcommand),
    Qmk(QmkSubcommand),
}

/// QMK
#[derive(Parser, Debug)]
#[command(arg_required_else_help = true)]
struct QmkSubcommand {
    /// Listen to the console. Better to use `qmk console` (https://github.com/qmk/qmk_cli)
    #[arg(short, long)]
    console: bool,
}

/// Via
#[derive(Parser, Debug)]
#[command(arg_required_else_help = true)]
struct ViaSubcommand {
    /// Get VIA protocol and config information (most likely NOT what you're looking for)
    #[arg(long)]
    info: bool,

    /// Set RGB brightness percentage or get, if no value provided
    #[arg(long, value_parser = clap::value_parser!(u8).range(0..=100))]
    rgb_brightness: Option<Option<u8>>,

    /// Set RGB effect (0-34) or get, if no value provided
    #[arg(long, value_parser = clap::value_parser!(u8).range(0..=34))]
    rgb_effect: Option<Option<u8>>,

    /// Set RGB effect speed or get, if no value provided (0-3)
    #[arg(long, value_parser = clap::value_parser!(u8).range(0..=3))]
    rgb_effect_speed: Option<Option<u8>>,

    /// Set RGB hue or get, if no value provided. (0-255)
    #[arg(long)]
    rgb_hue: Option<Option<u8>>,

    /// Set RGB color
    #[arg(long)]
    #[clap(value_enum)]
    rgb_color: Option<Color>,

    /// Set RGB saturation or get, if no value provided. (0-255)
    #[arg(long)]
    rgb_saturation: Option<Option<u8>>,

    /// Save RGB values, otherwise they won't persist through keyboard reboot. Can be used
    /// by itself or together with other argument.
    #[arg(long)]
    save: bool,

    /// Reset the EEPROM contents (Not supported by all firmware)
    #[arg(long)]
    eeprom_reset: bool,

    /// Jump to the bootloader (Not supported by all firmware)
    #[arg(long)]
    bootloader: bool,
}

/// RAW HID and legacy Vial RGBLIGHT command line for the foostan Corne
#[derive(Parser, Debug)]
#[command(version, arg_required_else_help = true)]
struct ClapCli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// List connected HID devices
    #[arg(short, long)]
    list: bool,

    /// Verbose outputs to the console
    #[arg(short, long)]
    verbose: bool,

    /// VID (Vendor ID) in hex digits
    #[arg(long, default_value = "4653")]
    vid: String,

    /// PID (Product ID) in hex digits
    #[arg(long, default_value = "0001")]
    pid: String,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args = ClapCli::parse_from(args);

    match HidApi::new() {
        Ok(api) => {
            let found = find_devices(
                &api,
                args.list,
                args.verbose,
                Some(&args.vid),
                Some(&args.pid),
            );

            let dev_infos = match args.command {
                Some(Commands::Qmk(_)) => found.console_usages,
                Some(_) => found.raw_usages,
                None => return,
            };

            if dev_infos.is_empty() {
                println!("No device found");
            } else if dev_infos.len() == 1 {
                use_device(&args, &api, dev_infos.first().unwrap());
            } else {
                println!("More than 1 device found. Select a specific device with --vid and --pid");
            }
        }
        Err(e) => {
            eprintln!("Error: {e}");
        }
    };
}

fn use_device(args: &ClapCli, api: &HidApi, dev_info: &DeviceInfo) {
    let vid = dev_info.vendor_id();
    let pid = dev_info.product_id();
    let interface = dev_info.interface_number();

    if args.verbose {
        println!("Connecting to {vid:04X}:{pid:04X} Interface: {interface}");
    }

    let device = dev_info.open_device(api).unwrap();

    match &args.command {
        Some(Commands::Qmk(args)) => {
            if args.console {
                qmk_console(&device);
            }
        }
        Some(Commands::Via(args)) => {
            if args.eeprom_reset {
                eeprom_reset(&device).unwrap();
            } else if args.bootloader {
                bootloader_jump(&device).unwrap();
            } else if args.info {
                let prot_ver = get_protocol_ver(&device).unwrap();
                let uptime = get_keyboard_value(&device, ViaKeyboardValueId::Uptime).unwrap();
                let layout_opts =
                    get_keyboard_value(&device, ViaKeyboardValueId::LayoutOptions).unwrap();
                let matrix_state =
                    get_keyboard_value(&device, ViaKeyboardValueId::SwitchMatrixState).unwrap();
                let fw_ver =
                    get_keyboard_value(&device, ViaKeyboardValueId::FirmwareVersion).unwrap();

                println!("Uptime:               {:?}s", uptime / 1000);
                println!("VIA Protocol Version: 0x{prot_ver:04X}");
                println!("Layout Options:       0x{layout_opts:08X}");
                println!("Switch Matrix State:  0x{matrix_state:08X}"); // TODO: Decode
                println!("VIA FWVER:            0x{fw_ver:08X}");
            } else if let Some(arg_brightness) = args.rgb_brightness {
                if let Some(percentage) = arg_brightness {
                    let brightness = (CORNE_RGBLIGHT_LIMIT_VAL * percentage as f32) / 100.0;
                    set_rgb_u8(
                        &device,
                        ViaRgbLightValue::Brightness as u8,
                        brightness.round() as u8,
                    )
                    .unwrap();
                }
                let brightness = get_rgb_u8(&device, ViaRgbLightValue::Brightness as u8).unwrap();
                let percentage = (100.0 * brightness as f32) / CORNE_RGBLIGHT_LIMIT_VAL;
                println!("Brightness: {}%", percentage.round());
                save(args.save, &device);
            } else if let Some(arg_effect) = args.rgb_effect {
                if let Some(effect) = arg_effect {
                    set_rgb_u8(&device, ViaRgbLightValue::Effect as u8, effect).unwrap();
                }
                let effect = get_rgb_u8(&device, ViaRgbLightValue::Effect as u8).unwrap();
                println!("Effect: {effect}");
                save(args.save, &device);
            } else if let Some(arg_speed) = args.rgb_effect_speed {
                if let Some(speed) = arg_speed {
                    set_rgb_u8(&device, ViaRgbLightValue::EffectSpeed as u8, speed).unwrap();
                }
                let speed = get_rgb_u8(&device, ViaRgbLightValue::EffectSpeed as u8).unwrap();
                println!("Effect Speed: {speed}");
                save(args.save, &device);
            } else if let Some(arg_saturation) = &args.rgb_saturation {
                if let Some(saturation) = arg_saturation {
                    set_rgb_color(&device, None, Some(*saturation)).unwrap();
                }
                let (hue, saturation) = get_rgb_color(&device).unwrap();
                println!("Color Hue:        {hue}");
                println!("Color Saturation: {saturation}");
                save(args.save, &device);
            } else if let Some(arg_hue) = &args.rgb_hue {
                if let Some(hue) = arg_hue {
                    set_rgb_color(&device, Some(*hue), None).unwrap();
                }
                let (hue, saturation) = get_rgb_color(&device).unwrap();
                println!("Color Hue:        {hue}");
                println!("Color Saturation: {saturation}");
                save(args.save, &device);
            } else if let Some(color) = &args.rgb_color {
                if let Color::White = color {
                    set_rgb_color(&device, None, Some(0)).unwrap();
                } else {
                    set_rgb_color(&device, Some(color_as_hue(*color)), Some(255)).unwrap();
                }
                let (hue, saturation) = get_rgb_color(&device).unwrap();
                println!("Color Hue:        {hue}");
                println!("Color Saturation: {saturation}");
                save(args.save, &device);
            } else if args.save {
                save(args.save, &device);
            } else {
                println!("No command specified.");
            }
        }
        _ => {}
    }
}
