use byteorder::{LittleEndian, ReadBytesExt};
use hidapi::{HidApi, HidDevice};
use std::io::{self, Cursor};
use std::net::UdpSocket;
use std::time::{Duration, Instant};
use velopack::*;

const LISTEN_ADDR: &str = "0.0.0.0:5300";
const LED_THRESHOLDS: [f32; 5] = [0.55, 0.68, 0.78, 0.87, 0.94];
const SHIFT_FLASH_FRACTION: f32 = 0.97;
const SHIFT_FLASH_HZ: f32 = 12.0;
const TELEMETRY_TIMEOUT: Duration = Duration::from_secs(2);
const LOGITECH_VID: u16 = 0x046D;

const WHEEL_PIDS: [u16; 6] = [0xC24F, 0xC260, 0xC261, 0xC262, 0xC266, 0xC267];
const CANDIDATE_SIZES: [usize; 8] = [8, 9, 16, 17, 32, 33, 64, 65];

struct LogiWheel {
    device: HidDevice,
    size: usize,
    use_feature: bool,
    name: &'static str,
}

fn wheel_name(pid: u16) -> &'static str {
    match pid {
        0xC24F => "G29 (PS/PC)",
        0xC260 => "G29 (alt)",
        0xC261 => "G920 (Xbox/PC)",
        0xC262 => "G920 (alt)",
        0xC266 => "G923 (PS)",
        0xC267 => "G923 (Xbox/PC)",
        _ => "Unknown",
    }
}

fn create_payload(mask: u8, size: usize) -> Vec<u8> {
    let mut buffer = vec![0u8; size];
    buffer[0] = 0x00;
    buffer[1] = 0xF8;
    buffer[2] = 0x12;
    buffer[3] = mask & 0x1F;
    buffer[7] = 0x01;
    return buffer;
}

fn try_write(device: &HidDevice) -> Option<(usize, bool)> {
    for &use_feature in &[false, true] {
        for &size in &CANDIDATE_SIZES {
            let payload = create_payload(0, size);

            let ok = if use_feature {
                device.send_feature_report(&payload).is_ok()
            } else {
                device.write(&payload).is_ok()
            };

            if ok {
                return Some((size, use_feature));
            }
        }
    }

    return None;
}

fn find_wheel(api: &HidApi) -> Option<LogiWheel> {
    for &pid in &WHEEL_PIDS {
        for dev in api.device_list() {
            if dev.vendor_id() != LOGITECH_VID || dev.product_id() != pid {
                continue;
            }

            let Ok(device) = dev.open_device(api) else {
                continue;
            };

            if let Some((size, use_feature)) = try_write(&device) {
                return Some(LogiWheel {
                    device,
                    size,
                    use_feature,
                    name: wheel_name(pid),
                });
            }
        }
    }
    return None;
}

fn rpm_to_mask(current: f32, idle: f32, maximum: f32, start_time: Instant) -> u8 {
    if maximum <= idle {
        return 0;
    }
    let mut frac = (current - idle) / (maximum - idle);
    frac = frac.clamp(0.0, 1.0);

    if frac >= SHIFT_FLASH_FRACTION {
        let elapsed = start_time.elapsed().as_secs_f32();
        let phase = ((elapsed * SHIFT_FLASH_HZ * 2.0) as i32) & 1;
        return if phase == 1 { 0b11111 } else { 0 };
    }

    let mut mask = 0u8;

    for (i, &threshold) in LED_THRESHOLDS.iter().enumerate() {
        if frac >= threshold {
            mask |= 1 << i;
        }
    }
    return mask;
}

fn wait_for_exit() {
    println!("\nPress Enter to exit...");
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    VelopackApp::build().run();

    let api = match HidApi::new() {
        Ok(api) => api,
        Err(err) => {
            eprintln!("\nError initializing HID API: {}", err);
            println!(
                "Please check your device drivers, connect your steering wheel, and restart the app."
            );
            wait_for_exit();
            return Ok(());
        }
    };

    let wheel = match find_wheel(&api) {
        Some(wheel) => wheel,
        None => {
            eprintln!("\nError: Steering wheel was not found or is disconnected.");
            println!("Connect your steering wheel and restart the app.");
            wait_for_exit();
            return Ok(());
        }
    };

    println!("Connected to {} wheel", wheel.name);

    let socket = UdpSocket::bind(LISTEN_ADDR)?;
    socket.set_nonblocking(true)?;

    let mut last_mask = 255u8;
    let mut last_packet_at = Instant::now() - TELEMETRY_TIMEOUT;
    let mut is_race_on = 0i32;

    let (mut current_rpm, mut idle_rpm, mut max_rpm) = (0.0f32, 0.0f32, 0.0f32);

    let start_time = Instant::now();
    let update_interval = Duration::from_secs_f32(1.0 / 60.0);
    let mut next_update = Instant::now();

    let mut buffer = [0u8; 2048];

    loop {
        let now = Instant::now();

        while let Ok((amt, _)) = socket.recv_from(&mut buffer) {
            if amt >= 20 {
                let mut rdr = Cursor::new(&buffer[..amt]);

                is_race_on = rdr.read_i32::<LittleEndian>()?;

                rdr.set_position(8);

                max_rpm = rdr.read_f32::<LittleEndian>()?;
                idle_rpm = rdr.read_f32::<LittleEndian>()?;
                current_rpm = rdr.read_f32::<LittleEndian>()?;

                last_packet_at = now;
            }
        }

        if now >= next_update {
            let stale = now.duration_since(last_packet_at) > TELEMETRY_TIMEOUT;
            let mask = if stale || is_race_on <= 0 {
                0
            } else {
                rpm_to_mask(current_rpm, idle_rpm, max_rpm, start_time)
            };

            if mask != last_mask {
                let payload = create_payload(mask, wheel.size);

                let is_err = if wheel.use_feature {
                    wheel.device.send_feature_report(&payload).is_err()
                } else {
                    wheel.device.write(&payload).is_err()
                };

                if is_err {
                    eprintln!("\nError: Steering wheel was disconnected.");
                    println!("Connect your steering wheel and restart the app.");
                    wait_for_exit();
                    return Ok(());
                }

                last_mask = mask;
            }

            next_update += update_interval;
        }

        std::thread::sleep(Duration::from_millis(1));
    }
}
