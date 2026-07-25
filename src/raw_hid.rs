//! Interact with the raw HID interface of QMK firmware

use hidapi::HidDevice;

use crate::QmkError;

pub const RAW_HID_BUFFER_SIZE: usize = 32;
pub const RAW_HID_HOST_BUFFER_SIZE: usize = RAW_HID_BUFFER_SIZE + 1;
pub const RAW_HID_READ_TIMEOUT_MS: i32 = 1000;

pub const RAW_USAGE_PAGE: u16 = 0xFF60;
pub const CONSOLE_USAGE_PAGE: u16 = 0xFF31;
/// Generic Desktop
pub const G_DESK_USAGE_PAGE: u16 = 0x01;
pub const CONSUMER_USAGE_PAGE: u16 = 0x0C;

pub fn send_message(
    dev: &HidDevice,
    message_id: u8,
    msg: Option<&[u8]>,
    out_len: usize,
) -> Result<Vec<u8>, QmkError> {
    // hidapi includes the report ID byte in writes, in addition to the
    // device's 32-byte report.
    let mut data = vec![0x00; RAW_HID_HOST_BUFFER_SIZE];
    data[0] = 0x00; // NULL report ID
    data[1] = message_id;

    if let Some(msg) = msg {
        assert!(msg.len() < RAW_HID_BUFFER_SIZE);
        let data_msg = &mut data[2..msg.len() + 2];
        data_msg.copy_from_slice(msg);
    }

    //println!("Writing data: {:?}", data);
    let res = dev.write(&data);
    match res {
        Ok(_size) => {
            //println!("Written: {}", size);
        }
        Err(err) => {
            println!("Write err: {err:?}");
            return Err(QmkError);
        }
    };

    // No response expected
    if out_len == 0 {
        return Ok(vec![]);
    }

    let mut buf: Vec<u8> = vec![0x00; RAW_HID_BUFFER_SIZE];
    let res = dev.read_timeout(buf.as_mut_slice(), RAW_HID_READ_TIMEOUT_MS);
    match res {
        Ok(0) => {
            println!("Read timed out after {RAW_HID_READ_TIMEOUT_MS}ms");
            Err(QmkError)
        }
        Ok(size) if size <= out_len => {
            println!(
                "Short HID response: expected at least {}, got {size}",
                out_len + 1
            );
            Err(QmkError)
        }
        Ok(_) => Ok(buf[1..out_len + 1].to_vec()),
        Err(err) => {
            println!("Read err: {err:?}");
            Err(QmkError)
        }
    }
}

// TODO: I actually don't think this is QMK specific
// Same protocol as https://www.pjrc.com/teensy/hid_listen.html
pub fn qmk_console(dev: &HidDevice) {
    loop {
        let mut buf: Vec<u8> = vec![0xFE; RAW_HID_BUFFER_SIZE];
        let res = dev.read(buf.as_mut_slice());
        match res {
            Ok(_size) => {
                let string = String::from_utf8_lossy(&buf);
                print!("{string}");
            }
            Err(err) => {
                println!("Read err: {err:?}");
            }
        }
    }
}
