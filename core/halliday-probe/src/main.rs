//! `halliday-probe`: PS VR2 diagnostics.
//!
//! ```text
//! halliday-probe list                       PS VR2 headsets on USB and their link speed
//! halliday-probe info                       firmware and lens calibration
//! halliday-probe stream [-s SECONDS] [-r FILE] [-n NOTE]
//!                                           live status + pose, optionally recorded to FILE
//! halliday-probe replay FILE                statistics of a recording
//! halliday-probe track FILE                 head-tracker prediction error over a recording
//! halliday-probe score [-v SPEC]... [--ahead MS,...] [--per-file] FILE|DIR...
//!                                           the head tracker's scorecard over recordings: error
//!                                           at the time shown and shake, for tracker variants
//! halliday-probe imu FILE                   the headset's IMU samples as CSV (its vibration)
//! halliday-probe synth FILE [-s SECONDS]    write a synthetic recording (looking left and right)
//! halliday-probe game-sim [-s SECONDS]      act as a VR game on Halliday's OpenVR bridge
//! halliday-probe game-host [-s SECONDS] [--eye WxH] [--hz HZ]
//!                                           act as Halliday for a game (a still head, two
//!                                           controllers), to test the runtime without the app
//! halliday-probe game-peek FILE.ppm [--overlay N | --skybox]
//!                                           save the running game's newest frame (or an
//!                                           overlay's picture, its skybox; and list its overlays)
//! ```
//!
//! The headset's interfaces are claimed exclusively: close other PS VR2 apps (GAV, Halliday) first.

use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use halliday_core::psvr2::protocol::{self, SlamRecord, StatusReport};
use halliday_core::psvr2::usb::{self, Headset};
use halliday_core::recording::{self, Stream};
use halliday_core::summary;
use halliday_core::tracking::replay as track_replay;

type Error = Box<dyn std::error::Error>;
type Recorder = Arc<Mutex<recording::Writer<BufWriter<File>>>>;

const USAGE: &str = "usage:
  halliday-probe list
  halliday-probe info
  halliday-probe stream [-s SECONDS] [-r FILE] [-n NOTE]
  halliday-probe camera PREFIX [--mode N] [-n FRAMES]
  halliday-probe blobs FILE.pgm [--threshold N]
  halliday-probe apk AndroidManifest.xml [--xml]
  halliday-probe hands DUMP.txt [--lag MS] [--fit] [--focal PX] [--mount] [--bottom-only] [--leds FILE] [--list]
  halliday-probe replay FILE
  halliday-probe track FILE
  halliday-probe score [-v NAME:KEY=VALUE,...]... [--ahead MS,...] [--per-file] FILE|DIR...
  halliday-probe imu FILE          the headset's IMU samples as CSV
  halliday-probe reset
  halliday-probe fisheye-pairs PREFIX [-n ROUNDS]
  halliday-probe synth FILE [-s SECONDS]
  halliday-probe game-sim [-s SECONDS]
  halliday-probe game-host [-s SECONDS] [--eye WxH] [--hz HZ]
  halliday-probe game-peek FILE.ppm [--overlay N | --skybox]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("list") => list(),
        Some("info") => info(),
        Some("stream") => stream(&args[1..]),
        Some("replay") => match args.get(1) {
            Some(path) => replay(path),
            None => Err("replay needs a FILE".into()),
        },
        Some("fisheye-pairs") => match args.get(1) {
            Some(prefix) => fisheye_pairs(prefix, &args[2..]),
            None => Err("fisheye-pairs needs a PREFIX for the pictures it saves".into()),
        },
        Some("camera") => match args.get(1) {
            Some(prefix) => camera(prefix, &args[2..]),
            None => Err("camera needs a PREFIX for the pictures it saves".into()),
        },
        Some("blobs") => match args.get(1) {
            Some(path) => blobs(path, &args[2..]),
            None => Err("blobs needs a FILE.pgm saved by `camera`".into()),
        },
        Some("apk") => match args.get(1) {
            Some(path) => apk(path, args.iter().any(|a| a == "--xml")),
            None => Err("apk needs the AndroidManifest.xml taken out of an APK".into()),
        },
        Some("hands-pair") => match args.get(1) {
            Some(path) => hands_pair(path, &args[2..]),
            None => Err("hands-pair needs a capture".into()),
        },
        Some("hands-place") => match args.get(1) {
            Some(path) => hands_place(path, &args[2..]),
            None => Err("hands-place needs a capture".into()),
        },
        Some("hands") => match args.get(1) {
            Some(path) => hands(path, &args[2..]),
            None => Err("hands needs a file written by Halliday's --camera-dump".into()),
        },
        Some("adapter") => adapter(&args[1..]),
        Some("spot-middles") => match args.get(1) {
            Some(folder) => spot_middles(folder),
            None => Err("spot-middles needs a FOLDER of saved pictures".into()),
        },
        Some("reset") => reset(),
        Some("imu") => match args.get(1) {
            Some(path) => imu(path),
            None => Err("imu needs a FILE".into()),
        },
        Some("axes") => match args.get(1) {
            Some(path) => axes(
                path,
                args.get(2).and_then(|s| s.parse().ok()).unwrap_or(15.0),
            ),
            None => Err("axes needs a FILE".into()),
        },
        Some("track") => match args.get(1) {
            Some(path) => track(path),
            None => Err("track needs a FILE".into()),
        },
        Some("score") => score(&args[1..]),
        Some("synth") => synth(&args[1..]),
        Some("game-sim") => game_sim(&args[1..]),
        Some("game-peek") => game_peek(&args[1..]),
        Some("game-frames") => game_frames(&args[1..]),
        Some("game-host") => game_host(&args[1..]),
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("halliday-probe: {e}");
            ExitCode::FAILURE
        }
    }
}

fn list() -> Result<(), Error> {
    let headsets = usb::find_headsets()?;
    if headsets.is_empty() {
        println!("No PS VR2 headset on USB.");
    }
    for h in headsets {
        let note = match h.speed {
            usb::Speed::Low | usb::Speed::Full => "  <- USB 2 link: the IMU stream will be missing",
            _ => "",
        };
        println!(
            "PS VR2 on bus {} address {}: {:?} speed{note}",
            h.bus, h.address, h.speed
        );
    }
    Ok(())
}

fn info() -> Result<(), Error> {
    let headset = Headset::open()?;
    println!("Link speed: {:?}", headset.speed());
    let fw = headset.firmware_info()?;
    println!(
        "Firmware: {:08x} (recovery {:08x})",
        fw.version, fw.recovery_version
    );
    println!("Build:    {}", fw.commit_hash);
    println!("PCB id:   {}", fw.pcb_id);
    let cal = headset.distortion_calibration()?;
    println!("Distortion calibration (block version {}):", cal.version);
    println!(
        "  left  offset ({:+.6}, {:+.6})  rot (cos {:.6}, sin {:+.6})",
        cal.params[0], cal.params[1], cal.params[4], cal.params[5]
    );
    println!(
        "  right offset ({:+.6}, {:+.6})  rot (cos {:.6}, sin {:+.6})",
        cal.params[2], cal.params[3], cal.params[6], cal.params[7]
    );
    Ok(())
}

#[derive(Default)]
struct Live {
    status: Option<StatusReport>,
    slam: Option<SlamRecord>,
    status_packets: u64,
    imu_samples: u64,
    slam_records: u64,
    error: Option<String>,
}

fn stream(args: &[String]) -> Result<(), Error> {
    let mut seconds: Option<f64> = None;
    let mut record_path: Option<String> = None;
    let mut note: Option<String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "-s" | "--seconds" => seconds = Some(value()?.parse()?),
            "-r" | "--record" => record_path = Some(value()?),
            "-n" | "--note" => note = Some(value()?),
            other => return Err(format!("unknown option {other}\n{USAGE}").into()),
        }
    }

    let headset = Arc::new(Headset::open()?);
    let start = Instant::now();
    let t_ns = move || start.elapsed().as_nanos() as u64;

    let recorder: Option<Recorder> = match &record_path {
        Some(path) => {
            let unix_ns = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as u64;
            let mut w = recording::Writer::new(BufWriter::new(File::create(path)?), unix_ns)?;
            if let Some(n) = &note {
                w.write(Stream::Note, 0, n.as_bytes())?;
            }
            let fw = headset.get_report(
                protocol::report::GET_FIRMWARE_INFO,
                protocol::FIRMWARE_INFO_SIZE,
            )?;
            w.write(Stream::FirmwareInfo, t_ns(), &fw)?;
            let cal = headset.get_report(
                protocol::report::GET_DISTORTION_CALIBRATION,
                protocol::DISTORTION_BLOCK_SIZE,
            )?;
            w.write(Stream::DistortionCalibration, t_ns(), &cal)?;
            eprintln!("Recording to {path}");
            Some(Arc::new(Mutex::new(w)))
        }
        None => None,
    };

    let live = Arc::new(Mutex::new(Live::default()));
    let running = Arc::new(AtomicBool::new(true));
    let readers = [Stream::Status, Stream::Slam].map(|kind| {
        let (headset, live, running, recorder) = (
            headset.clone(),
            live.clone(),
            running.clone(),
            recorder.clone(),
        );
        thread::spawn(move || read_loop(kind, &headset, &live, &running, recorder.as_ref(), t_ns))
    });

    eprintln!(
        "Streaming{}. Ctrl-C to stop.",
        seconds.map(|s| format!(" for {s} s")).unwrap_or_default()
    );
    let mut last = (0u64, 0u64, Instant::now());
    while seconds.is_none_or(|s| start.elapsed().as_secs_f64() < s) {
        thread::sleep(Duration::from_millis(250));
        let l = live.lock().unwrap();
        if let Some(e) = &l.error {
            eprintln!("\nStream stopped: {e}");
            break;
        }
        let dt = last.2.elapsed().as_secs_f64();
        let imu_hz = (l.imu_samples - last.0) as f64 / dt;
        let slam_hz = (l.slam_records - last.1) as f64 / dt;
        last = (l.imu_samples, l.slam_records, Instant::now());
        let status = l.status.as_ref().map_or("no status yet".into(), |s| {
            format!(
                "worn {} fn {} ipd {}mm dp {}",
                u8::from(s.worn),
                u8::from(s.function_button),
                s.ipd_mm,
                s.dprx_status
            )
        });
        let pose = l.slam.map_or("no pose yet".into(), |s| {
            let p = s.tracking_position();
            let q = s.tracking_orientation();
            format!(
                "pos ({:+.3} {:+.3} {:+.3}) m  quat ({:+.3} {:+.3} {:+.3} {:+.3})",
                p[0], p[1], p[2], q.w, q.x, q.y, q.z
            )
        });
        eprint!("\r{status} | imu {imu_hz:5.0} Hz slam {slam_hz:3.0} Hz | {pose}   ");
    }

    running.store(false, Ordering::Relaxed);
    for r in readers {
        let _ = r.join();
    }
    let l = live.lock().unwrap();
    eprintln!(
        "\n{} status packets, {} IMU samples, {} SLAM records in {:.1} s",
        l.status_packets,
        l.imu_samples,
        l.slam_records,
        start.elapsed().as_secs_f64()
    );
    if let Some(rec) = recorder {
        rec.lock().unwrap().flush()?;
    }
    Ok(())
}

fn read_loop(
    kind: Stream,
    headset: &Headset,
    live: &Mutex<Live>,
    running: &AtomicBool,
    recorder: Option<&Recorder>,
    t_ns: impl Fn() -> u64,
) {
    let mut buf = vec![0u8; protocol::READ_BUFFER_SIZE];
    let timeout = Duration::from_millis(500);
    while running.load(Ordering::Relaxed) {
        let read = match kind {
            Stream::Status => headset.read_status(&mut buf, timeout),
            _ => headset.read_slam(&mut buf, timeout),
        };
        let n = match read {
            Ok(Some(n)) => n,
            Ok(None) => continue,
            Err(e) => {
                live.lock().unwrap().error = Some(e.to_string());
                return;
            }
        };
        let data = &buf[..n];
        if let Some(rec) = recorder {
            if let Err(e) = rec.lock().unwrap().write(kind, t_ns(), data) {
                live.lock().unwrap().error = Some(format!("recording failed: {e}"));
                return;
            }
        }
        let mut l = live.lock().unwrap();
        match kind {
            Stream::Status => {
                if let Ok(s) = StatusReport::parse(data) {
                    l.status_packets += 1;
                    l.imu_samples += s.imu.len() as u64;
                    l.status = Some(s);
                }
            }
            _ => {
                if let Ok(s) = SlamRecord::parse(data) {
                    l.slam_records += 1;
                    l.slam = Some(s);
                }
            }
        }
    }
}

fn replay(path: &str) -> Result<(), Error> {
    let reader = recording::Reader::new(BufReader::new(File::open(path)?))?;
    let s = summary::summarize(reader)?;
    for n in &s.notes {
        println!("Note: {n}");
    }
    if let Some(fw) = &s.firmware {
        println!("Firmware: {:08x}, PCB id {}", fw.version, fw.pcb_id);
    }
    println!("Duration: {:.2} s", s.duration_s);
    println!(
        "Status:   {} packets, {} IMU samples ({:.0} Hz)",
        s.status_packets,
        s.imu_samples,
        s.imu_rate_hz()
    );
    println!(
        "SLAM:     {} records ({:.1} Hz)",
        s.slam_records,
        s.slam_rate_hz()
    );
    println!(
        "Worn:     {:.0}% of status packets, IPD {:?} mm",
        s.worn_fraction * 100.0,
        s.ipd_mm
    );
    if let (Some(a), Some(b)) = (s.first_position, s.last_position) {
        println!(
            "Position: first ({:+.3} {:+.3} {:+.3}) last ({:+.3} {:+.3} {:+.3}) m",
            a[0], a[1], a[2], b[0], b[1], b[2]
        );
    }
    if s.imu_vts_regressions > 0 {
        println!(
            "Warning:  {} IMU timestamps went backwards",
            s.imu_vts_regressions
        );
    }
    for (stream, n) in &s.parse_errors {
        println!("Warning:  {n} {stream} packets failed to parse");
    }
    Ok(())
}

/// Switches the headset's tracking cameras on in `--mode N` (4, the controller-tracking mode, by
/// default), reads `-n` frames (12), says what each is and saves the pictures as
/// `PREFIX-<n>.pgm`, then switches the cameras off. For seeing what the cameras see (the
/// controllers' LEDs, ROADMAP W11 E.2): nothing is kept beyond the files asked for.
fn camera(prefix: &str, args: &[String]) -> Result<(), Error> {
    let mut mode = 4u32;
    let mut frames = 12usize;
    let mut i = 0;
    while i < args.len() {
        match (args[i].as_str(), args.get(i + 1)) {
            ("--mode", Some(v)) => {
                mode = u32::from_str_radix(
                    v.trim_start_matches("0x"),
                    if v.starts_with("0x") { 16 } else { 10 },
                )?
            }
            ("-n", Some(v)) => frames = v.parse()?,
            _ => return Err(USAGE.into()),
        }
        i += 2;
    }
    let headset = usb::Headset::open()?;
    headset.set_camera_mode(mode)?;
    println!("camera mode {mode}: reading {frames} frames");
    let mut buf = vec![0u8; 2 * 1024 * 1024];
    let started = Instant::now();
    let mut got = 0;
    let mut empty = 0;
    let mut result = Ok(());
    while got < frames && started.elapsed() < Duration::from_secs(10) {
        let n = match headset.read_camera(&mut buf, Duration::from_millis(500)) {
            // Empty transfers come while the cameras start: not frames.
            Ok(Some(0)) => {
                empty += 1;
                thread::sleep(Duration::from_millis(1));
                continue;
            }
            Ok(Some(n)) => n,
            Ok(None) => continue,
            Err(e) => {
                result = Err(e.into());
                break;
            }
        };
        got += 1;
        // Known sizes: a 256-byte header, then 8-bit pixels.
        let shape = match n {
            520_448 => Some((512usize, 1016usize)),
            819_456 => Some((1280, 640)),
            409_856 => Some((640, 640)),
            260_352 => Some((256, 1016)),
            80_256 => Some((400, 200)),
            _ => None,
        };
        let header: Vec<String> = buf[..n.min(32)]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let pixels = &buf[n.min(256)..n];
        let brightest = pixels.iter().copied().max().unwrap_or(0);
        let bright = pixels.iter().filter(|&&p| p >= 200).count();
        let mean =
            pixels.iter().map(|&p| u64::from(p)).sum::<u64>() as f64 / pixels.len().max(1) as f64;
        println!(
            "frame {got}: {n} bytes at {:.3} s, {} · mean {mean:.1}, brightest {brightest}, {bright} pixels over 200 · header {}",
            started.elapsed().as_secs_f64(),
            shape.map_or("unknown shape".into(), |(w, h)| format!("{w}×{h}")),
            header.join(" ")
        );
        let path = match shape {
            Some((w, h)) if pixels.len() >= w * h => {
                let path = format!("{prefix}-{got}.pgm");
                let mut file = BufWriter::new(File::create(&path)?);
                write!(file, "P5\n{w} {h}\n255\n")?;
                file.write_all(&pixels[..w * h])?;
                path
            }
            _ => {
                let path = format!("{prefix}-{got}.bin");
                File::create(&path)?.write_all(&buf[..n])?;
                path
            }
        };
        println!("  saved {path}");
    }
    // Always off again: the cameras are not left running.
    headset.set_camera_mode(0)?;
    println!("{got} frames, {empty} empty transfers");
    if got == 0 && result.is_ok() {
        return Err("no camera frame arrived in 10 s".into());
    }
    result
}

/// Pictures of the same still scene in camera mode 1 (the bottom pair rectified, 1280 × 640) and
/// mode 0x10 (the same two cameras' raw fisheye pictures, BC4, 1024 × 2032 decoded), modes taken
/// in turn `-n` times (3 by default): PREFIX-1-N.pgm and PREFIX-16-N.pgm. For fitting the
/// fisheyes' lens model: the same sensors, so one picture is the other turned and undistorted.
/// The headset must not move: each round's pictures can be compared with the first's.
fn fisheye_pairs(prefix: &str, args: &[String]) -> Result<(), Error> {
    use halliday_core::psvr2::camera::{BC4_HEIGHT, BC4_WIDTH, decode_bc4};
    let rounds: usize = match (args.first().map(String::as_str), args.get(1)) {
        (Some("-n"), Some(v)) => v.parse()?,
        (None, _) => 3,
        _ => return Err(USAGE.into()),
    };
    let headset = usb::Headset::open()?;
    let mut buf = vec![0u8; 2 * 1024 * 1024];
    let save = |path: &str, w: usize, h: usize, px: &[u8]| -> Result<(), Error> {
        let mut file = BufWriter::new(File::create(path)?);
        write!(file, "P5\n{w} {h}\n255\n")?;
        file.write_all(&px[..w * h])?;
        Ok(())
    };
    let mut result = Ok(());
    'rounds: for round in 1..=rounds {
        for (mode, size) in [(1u32, 819_456usize), (0x10, 1_040_640)] {
            headset.set_camera_mode(mode)?;
            // Frames of the mode before come first (its size tells them apart), and the first
            // few of the new one while the cameras settle: the fourth of the new size is kept.
            let started = Instant::now();
            let mut seen = 0;
            while seen < 4 {
                if started.elapsed() > Duration::from_secs(10) {
                    result = Err(format!("mode {mode}: no frames in 10 s").into());
                    break 'rounds;
                }
                match headset.read_camera(&mut buf, Duration::from_millis(500)) {
                    Ok(Some(n)) if n == size => seen += 1,
                    Ok(_) => continue,
                    Err(e) => {
                        result = Err(e.into());
                        break 'rounds;
                    }
                }
            }
            let pixels = &buf[256..size];
            let path = format!("{prefix}-{mode}-{round}.pgm");
            if mode == 1 {
                save(&path, 1280, 640, pixels)?;
            } else {
                let px = decode_bc4(pixels, BC4_WIDTH, BC4_HEIGHT).ok_or("short BC4 picture")?;
                save(&path, BC4_WIDTH, BC4_HEIGHT, &px)?;
            }
            let mean = pixels.iter().map(|&p| u64::from(p)).sum::<u64>() / pixels.len() as u64;
            println!("round {round}, mode {mode}: {path} (raw mean {mean})");
        }
    }
    headset.set_camera_mode(0)?;
    result
}

/// The bright spots of a picture saved by `camera`, for each camera in it (a frame holds two:
/// side by side when it is wider than tall, one above the other otherwise).
fn blobs(path: &str, args: &[String]) -> Result<(), Error> {
    use halliday_core::tracking::blobs::{BlobOptions, find};
    let mut options = BlobOptions::default();
    if let [flag, value] = args
        && flag == "--threshold"
    {
        options.threshold = value.parse()?;
    }
    let file = std::fs::read(path)?;
    // "P5\n<width> <height>\n255\n", as `camera` writes it.
    let text = String::from_utf8_lossy(&file[..file.len().min(32)]).into_owned();
    let mut fields = text.split_whitespace();
    let (Some("P5"), Some(w), Some(h)) = (fields.next(), fields.next(), fields.next()) else {
        return Err("not a PGM picture saved by `camera`".into());
    };
    let (width, height): (usize, usize) = (w.parse()?, h.parse()?);
    let pixels = file
        .get(file.len() - width * height..)
        .ok_or("the picture is cut short")?;
    let views = if width > height {
        [
            ("left", (0, 0, width / 2, height)),
            ("right", (width / 2, 0, width, height)),
        ]
    } else {
        [
            ("top", (0, 0, width, height / 2)),
            ("bottom", (0, height / 2, width, height)),
        ]
    };
    for (name, view) in views {
        let found = find(pixels, width, view, options);
        println!(
            "{name}: {} spots at or above {}",
            found.len(),
            options.threshold
        );
        for b in found.iter().take(24) {
            println!(
                "  ({:6.1}, {:6.1})  {:3} px, {}×{}, peak {}, fill {:.2}",
                b.x,
                b.y,
                b.area,
                b.width(),
                b.height(),
                b.peak,
                b.fill()
            );
        }
    }
    Ok(())
}

/// What an Android package says of itself: its binary manifest read (`unzip -p APP.apk
/// AndroidManifest.xml > FILE`), or with `--xml` written out as text.
fn apk(path: &str, xml: bool) -> Result<(), Error> {
    use halliday_core::apk::Manifest;
    let manifest = Manifest::parse(&std::fs::read(path)?)
        .map_err(|e| format!("not a manifest Halliday can read: {e:?}"))?;
    if xml {
        print!("{}", manifest.to_xml());
        return Ok(());
    }
    println!(
        "{} {} (code {}), for Android SDK {} and up",
        manifest.package, manifest.version_name, manifest.version_code, manifest.min_sdk
    );
    for a in &manifest.activities {
        println!(
            "  activity {}{}{}{}",
            a.name,
            if a.launcher {
                " · what a launcher starts"
            } else {
                ""
            },
            if a.vr { " · VR" } else { "" },
            a.native_library
                .as_ref()
                .map_or(String::new(), |lib| format!(" · native: lib{lib}.so"))
        );
    }
    println!("  {} permissions", manifest.permissions.len());
    Ok(())
}

/// The controllers' places through a capture of the bottom cameras' spots (Halliday's
/// `--camera-dump FILE`), with the cameras' built-in numbers; `--fit` fits those numbers to the
/// capture first, `--list` prints every fix.
/// The live two-controller tracker over a capture (the fisheye mode's too): how often each
/// controller is found, how long its losses last, and how that compares with the fixes the
/// app made live (the capture's `fix` lines).
fn hands_pair(path: &str, args: &[String]) -> Result<(), Error> {
    if args.iter().any(|a| a == "--led-table") {
        for (h, hand) in [
            halliday_core::sense::Hand::Left,
            halliday_core::sense::Hand::Right,
        ]
        .into_iter()
        .enumerate()
        {
            for (i, led) in halliday_core::tracking::leds::sense_leds(hand)
                .iter()
                .enumerate()
            {
                println!(
                    "{h} {i} {:.6} {:.6} {:.6} {:.5} {:.5} {:.5}",
                    led.position[0],
                    led.position[1],
                    led.position[2],
                    led.normal[0],
                    led.normal[1],
                    led.normal[2]
                );
            }
        }
        return Ok(());
    }
    use halliday_core::tracking::hands::{PairedHandTracker, at_exposure, parse_dump};
    let text = std::fs::read_to_string(path)?;
    let mut frames = parse_dump(&text);
    let lag: f64 = match args.iter().position(|a| a == "--lag") {
        Some(i) => args.get(i + 1).ok_or("--lag needs milliseconds")?.parse()?,
        None => 0.0,
    };
    if !args.iter().any(|a| a == "--newest") {
        at_exposure(&mut frames, (lag * 1e6) as i64);
    }
    // `--bottom-only`: a four-camera capture replayed without its top cameras' spots, to
    // tell what they add and what they disturb.
    if args.iter().any(|a| a == "--bottom-only") {
        for frame in &mut frames {
            frame.top = [Vec::new(), Vec::new()];
        }
    }
    let fisheyes = text
        .lines()
        .find(|l| l.starts_with("frame "))
        .is_some_and(|l| l.contains(" size 1000 1016 "));
    // The live fixes, by hand and exposure counter; the play window is where poses were given.
    let mut live: [std::collections::BTreeSet<u64>; 2] = Default::default();
    let mut window: Option<(u64, u64)> = None;
    for line in text.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        match t.first().copied() {
            Some("fix") if t.len() > 3 => {
                let h = usize::from(t[1] == "right");
                if let Ok(c) = t[3].parse() {
                    live[h].insert(c);
                }
            }
            Some("pose") if t.len() > 2 => {
                if let Ok(ns) = t[2].parse::<u64>() {
                    window = Some(window.map_or((ns, ns), |(a, b)| (a.min(ns), b.max(ns))));
                }
            }
            _ => {}
        }
    }
    // Camera mode 4's capture: four fisheye pictures of 512 x 508.
    let four = text
        .lines()
        .find(|l| l.starts_with("frame "))
        .is_some_and(|l| l.contains(" size 512 508 "));
    if args.iter().any(|a| a == "--bottom-only") {
        for frame in &mut frames {
            frame.top = [Vec::new(), Vec::new()];
        }
    }
    let all = args.iter().any(|a| a == "--all");
    let mut tracker = PairedHandTracker::new();
    tracker.set_bottom_fisheyes(fisheyes);
    tracker.set_four_fisheyes(four);
    // `--alignment X,Y,Z`: this headset's right camera turned by that much (radians), as a
    // camera profile gives it.
    if let Some(i) = args.iter().position(|a| a == "--alignment") {
        let v: Vec<f64> = args
            .get(i + 1)
            .ok_or("--alignment needs X,Y,Z")?
            .split(',')
            .filter_map(|v| v.parse().ok())
            .collect();
        let [x, y, z] = v[..] else {
            return Err("--alignment needs X,Y,Z".into());
        };
        if !tracker.set_bottom_fisheye_alignment([x, y, z]) {
            return Err("that alignment is beyond what a headset can be off by".into());
        }
    }
    let list = args.iter().any(|a| a == "--list");
    let mut exposures = 0u64;
    let mut found = [0u64; 2];
    let mut both = [0u64; 2];
    let mut live_found = [0u64; 2];
    let mut with_orientation = [0u64; 2];
    let mut last: [Option<u64>; 2] = [None; 2];
    let mut losses: [Vec<f64>; 2] = Default::default();
    let mut leans: [Vec<f64>; 2] = Default::default();
    let mut lean_sum = [[0.0f64; 2]; 2];
    let first = frames.first().map_or(0, |f| f.t_ns);
    // `--why N`: at one unfound exposure in N, what a fit with nothing held back finds.
    let why: Option<u64> = match args.iter().position(|a| a == "--why") {
        Some(i) => Some(args.get(i + 1).ok_or("--why needs a number")?.parse()?),
        None => None,
    };
    // `--sightings FILE`: every fix's LEDs as the cameras saw them, with the controller's
    // rotation and place the fix found (in the bottom pair's frame), for fitting the lenses.
    let mut sightings_out = match args.iter().position(|a| a == "--sightings") {
        Some(i) => Some(std::io::BufWriter::new(File::create(
            args.get(i + 1).ok_or("--sightings needs a FILE")?,
        )?)),
        None => None,
    };
    // `--feed PART`: how much of a fix's lean goes into the orientation the next exposures
    // are fitted from (the tracker's own unless given; 0 for none).
    if let Some(i) = args.iter().position(|a| a == "--feed") {
        tracker.set_lean_feedback(
            args.get(i + 1)
                .ok_or("--feed needs a part, 0 to 1")?
                .parse()?,
        );
    }
    let lost_list = args.iter().any(|a| a == "--lost");
    // `--gravity`: where a controller pauses, its accelerometer says where up is. How far
    // from it the controller's own orientation puts up, and the orientation the cameras
    // corrected. Each report: its arrival, up in the controller's axes, whether it rests.
    let gravity = args.iter().any(|a| a == "--gravity");
    let mut rests: [Vec<(u64, [f32; 3], bool)>; 2] = Default::default();
    if gravity {
        for line in text.lines() {
            let t: Vec<&str> = line.split_whitespace().collect();
            if t.first() != Some(&"report") || t.len() < 4 || t[3].len() < 60 {
                continue;
            }
            let h = usize::from(t[1] == "right");
            let Ok(at) = t[2].parse::<u64>() else {
                continue;
            };
            let byte = |i: usize| u8::from_str_radix(&t[3][2 * i..2 * i + 2], 16).unwrap_or(0);
            let short = |i: usize| f32::from(i16::from_le_bytes([byte(i), byte(i + 1)]));
            let gyro = [short(17), short(19), short(21)].map(|v| v * 540f32.to_radians() / 4420.0);
            let accel = [short(23), short(25), short(27)];
            let g = accel.iter().map(|v| v * v).sum::<f32>().sqrt();
            let rate = gyro.iter().map(|v| v * v).sum::<f32>().sqrt();
            rests[h].push((
                at,
                accel.map(|v| v / g.max(1.0)),
                (g / 4080.0 - 1.0).abs() < 0.04 && rate < 40f32.to_radians(),
            ));
        }
    }
    // Up's error, degrees: the controller's own, the corrected; and whether it had only just
    // paused.
    let mut ups: [Vec<(f32, f32, bool)>; 2] = Default::default();
    let scale = if four {
        f64::from(halliday_core::tracking::stereo::MODE4_SCALE)
    } else {
        1.0
    };
    let mut asked = 0u64;
    // How long the tracker took on an exposure: with a hand lost, and with both found.
    let mut solve_ms: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    // Each exposure's picture width: a session changes camera mode as passthrough goes on and
    // off, and the geometry follows the picture, as in the app (`CameraModePolicy.geometry`).
    // (Replayed with the first exposure's geometry throughout, both hands were "lost" for
    // as long as the other mode lasted.)
    let widths: std::collections::HashMap<u64, u32> = text
        .lines()
        .filter(|l| l.starts_with("frame ") && l.contains(" view 0 "))
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            let size = t.iter().position(|x| *x == "size")?;
            Some((t.get(1)?.parse().ok()?, t.get(size + 1)?.parse().ok()?))
        })
        .collect();
    let mut modes_seen = std::collections::BTreeSet::new();
    let mut applied = (fisheyes, four);
    for frame in &frames {
        if let Some(&width) = widths.get(&frame.counter) {
            let geometry =
                halliday_core::tracking::hands::picture_geometry(width, (fisheyes, four));
            // Only at a change: setting one starts the tracking over.
            if applied != geometry {
                tracker.set_four_fisheyes(false);
                tracker.set_bottom_fisheyes(geometry.0);
                tracker.set_four_fisheyes(geometry.1);
                applied = geometry;
            }
            modes_seen.insert(geometry);
        }
        let before = why.map(|_| tracker.clone());
        let started = Instant::now();
        let fixes = tracker.update_frame(frame);
        solve_ms[usize::from(fixes.iter().all(Option::is_some))]
            .push(started.elapsed().as_secs_f64() * 1e3);
        if let (Some(every), Some(before)) = (why, before)
            && window.is_none_or(|(a, b)| frame.t_ns >= a && frame.t_ns <= b)
            && fixes.iter().any(Option::is_none)
        {
            asked += 1;
            if asked % every == 0 {
                let unheld = before.unheld(frame);
                for h in 0..2 {
                    if fixes[h].is_some() {
                        continue;
                    }
                    let spots = [frame.left.len(), frame.right.len()];
                    match unheld[h] {
                        Some(u) => println!(
                            "why {} {:.3} spots {} {} points {} best {} ({}+{}) rms {:.2} strong {} alone {} heading-off {:+.0} tilt {:+.0} {:+.0} dist {:.2} at {:+.2} {:+.2} {:+.2} lost {} settled {} moved {:.2} other {}",
                            ["left", "right"][h],
                            (frame.t_ns - first) as f64 * 1e-9,
                            spots[0],
                            spots[1],
                            u.points,
                            u.sightings,
                            u.in_view[0],
                            u.in_view[1],
                            u.rms,
                            u8::from(u.strong),
                            u8::from(u.alone),
                            u.heading_off.to_degrees(),
                            u.tilt[0].to_degrees(),
                            u.tilt[1].to_degrees(),
                            (u.position[0].powi(2) + u.position[1].powi(2) + u.position[2].powi(2))
                                .sqrt(),
                            u.position[0],
                            u.position[1],
                            u.position[2],
                            u.lost,
                            u8::from(u.settled),
                            u.moved.unwrap_or(-1.0),
                            u8::from(fixes[1 - h].is_some())
                        ),
                        None => println!(
                            "why {} {:.3} spots {} {} best 0",
                            ["left", "right"][h],
                            (frame.t_ns - first) as f64 * 1e-9,
                            spots[0],
                            spots[1]
                        ),
                    }
                }
            }
        }
        if !all && window.is_some_and(|(a, b)| frame.t_ns < a || frame.t_ns > b) {
            continue;
        }
        exposures += 1;
        // `--lost`: at each exposure a hand was not found in, the spots of each camera that
        // the other hand's fix did not use (the lost hand's lights, when there are several).
        if lost_list {
            for h in 0..2 {
                if fixes[h].is_some() {
                    continue;
                }
                let views = [&frame.left, &frame.right, &frame.top[0], &frame.top[1]];
                let used: &[(usize, usize, [f64; 2])] = if fixes[1 - h].is_some() {
                    tracker.sightings(1 - h)
                } else {
                    &[]
                };
                let free: Vec<usize> = views
                    .iter()
                    .enumerate()
                    .map(|(v, spots)| {
                        spots
                            .iter()
                            .filter(|s| {
                                !used.iter().any(|(view, _, at)| {
                                    *view == v
                                        && (at[0] - scale * f64::from(s.x))
                                            .hypot(at[1] - scale * f64::from(s.y))
                                            < 3.0
                                })
                            })
                            .count()
                    })
                    .collect();
                println!(
                    "lost {} {:.3} free {} {} {} {} all {} {} {} {} other {} orientation {} why {:?}",
                    ["left", "right"][h],
                    (frame.t_ns - first) as f64 * 1e-9,
                    free[0],
                    free[1],
                    free[2],
                    free[3],
                    views[0].len(),
                    views[1].len(),
                    views[2].len(),
                    views[3].len(),
                    u8::from(fixes[1 - h].is_some()),
                    u8::from(frame.hands[h].is_some()),
                    tracker.why()[h]
                );
            }
        }
        for h in 0..2 {
            with_orientation[h] += u64::from(frame.hands[h].is_some());
            let was_live = live[h].contains(&frame.counter);
            live_found[h] += u64::from(was_live);
            if let Some(fix) = fixes[h] {
                if let (Some(out), Some(q), Some(head)) =
                    (sightings_out.as_mut(), frame.hands[h], frame.head)
                {
                    use halliday_core::tracking::stereo::{
                        PSVR2_BOTTOM, from_quat, from_rotation_vector, mul, turn_y,
                    };
                    use std::io::Write;
                    let lean =
                        from_rotation_vector([f64::from(fix.tilt[0]), 0.0, f64::from(fix.tilt[1])]);
                    let r = mul(
                        &mul(
                            &mul(&PSVR2_BOTTOM.camera_from_world(head), &lean),
                            &turn_y(f64::from(fix.heading)),
                        ),
                        &from_quat(q),
                    );
                    write!(out, "{h} {} {:.3}", frame.t_ns, fix.rms)?;
                    for row in r {
                        write!(out, " {:.6} {:.6} {:.6}", row[0], row[1], row[2])?;
                    }
                    write!(
                        out,
                        " {:.5} {:.5} {:.5}",
                        fix.position[0], fix.position[1], fix.position[2]
                    )?;
                    for (view, led, at) in tracker.sightings(h) {
                        write!(out, " {view},{led},{:.2},{:.2}", at[0], at[1])?;
                    }
                    writeln!(out)?;
                }
                if gravity && let Some(q) = frame.hands[h] {
                    let v = &rests[h];
                    let i = v.partition_point(|r| r.0 < frame.t_ns);
                    let near = |from: i64, to: i64| {
                        let mut any = false;
                        let all = v
                            .iter()
                            .skip(i.saturating_sub(20))
                            .take(40)
                            .filter(|r| {
                                let d = r.0 as i64 - frame.t_ns as i64;
                                d >= from && d <= to
                            })
                            .all(|r| {
                                any = true;
                                r.2
                            });
                        any && all
                    };
                    if i < v.len() && near(-40_000_000, 60_000_000) {
                        use halliday_core::math::Quat;
                        let up = v[i].1;
                        let off = |q: Quat| {
                            let w = q.rotate(up);
                            w[1].clamp(-1.0, 1.0).acos().to_degrees()
                        };
                        let whole = Quat::from_rotation_vector([fix.tilt[0], 0.0, fix.tilt[1]])
                            * Quat::from_axis_angle([0.0, 1.0, 0.0], fix.heading);
                        ups[h].push((off(q), off(whole * q), !near(-250_000_000, -120_000_000)));
                    }
                }
                leans[h].push(
                    f64::from(fix.tilt[0])
                        .hypot(f64::from(fix.tilt[1]))
                        .to_degrees(),
                );
                lean_sum[h][0] += f64::from(fix.tilt[0]).to_degrees();
                lean_sum[h][1] += f64::from(fix.tilt[1]).to_degrees();
                found[h] += 1;
                both[h] += u64::from(was_live);
                if let Some(t) = last[h] {
                    let gap = (frame.t_ns - t) as f64 * 1e-6;
                    if gap > 25.0 {
                        losses[h].push(gap);
                    }
                }
                last[h] = Some(frame.t_ns);
                if list {
                    println!(
                        "{} {:8.3} {:+.3} {:+.3} {:+.3} heading {:+6.1} {:2} {:.2}{}",
                        ["left", "right"][h],
                        (frame.t_ns - first) as f64 * 1e-9,
                        fix.position[0],
                        fix.position[1],
                        fix.position[2],
                        fix.heading.to_degrees(),
                        fix.sightings,
                        fix.rms,
                        if was_live { "" } else { "  (not live)" }
                    );
                }
            }
        }
    }
    println!(
        "{exposures} exposures{}, fisheyes {fisheyes}, four cameras {four}{}, orientation lag {lag} ms",
        if all { "" } else { " in play" },
        if modes_seen.len() > 1 {
            " at first (the capture changes camera mode: each exposure is fitted by its own picture's size)"
        } else {
            ""
        }
    );
    for h in 0..2 {
        let pct = |n: u64| 100.0 * n as f64 / exposures.max(1) as f64;
        let total: f64 = losses[h].iter().sum();
        let bins = [25.0, 60.0, 150.0, 400.0, 1000.0, f64::MAX];
        let hist: Vec<String> = bins
            .windows(2)
            .map(|w| {
                let n = losses[h]
                    .iter()
                    .filter(|g| **g >= w[0] && **g < w[1])
                    .count();
                format!("{n}")
            })
            .collect();
        println!(
            "{:5}: found {:5.1} % (live {:5.1} %, both {:5.1} %), orientation {:5.1} %; {} losses, {:.1} s lost; by length 25/60/150/400/1000+ ms: {}",
            ["left", "right"][h],
            pct(found[h]),
            pct(live_found[h]),
            pct(both[h]),
            pct(with_orientation[h]),
            losses[h].len(),
            total / 1000.0,
            hist.join(" ")
        );
    }
    for h in 0..2 {
        leans[h].sort_by(f64::total_cmp);
        let at = |q: f64| {
            leans[h]
                .get((leans[h].len() as f64 * q) as usize)
                .copied()
                .unwrap_or(0.0)
        };
        let n = leans[h].len().max(1) as f64;
        println!(
            "{:5}: lean {:.1} / {:.1} / {:.1} degrees (median, 9 in 10, 99 in 100); on average {:+.1} about x and {:+.1} about z",
            ["left", "right"][h],
            at(0.5),
            at(0.9),
            at(0.99),
            lean_sum[h][0] / n,
            lean_sum[h][1] / n
        );
    }
    if gravity {
        for h in 0..2 {
            for (name, only) in [("paused", false), ("only just paused", true)] {
                let mut own: Vec<f32> = ups[h]
                    .iter()
                    .filter(|u| !only || u.2)
                    .map(|u| u.0)
                    .collect();
                let mut seen: Vec<f32> = ups[h]
                    .iter()
                    .filter(|u| !only || u.2)
                    .map(|u| u.1)
                    .collect();
                if own.is_empty() {
                    continue;
                }
                own.sort_by(f32::total_cmp);
                seen.sort_by(f32::total_cmp);
                let at = |v: &[f32], q: f32| v[((v.len() - 1) as f32 * q) as usize];
                println!(
                    "{:5}, {name}: {} fixes; up is off by {:.1} / {:.1} / {:.1} degrees by the controller's own orientation, {:.1} / {:.1} / {:.1} with the cameras' correction (median, 9 in 10, 99 in 100)",
                    ["left", "right"][h],
                    own.len(),
                    at(&own, 0.5),
                    at(&own, 0.9),
                    at(&own, 0.99),
                    at(&seen, 0.5),
                    at(&seen, 0.9),
                    at(&seen, 0.99)
                );
            }
        }
    }
    let d = tracker.diagnostics();
    println!(
        "pair: {} exposures, {} disjoint, {} conflicting, {} ambiguous, temporal rejections {} / {}",
        d.exposures,
        d.disjoint_fast_path,
        d.conflicting_exposures,
        d.ambiguous_exposures,
        d.temporal_rejections[0],
        d.temporal_rejections[1]
    );
    for (i, name) in ["a hand lost", "both found"].iter().enumerate() {
        let v = &mut solve_ms[i];
        if v.is_empty() {
            continue;
        }
        v.sort_by(f64::total_cmp);
        let at = |f: f64| v[((v.len() - 1) as f64 * f) as usize];
        println!(
            "solve, {name}: {} exposures, {:.2} / {:.2} / {:.2} ms (median, 9 in 10, 99 in 100), longest {:.1}; over an exposure's 16.7 ms: {:.1} %",
            v.len(),
            at(0.5),
            at(0.9),
            at(0.99),
            at(1.0),
            100.0 * v.iter().filter(|&&x| x > 16.7).count() as f64 / v.len() as f64
        );
    }
    Ok(())
}

/// A capture's place filter run again: the reports' accelerometer and the fixes as they
/// arrived, a place asked for each pose's moment as the app asked, against where the cameras
/// then saw the hand. The benchmark for what a game is told between and ahead of the fixes.
/// `--no-lean`: the accelerometer turned into the room by the cameras' heading alone, not their
/// lean too (as before 2026-12-08). `--tune KEY=VALUE,...`: the filter's numbers (`PlaceTuning`'s fields).
/// `adapter [-s SECONDS] [--pair] [--firmware DIR] [--keys FILE] [--forget]`: the Sense
/// controllers on a USB Bluetooth adapter of Halliday's own. Brings the adapter up, connects
/// the controllers paired with it (PS pressed) or, with `--pair`, one in pairing mode, and
/// prints each controller's reports a second and the gaps between them.
/// How well a spot's middle is found, from mode 4's saved pictures alone
/// (`HALLIDAY_CAMERA_PICTURES`): the two bottom cameras see the same LED on the same row of
/// their rectified pair, so the difference between a pair's rows is the two middles' error
/// (and the lens model's, which is the same for every way of finding a middle).
fn spot_middles(folder: &str) -> Result<(), Error> {
    use halliday_core::tracking::blobs::{self, Blob, BlobOptions};
    use halliday_core::tracking::stereo::{
        MODE4_SCALE, PSVR2_BOTTOM, PSVR2_BOTTOM_FISHEYE, apply, transpose,
    };
    let ways: [(&str, u8, u8); 5] = [
        ("as before", 0, 0),
        ("fringe 1, floor 8", 1, 8),
        ("fringe 1, floor 24", 1, 24),
        ("fringe 2, floor 8", 2, 8),
        ("fringe 2, floor 24", 2, 24),
    ];
    let row_and_column = |view: usize, s: &Blob| -> [f64; 2] {
        let camera = &PSVR2_BOTTOM_FISHEYE[view];
        let ray = camera.ray(f64::from(s.x * MODE4_SCALE), f64::from(s.y * MODE4_SCALE));
        let p = apply(&transpose(&camera.rotation), ray);
        [
            PSVR2_BOTTOM.focal * p[1] / p[2],
            PSVR2_BOTTOM.focal * p[0] / p[2],
        ]
    };
    // Row differences by way, then by the spots' size: 1 to 3 pixels, 4 to 8, more.
    let mut off: [[Vec<f64>; 3]; 5] = Default::default();
    let mut pictures = 0;
    let mut names: Vec<_> = std::fs::read_dir(folder)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.to_string_lossy().ends_with("-4.pgm"))
        .collect();
    names.sort();
    for name in names {
        let file = std::fs::read(&name)?;
        let mut parts = file.splitn(4, |b| *b == b'\n');
        let (Some(_), Some(size), Some(_), Some(pixels)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let size: Vec<usize> = String::from_utf8_lossy(size)
            .split_whitespace()
            .filter_map(|v| v.parse().ok())
            .collect();
        let [w, h] = size[..] else { continue };
        if pixels.len() < w * h {
            continue;
        }
        pictures += 1;
        // The last columns are padding, not picture.
        let across = w - 4;
        let found: Vec<[Vec<Blob>; 2]> = ways
            .iter()
            .map(|&(_, halo, halo_floor)| {
                let options = BlobOptions {
                    min_area: 1,
                    halo,
                    halo_floor,
                    ..Default::default()
                };
                [
                    blobs::find(pixels, w, (0, 0, across, h / 2), options),
                    blobs::find(pixels, w, (0, h / 2, across, h), options),
                ]
            })
            .collect();
        // Pairs by the middles as before: one spot each side, alone on its row.
        let before: [Vec<[f64; 2]>; 2] =
            std::array::from_fn(|v| found[0][v].iter().map(|s| row_and_column(v, s)).collect());
        for (i, l) in before[0].iter().enumerate() {
            let fits =
                |r: &[f64; 2]| (l[0] - r[0]).abs() < 3.0 && (15.0..320.0).contains(&(l[1] - r[1]));
            let mut matches = before[1].iter().enumerate().filter(|(_, r)| fits(r));
            let (Some((j, _)), None) = (matches.next(), matches.next()) else {
                continue;
            };
            if before[0]
                .iter()
                .filter(|o| (o[0] - l[0]).abs() < 6.0)
                .count()
                > 1
            {
                continue;
            }
            let (a, b) = (&found[0][0][i], &found[0][1][j]);
            if a.area > 60 || b.area > 60 || !(0.33..3.0).contains(&(a.area as f32 / b.area as f32))
            {
                continue;
            }
            let bin = match a.area.min(b.area) {
                0..=3 => 0,
                4..=8 => 1,
                _ => 2,
            };
            for (way, spots) in found.iter().enumerate() {
                if let (Some(a), Some(b)) = (spots[0].get(i), spots[1].get(j)) {
                    off[way][bin].push(row_and_column(0, a)[0] - row_and_column(1, b)[0]);
                }
            }
        }
    }
    println!(
        "{pictures} pictures; a pair's rows apart, rectified pixels (spread about the middle: half of pairs within, 9 in 10 within)"
    );
    println!(
        "{:22} {:>24} {:>24} {:>24}",
        "", "1 to 3 px spots", "4 to 8 px", "9 to 60 px"
    );
    for (way, (name, ..)) in ways.iter().enumerate() {
        print!("{name:22}");
        for v in &mut off[way] {
            if v.is_empty() {
                print!(" {:>24}", "none");
                continue;
            }
            v.sort_by(f64::total_cmp);
            let middle = v[v.len() / 2];
            let mut spread: Vec<f64> = v.iter().map(|d| (d - middle).abs()).collect();
            spread.sort_by(f64::total_cmp);
            print!(
                " {:>24}",
                format!(
                    "{:.2} / {:.2} ({})",
                    spread[spread.len() / 2],
                    spread[spread.len() * 9 / 10],
                    v.len()
                )
            );
        }
        println!();
    }
    Ok(())
}

fn adapter(args: &[String]) -> Result<(), Error> {
    use halliday_core::adapter::host::{Hand, Note};
    use halliday_core::adapter::usb::Adapter;
    use std::sync::{Arc, Mutex};

    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let seconds: f64 = value("-s").and_then(|v| v.parse().ok()).unwrap_or(30.0);
    let pair = args.iter().any(|a| a == "--pair");
    let keys =
        std::path::PathBuf::from(value("--keys").unwrap_or_else(|| "adapter-keys.txt".into()));
    let firmware = value("--firmware").map(std::path::PathBuf::from);
    let read = |name: &str| {
        firmware
            .as_ref()
            .and_then(|d| std::fs::read(d.join(name)).ok())
    };

    // `--watch`: what the app does about an adapter plugged in or pulled out while it runs:
    // a look a second, the adapter taken when one Halliday drives appears and let go when
    // it stops answering.
    if args.iter().any(|a| a == "--watch") {
        use halliday_core::adapter::usb::{Seen as Plugged, look};
        let mut held: Option<Adapter> = None;
        let start = std::time::Instant::now();
        let mut before = None;
        while start.elapsed().as_secs_f64() < seconds {
            let plugged = look();
            if held.as_ref().is_some_and(|a| !a.alive()) {
                held = None;
                println!("{:5.1} s  let go", start.elapsed().as_secs_f64());
            }
            if held.is_none() && matches!(plugged, Plugged::Known(..)) {
                let t = start.elapsed().as_secs_f64();
                match Adapter::open(
                    Some(keys.clone()),
                    read("rtl8761bu_fw.bin"),
                    read("rtl8761bu_config.bin"),
                    Box::new(move |note, _| match note {
                        Note::Ready { .. } => println!("        ready"),
                        Note::Failed(why) => println!("        failed: {why}"),
                        _ => {}
                    }),
                ) {
                    Ok(a) => {
                        held = Some(a);
                        println!("{t:5.1} s  taken");
                    }
                    Err(e) => println!("{t:5.1} s  could not be taken: {e}"),
                }
            }
            let state = (plugged, held.is_some());
            if before != Some(state) {
                println!(
                    "{:5.1} s  plugged in: {plugged:?}, driven: {}",
                    start.elapsed().as_secs_f64(),
                    held.is_some()
                );
                before = Some(state);
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        return Ok(());
    }

    #[derive(Default)]
    struct Seen {
        count: [u32; 2],
        holes: [u32; 2],
        longest: [i64; 2],
        last: [i64; 2],
        full: [u32; 2],
        notes: Vec<Note>,
    }
    let seen = Arc::new(Mutex::new(Seen::default()));
    let sink = seen.clone();
    let adapter = Adapter::open(
        Some(keys),
        read("rtl8761bu_fw.bin"),
        read("rtl8761bu_config.bin"),
        Box::new(move |note, now| {
            let mut s = sink.lock().unwrap_or_else(|e| e.into_inner());
            match note {
                Note::Report { hand, bytes } => {
                    let h = hand.index();
                    if s.last[h] != 0 {
                        let gap = now - s.last[h];
                        s.longest[h] = s.longest[h].max(gap);
                        if gap > 15_000_000 {
                            s.holes[h] += 1;
                        }
                    }
                    s.last[h] = now;
                    s.count[h] += 1;
                    if bytes.first() == Some(&0x31) {
                        s.full[h] += 1;
                    }
                }
                other => s.notes.push(other),
            }
        }),
    )?;
    if args.iter().any(|a| a == "--forget") {
        for (address, name) in adapter.paired() {
            println!("forgetting {name}");
            adapter.forget(&address);
        }
    }
    adapter.set_pairing(pair);
    let start = std::time::Instant::now();
    let mut line = 0;
    let mut ending = false;
    while !ending {
        // One more turn after the adapter failed, for its last notes.
        ending = start.elapsed().as_secs_f64() >= seconds || !adapter.alive();
        std::thread::sleep(std::time::Duration::from_millis(100));
        let notes = std::mem::take(&mut seen.lock().unwrap_or_else(|e| e.into_inner()).notes);
        for note in notes {
            match note {
                Note::Ready { firmware, .. } => println!(
                    "adapter up{}; press PS on a paired controller{}",
                    if firmware {
                        ", its firmware loaded"
                    } else {
                        ""
                    },
                    if pair {
                        ", or put one in pairing mode"
                    } else {
                        " (--pair for a new one)"
                    }
                ),
                Note::Connected { hand, .. } => {
                    println!("{hand:?} connected");
                    // Reading the calibration switches a controller to its full reports.
                    adapter.get_feature(hand, 0x05, 64);
                }
                Note::Disconnected { hand } => println!("{hand:?} disconnected"),
                Note::Feature { hand, bytes } => println!(
                    "{hand:?}: feature report {:#04x}, {} bytes",
                    bytes[0],
                    bytes.len()
                ),
                Note::Pairing { .. } => println!("a controller in pairing mode: pairing it"),
                Note::KeysChanged => println!("the paired controllers were saved"),
                Note::Failed(why) => println!("the adapter failed: {why}"),
                Note::Log(text) => println!("  {text}"),
                Note::Report { .. } => {}
            }
        }
        let second = start.elapsed().as_secs();
        if second > line {
            line = second;
            let mut s = seen.lock().unwrap_or_else(|e| e.into_inner());
            let mut parts = Vec::new();
            for hand in [Hand::Left, Hand::Right] {
                let h = hand.index();
                if s.count[h] > 0 {
                    parts.push(format!(
                        "{hand:?} {:4}/s ({} full), {:2} holes over 15 ms, longest gap {:5.1} ms",
                        s.count[h],
                        s.full[h],
                        s.holes[h],
                        s.longest[h] as f64 / 1e6
                    ));
                }
                (s.count[h], s.holes[h], s.longest[h], s.full[h]) = (0, 0, 0, 0);
            }
            if !parts.is_empty() {
                println!("{:3}  {}", second, parts.join("   "));
            }
        }
    }
    Ok(())
}

fn hands_place(path: &str, args: &[String]) -> Result<(), Error> {
    use halliday_core::math::Quat;
    use halliday_core::tracking::place::{PlaceFilter, PlaceTuning};
    use std::collections::BTreeMap;
    let text = std::fs::read_to_string(path)?;
    let with_lean = !args.iter().any(|a| a == "--no-lean");
    let mut tuning = PlaceTuning::CONTROLLER;
    if let Some(i) = args.iter().position(|a| a == "--tune") {
        for pair in args
            .get(i + 1)
            .ok_or("--tune needs KEY=VALUE,...")?
            .split(',')
        {
            let (key, value) = pair.split_once('=').ok_or("--tune needs KEY=VALUE")?;
            let value: f64 = value.parse()?;
            match key {
                "accel_noise" => tuning.accel_noise = value,
                "accel_moving" => tuning.accel_noise_moving = value,
                "bias_walk" => tuning.bias_walk = value,
                "fix_noise" => tuning.fix_noise = value,
                "coast" => tuning.coast = value,
                "coast_fade" => tuning.coast_fade = value,
                "unseen" => tuning.unseen = value,
                "jump" => tuning.jump = value,
                "glide_from" => tuning.glide_from = value,
                "glide" => tuning.glide = value,
                "past_newest" => tuning.past_newest = value,
                _ => return Err(format!("no such number: {key}").into()),
            }
        }
    }
    let numbers = |s: &str| -> Vec<f32> { s.split(',').filter_map(|v| v.parse().ok()).collect() };
    // Each controller's orientation as the app had it, by when the report it was of arrived
    // (the app writes that as now less the report's age: right to a tenth of a millisecond).
    let mut known: [BTreeMap<i64, Quat>; 2] = Default::default();
    // Every fix's place in the room by its exposure, for the truth.
    let mut seen: [Vec<(i64, [f32; 3])>; 2] = Default::default();
    for line in text.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        match t.first().copied() {
            Some("frame") => {
                for (h, name) in ["left", "right"].iter().enumerate() {
                    let field = |n: &str| {
                        let i = t.iter().position(|x| *x == n)?;
                        t.get(i + 1).copied()
                    };
                    if let (Some(q), Some(at)) = (
                        field(name).map(numbers),
                        field(&format!("{name}-at")).and_then(|v| v.parse::<i64>().ok()),
                    ) && let [x, y, z, w] = q[..]
                    {
                        known[h].insert(at, Quat { w, x, y, z }.normalized());
                    }
                }
            }
            Some("fix") if t.len() > 5 => {
                let h = usize::from(t[1] == "right");
                if let (Ok(at), [x, y, z]) = (t[2].parse::<i64>(), &numbers(t[5])[..]) {
                    seen[h].push((at, [*x, *y, *z]));
                }
            }
            _ => {}
        }
    }
    for v in &mut seen {
        v.sort_by_key(|f| f.0);
    }
    let truth = |h: usize, at: i64| -> Option<[f32; 3]> {
        let v = &seen[h];
        let j = v.partition_point(|f| f.0 < at);
        if j == 0 || j >= v.len() || v[j].0 - v[j - 1].0 > 40_000_000 {
            return None;
        }
        let u = (at - v[j - 1].0) as f32 / (v[j].0 - v[j - 1].0) as f32;
        Some(std::array::from_fn(|k| {
            v[j - 1].1[k] + u * (v[j].1[k] - v[j - 1].1[k])
        }))
    };
    struct Hand {
        filter: PlaceFilter,
        ticks: Option<u32>,
        device_s: f64,
        offset: Option<f64>,
        orientation: Option<Quat>,
        yaw: Option<f32>,
        lean: [f32; 2],
        fixed: Option<i64>,
        matched: u64,
        carried: u64,
    }
    let mut hands: [Hand; 2] = std::array::from_fn(|_| Hand {
        filter: PlaceFilter::new(tuning),
        ticks: None,
        device_s: 0.0,
        offset: None,
        orientation: None,
        yaw: None,
        lean: [0.0; 2],
        fixed: None,
        matched: 0,
        carried: 0,
    });
    // Errors, m: by how long before the pose's moment the newest fix's exposure was; the
    // filter run again, then the pose the app gave.
    const AGES: [f64; 7] = [0.0, 0.075, 0.09, 0.12, 0.25, 0.4, 0.6];
    let mut errors: [[Vec<(f32, f32)>; 7]; 2] = Default::default();
    let mut none = [0u64; 2];
    // The last poses of a hand held still: the moment, the place run again, the place given.
    type Told = (i64, [f32; 3], [f32; 3]);
    let mut recent: [Vec<Told>; 2] = Default::default();
    let mut still: [Vec<(f32, f32)>; 2] = Default::default();
    for line in text.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        match t.first().copied() {
            Some("report") if t.len() == 4 && t[3].len() >= 70 => {
                let hand = &mut hands[usize::from(t[1] == "right")];
                let Ok(arrived) = t[2].parse::<i64>() else {
                    continue;
                };
                let byte = |i: usize| u8::from_str_radix(&t[3][2 * i..2 * i + 2], 16).unwrap_or(0);
                let short = |i: usize| f32::from(i16::from_le_bytes([byte(i), byte(i + 1)]));
                let gyro =
                    [short(17), short(19), short(21)].map(|v| v * 540f32.to_radians() / 4420.0);
                let accel = [short(23), short(25), short(27)].map(|v| v * 9.806_65 / 4080.0);
                let ticks = u32::from_le_bytes([byte(29), byte(30), byte(31), byte(32)]);
                let dt = hand
                    .ticks
                    .map_or(0.0, |last| f64::from(ticks.wrapping_sub(last)) / 3e6);
                hand.ticks = Some(ticks);
                if dt > 0.25 {
                    hand.offset = None;
                    hand.filter.reset();
                    hand.orientation = None;
                }
                hand.device_s += dt;
                let offset = arrived as f64 * 1e-9 - hand.device_s;
                let kept = hand
                    .offset
                    .map_or(offset, |o| (o + 0.0002 * dt).min(offset));
                hand.offset = Some(kept);
                let at = hand.device_s + kept;
                // The orientation the app had for this report where the capture holds it (the
                // frame lines name the report by its moment), else carried on by the gyro.
                let h = usize::from(t[1] == "right");
                let held = known[h]
                    .range(arrived - 200_000..=arrived + 200_000)
                    .min_by_key(|(k, _)| (**k - arrived).abs())
                    .map(|(_, q)| q);
                hand.orientation = match (held, hand.orientation) {
                    (Some(q), _) => {
                        hand.matched += 1;
                        Some(*q)
                    }
                    (None, Some(q)) => {
                        hand.carried += 1;
                        Some(
                            (q * Quat::from_rotation_vector(gyro.map(|v| v * dt as f32)))
                                .normalized(),
                        )
                    }
                    (None, None) => None,
                };
                if let (Some(q), Some(yaw)) = (hand.orientation, hand.yaw) {
                    let lean = if with_lean { hand.lean } else { [0.0; 2] };
                    hand.filter.sample(
                        at,
                        halliday_core::sense::room_acceleration(q, yaw, lean, accel),
                    );
                }
            }
            Some("fix") if t.len() >= 10 => {
                let hand = &mut hands[usize::from(t[1] == "right")];
                let (Ok(at), &[x, y, z]) = (t[2].parse::<i64>(), &numbers(t[5])[..]) else {
                    continue;
                };
                hand.filter.fix(at as f64 * 1e-9, [x, y, z]);
                hand.fixed = Some(at);
                let (Ok(heading), &[tx, tz], Ok(sightings)) =
                    (t[6].parse::<f32>(), &numbers(t[7])[..], t[8].parse::<u32>())
                else {
                    continue;
                };
                if sightings >= 8 {
                    // Eased as the app eases them: whole once 1.5 degrees off.
                    let weight =
                        |off: f32, ease: f32| (off.abs() / 1.5f32.to_radians()).clamp(ease, 1.0);
                    hand.yaw = Some(match hand.yaw {
                        Some(before) => {
                            let step = (heading - before).sin().atan2((heading - before).cos());
                            before + step * weight(step, 0.2)
                        }
                        None => heading,
                    });
                    let off = (tx - hand.lean[0]).hypot(tz - hand.lean[1]);
                    let part = weight(off, 0.3);
                    hand.lean = [
                        hand.lean[0] + (tx - hand.lean[0]) * part,
                        hand.lean[1] + (tz - hand.lean[1]) * part,
                    ];
                }
            }
            Some("pose") if t.len() > 6 => {
                let h = usize::from(t[1] == "right");
                let (Ok(target), &[x, y, z]) = (t[3].parse::<i64>(), &numbers(t[4])[..]) else {
                    continue;
                };
                let (Some(fixed), Some(real)) = (hands[h].fixed, truth(h, target)) else {
                    continue;
                };
                let age = (target - fixed) as f64 * 1e-9;
                let Some(bin) = AGES.iter().rposition(|a| age >= *a) else {
                    continue;
                };
                let off = |p: [f32; 3]| {
                    ((p[0] - real[0]).powi(2) + (p[1] - real[1]).powi(2) + (p[2] - real[2]).powi(2))
                        .sqrt()
                };
                match hands[h].filter.place(target as f64 * 1e-9) {
                    Some((p, _)) => {
                        errors[h][bin].push((off(p), off([x, y, z])));
                        // A hand held still: how far a pose strays from the line through
                        // the poses either side of it (what a player sees as a tremble).
                        let slow = truth(h, target + 30_000_000).is_some_and(|later| {
                            (0..3)
                                .map(|k| (later[k] - real[k]).powi(2))
                                .sum::<f32>()
                                .sqrt()
                                < 0.003
                        });
                        let run = &mut recent[h];
                        if !slow || run.last().is_some_and(|l| target - l.0 > 20_000_000) {
                            run.clear();
                        }
                        run.push((target, p, [x, y, z]));
                        if let [a, b, c] = run[run.len().saturating_sub(3)..] {
                            let bend = |k: usize| {
                                let (a, b, c) = if k == 0 {
                                    (a.1, b.1, c.1)
                                } else {
                                    (a.2, b.2, c.2)
                                };
                                (0..3)
                                    .map(|i| (a[i] - 2.0 * b[i] + c[i]).powi(2))
                                    .sum::<f32>()
                                    .sqrt()
                                    * 10.0
                            };
                            still[h].push((bend(0), bend(1)));
                        }
                    }
                    None => none[h] += 1,
                }
            }
            _ => {}
        }
    }
    for h in 0..2 {
        println!(
            "{}: orientation from the capture for {} reports, carried by the gyro for {}; no place for {} poses",
            ["left", "right"][h],
            hands[h].matched,
            hands[h].carried,
            none[h]
        );
        let mut all: Vec<(f32, f32)> = Vec::new();
        for (bin, v) in errors[h].iter().enumerate() {
            all.extend(v.iter().filter(|_| bin < 4));
            let name = format!(
                "fix {:.0} to {} ms before",
                AGES[bin] * 1e3,
                AGES.get(bin + 1)
                    .map_or("more".into(), |a| format!("{:.0}", a * 1e3))
            );
            place_errors(&name, v);
        }
        place_errors("all with a fix under 250 ms before", &all);
        place_errors("held still: a pose off its neighbours' line, mm", &still[h]);
    }
    Ok(())
}

fn place_errors(name: &str, v: &[(f32, f32)]) {
    if v.len() < 20 {
        return;
    }
    let at = |k: usize, q: f32| {
        let mut e: Vec<f32> = v.iter().map(|x| if k == 0 { x.0 } else { x.1 }).collect();
        e.sort_by(f32::total_cmp);
        100.0 * e[((e.len() - 1) as f32 * q) as usize]
    };
    println!(
        "   {name:36} {:6} poses: off by {:4.1} / {:4.1} / {:5.1} cm run again, {:4.1} / {:4.1} / {:5.1} as given (median, 9 in 10, 99 in 100)",
        v.len(),
        at(0, 0.5),
        at(0, 0.9),
        at(0, 0.99),
        at(1, 0.5),
        at(1, 0.9),
        at(1, 0.99)
    );
}

fn hands(path: &str, args: &[String]) -> Result<(), Error> {
    use halliday_core::sense::Hand;
    use halliday_core::tracking::hands::{HandTracker, calibrate, parse_dump};
    use halliday_core::tracking::stereo::PSVR2_BOTTOM;
    let mut frames = parse_dump(&std::fs::read_to_string(path)?);
    // `--lag MS`: each controller's orientation taken at the exposure's time, its reports
    // arriving MS after the motion they tell of (dumps that hold the reports' times).
    if let Some(i) = args.iter().position(|a| a == "--lag") {
        let ms: f64 = args.get(i + 1).ok_or("--lag needs milliseconds")?.parse()?;
        halliday_core::tracking::hands::at_exposure(&mut frames, (ms * 1e6) as i64);
    }
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
        return Err("no exposure with both bottom pictures in that file".into());
    };
    let seconds = |t_ns: u64| (t_ns - first.t_ns) as f64 * 1e-9;
    println!(
        "{} exposures over {:.1} s",
        frames.len(),
        seconds(last.t_ns)
    );
    let mut pair = PSVR2_BOTTOM;
    if args.iter().any(|a| a == "--fit") {
        let found = calibrate(&frames, &pair)
            .ok_or("too few exposures show a controller well enough to fit the cameras")?;
        let p = found.pair;
        println!(
            "Fitted on {} + {} exposures (left + right controller), {} LED sightings, {:.2} px left over:",
            found.fixes[0], found.fixes[1], found.sightings, found.rms
        );
        println!(
            "  focal length {:.1} px ({:.1} degrees across 640), centre {:.1} / {:.1} (left / right picture), {:.1} down",
            p.focal,
            2.0 * (320.0 / p.focal).atan().to_degrees(),
            p.cx_left,
            p.cx_right,
            p.cy
        );
        println!(
            "  cameras {:.2} mm apart; pitch {:.3} rad (the mean of the two below)",
            p.baseline * 1000.0,
            p.pitch
        );
        for (name, tilt) in ["left", "right"].iter().zip(found.tilt) {
            if let Some([pitch, roll]) = tilt {
                println!(
                    "  by the {name} controller the pair looks {:.2} degrees below the head's forward, rolled {:.2}",
                    pitch.to_degrees(),
                    roll.to_degrees()
                );
            }
        }
        for (n, ring) in found.rings.iter().enumerate() {
            println!(
                "  {:3} px from the centre and on: {:6} sightings, {:.2} px left over, {:+.2} outward",
                n * 80,
                ring.sightings,
                ring.rms,
                ring.outward
            );
        }
        pair = p;
    }
    // `--focal PX`: another focal length than the built-in one (after `--fit`, than the fitted).
    if let Some(i) = args.iter().position(|a| a == "--focal") {
        pair.focal = args.get(i + 1).ok_or("--focal needs pixels")?.parse()?;
    }
    let list = args.iter().any(|a| a == "--list");
    let bottom_only = args.iter().any(|a| a == "--bottom-only");
    // `--leds FILE`: for every fix, where each of the controller's LEDs is in the bottom pair's
    // camera frame and how it faces (for working out what the other cameras should see).
    let mut leds_out = match args.iter().position(|a| a == "--leds") {
        Some(i) => Some(std::io::BufWriter::new(File::create(
            args.get(i + 1).ok_or("--leds needs a FILE")?,
        )?)),
        None => None,
    };
    for (h, hand) in [Hand::Left, Hand::Right].into_iter().enumerate() {
        let mut tracker = HandTracker::new(hand);
        // (exposure, seconds, fix)
        let mut fixes = Vec::new();
        let mut with_pose = 0;
        // For `--mount`: the head's pose with each fix.
        let mut seen_from = Vec::new();
        for (n, frame) in frames.iter().enumerate() {
            let (Some(orientation), Some(head)) = (frame.hands[h], frame.head) else {
                continue;
            };
            with_pose += 1;
            let world = pair.camera_from_world(head);
            // The top cameras' pictures too, when the capture has them (`--bottom-only`: not).
            let top = halliday_core::tracking::stereo::PSVR2_TOP;
            let others: Vec<_> = if bottom_only {
                Vec::new()
            } else {
                vec![
                    (top[0], frame.top[0].as_slice()),
                    (top[1], frame.top[1].as_slice()),
                ]
            };
            if let Some(fix) = tracker.update_with(
                &pair,
                &others,
                &world,
                orientation,
                &frame.left,
                &frame.right,
            ) {
                if list {
                    println!(
                        "{hand:?} {:7.3} s  at {:+.4} {:+.4} {:+.4} m  heading {:+6.1}  lean {:+5.1} {:+5.1}  {:2} sightings  {:.2} px",
                        seconds(frame.t_ns),
                        fix.position[0],
                        fix.position[1],
                        fix.position[2],
                        fix.heading.to_degrees(),
                        fix.tilt[0].to_degrees(),
                        fix.tilt[1].to_degrees(),
                        fix.sightings,
                        fix.rms
                    );
                }
                if let Some(at) = frame.head_position {
                    seen_from.push((head, at, fix.position));
                }
                if let Some(out) = leds_out.as_mut() {
                    use halliday_core::tracking::stereo::{
                        apply, from_quat, from_rotation_vector, mul, turn_y,
                    };
                    use std::io::Write;
                    let lean =
                        from_rotation_vector([f64::from(fix.tilt[0]), 0.0, f64::from(fix.tilt[1])]);
                    let rotation = mul(
                        &mul(&mul(&world, &lean), &turn_y(f64::from(fix.heading))),
                        &from_quat(orientation),
                    );
                    write!(
                        out,
                        "{hand:?} {} {} {}",
                        frame.counter, fix.sightings, fix.rms
                    )?;
                    for led in halliday_core::tracking::leds::sense_leds(hand) {
                        let p = apply(&rotation, led.position);
                        let n = apply(&rotation, led.normal);
                        write!(
                            out,
                            " {:.5},{:.5},{:.5},{:.4},{:.4},{:.4}",
                            p[0] + f64::from(fix.position[0]),
                            p[1] + f64::from(fix.position[1]),
                            p[2] + f64::from(fix.position[2]),
                            n[0],
                            n[1],
                            n[2]
                        )?;
                    }
                    writeln!(out)?;
                }
                fixes.push((n, seconds(frame.t_ns), fix));
            }
        }
        if fixes.is_empty() {
            println!("{hand:?} controller: not found in {with_pose} exposures");
            continue;
        }
        let median = |mut v: Vec<f32>| {
            v.sort_by(f32::total_cmp);
            v[v.len() / 2]
        };
        // How far a fix is from the middle of its two neighbours, over three exposures in a row:
        // what the fit's noise looks like on a hand that moves smoothly.
        let jitter: Vec<f32> = fixes
            .windows(3)
            .filter(|w| w[2].0 - w[0].0 == 2)
            .map(|w| {
                let d: [f32; 3] = std::array::from_fn(|k| {
                    w[1].2.position[k] - (w[0].2.position[k] + w[2].2.position[k]) * 0.5
                });
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() * 1000.0
            })
            .collect();
        println!(
            "{hand:?} controller: found in {} of {with_pose} exposures; {} LED sightings and {:.2} px left over (medians){}",
            fixes.len(),
            median(fixes.iter().map(|f| f.2.sightings as f32).collect()),
            median(fixes.iter().map(|f| f.2.rms).collect()),
            if jitter.is_empty() {
                String::new()
            } else {
                format!("; {:.2} mm from frame to frame", median(jitter))
            }
        );
        for k in 0..3 {
            let (lo, hi) = fixes.iter().fold((f32::MAX, f32::MIN), |(lo, hi), f| {
                (lo.min(f.2.position[k]), hi.max(f.2.position[k]))
            });
            print!(
                "{}{} {:+.2} to {:+.2} m",
                if k == 0 {
                    "  from the left camera: "
                } else {
                    ", "
                },
                ["right", "down", "ahead"][k],
                lo,
                hi
            );
        }
        println!();
        // `--mount`: the capture is of a controller lying still while the head moved.
        if args.iter().any(|a| a == "--mount") {
            match halliday_core::tracking::hands::camera_place(&pair, &seen_from) {
                Some((camera, room, off, kept)) => println!(
                    "  if it lay still: the left camera is {:+.1} mm right, {:+.1} up, {:+.1} back of the head's point; the controller at {:+.3} {:+.3} {:+.3} m; {} of {} fixes agree to {:.1} mm",
                    camera[0] * 1000.0,
                    camera[1] * 1000.0,
                    camera[2] * 1000.0,
                    room[0],
                    room[1],
                    room[2],
                    kept,
                    seen_from.len(),
                    off * 1000.0
                ),
                None => println!("  too few fixes to place the cameras"),
            }
        }
        // The heading correction through the capture, a figure for every three seconds.
        let mut line = String::from("  heading correction, degrees:");
        let mut from = 0.0;
        while from <= fixes.last().map_or(0.0, |f| f.1) {
            let part: Vec<f32> = fixes
                .iter()
                .filter(|f| f.1 >= from && f.1 < from + 3.0)
                .map(|f| f.2.heading.to_degrees())
                .collect();
            if !part.is_empty() {
                line += &format!(
                    " {:.0} s {:+.1} ({})",
                    from,
                    median(part.clone()),
                    part.len()
                );
            }
            from += 3.0;
        }
        println!("{line}");
    }
    Ok(())
}

/// Which reading of the SLAM position's axes fits a head turning about the neck: for every signed
/// permutation S of the raw position p, the best fit of `S p = c + Q l` (c a still point, l a
/// lever turned by the orientation Q) over the last `seconds` of a recording, sorted by what is
/// left over. With the head only turning, the right axes leave almost nothing.
/// Asks the headset to re-enumerate, as Halliday's session does when it stops answering (a
/// control read it never replied to left it refusing its interfaces until then).
fn reset() -> Result<(), Error> {
    usb::Headset::reset_device()?;
    println!("Reset; the headset comes back as a new device in a few seconds.");
    Ok(())
}

/// The headset's IMU samples as CSV (host ms, the IMU's own µs clock, gyro in rad/s and
/// acceleration in m/s², tracking axes): for looking at a recording's vibration.
fn imu(path: &str) -> Result<(), Error> {
    use halliday_core::psvr2::protocol::StatusReport;
    use halliday_core::recording::Stream;
    let reader = recording::Reader::new(BufReader::new(File::open(path)?))?;
    println!("host_ms,imu_us,gx,gy,gz,ax,ay,az");
    for record in reader {
        let r = record?;
        if r.stream == Stream::Status
            && let Ok(s) = StatusReport::parse(&r.data)
        {
            for i in &s.imu {
                let (g, a) = (i.gyro_rad_s(), i.accel_m_s2());
                println!(
                    "{:.3},{},{:.5},{:.5},{:.5},{:.4},{:.4},{:.4}",
                    r.t_ns as f64 * 1e-6,
                    i.imu_ts_us,
                    g[0],
                    g[1],
                    g[2],
                    a[0],
                    a[1],
                    a[2]
                );
            }
        }
    }
    Ok(())
}

#[allow(clippy::needless_range_loop)] // a 6×7 elimination reads better with indices
fn axes(path: &str, seconds: f64) -> Result<(), Error> {
    use halliday_core::psvr2::protocol::SlamRecord;
    use halliday_core::recording::Stream;
    use halliday_core::tracking::head::SLAM_CORRECTION;
    let reader = recording::Reader::new(BufReader::new(File::open(path)?))?;
    let mut samples = Vec::new();
    for record in reader {
        let r = record?;
        if r.stream == Stream::Slam
            && let Ok(s) = SlamRecord::parse(&r.data)
        {
            let q = (SLAM_CORRECTION * s.tracking_orientation()).normalized();
            samples.push((r.t_ns as f64 * 1e-9, s.position, q));
        }
    }
    let end = samples.last().map_or(0.0, |s| s.0);
    samples.retain(|s| s.0 >= end - seconds);
    println!("{} poses over the last {seconds} s", samples.len());
    let mut results = Vec::new();
    for perm in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        for signs in 0..8 {
            let sign = [0, 1, 2].map(|k| if signs >> k & 1 == 1 { -1.0f64 } else { 1.0 });
            let mut ata = [[0.0f64; 7]; 6];
            let rows = |q: halliday_core::math::Quat, p: [f32; 3]| {
                let cols = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| q.rotate(e));
                [0, 1, 2].map(|k| {
                    let mut a = [0.0f64; 7];
                    a[k] = 1.0;
                    for j in 0..3 {
                        a[3 + j] = f64::from(cols[j][k]);
                    }
                    a[6] = sign[k] * f64::from(p[perm[k]]);
                    a
                })
            };
            for (_, p, q) in &samples {
                for a in rows(*q, *p) {
                    for i in 0..6 {
                        for j in 0..7 {
                            ata[i][j] += a[i] * a[j];
                        }
                    }
                }
            }
            for i in 0..6 {
                let pivot = (i..6)
                    .max_by(|a, b| ata[*a][i].abs().total_cmp(&ata[*b][i].abs()))
                    .unwrap();
                ata.swap(i, pivot);
                for r in 0..6 {
                    if r != i && ata[i][i].abs() > 1e-12 {
                        let f = ata[r][i] / ata[i][i];
                        for j in 0..7 {
                            ata[r][j] -= f * ata[i][j];
                        }
                    }
                }
            }
            let x: Vec<f64> = (0..6).map(|i| ata[i][6] / ata[i][i]).collect();
            let mut sum = 0.0;
            for (_, p, q) in &samples {
                for a in rows(*q, *p) {
                    let e = (0..6).map(|i| a[i] * x[i]).sum::<f64>() - a[6];
                    sum += e * e;
                }
            }
            let rms = (sum / samples.len().max(1) as f64).sqrt() * 1000.0;
            results.push((rms, perm, sign, [x[3], x[4], x[5]]));
        }
    }
    results.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (rms, perm, sign, l) in results.iter().take(8) {
        let name = |k: usize| format!("{}p{}", if sign[k] < 0.0 { '-' } else { '+' }, perm[k]);
        println!(
            "[{} {} {}]  left over {rms:6.2} mm   lever ({:+.3} {:+.3} {:+.3}) m",
            name(0),
            name(1),
            name(2),
            l[0],
            l[1],
            l[2]
        );
    }
    println!("in use: [+p2 +p1 -p0]");
    Ok(())
}

/// A tracker variant for `score`: `NAME:KEY=VALUE,...` (or without a name), applied over the
/// defaults.
fn tracker_variant(spec: &str) -> Result<(String, halliday_core::tracking::TrackerConfig), Error> {
    let (name, settings) = match spec.split_once(':') {
        Some((n, s)) => (n.to_string(), s),
        None => (spec.to_string(), spec),
    };
    let mut c = halliday_core::tracking::TrackerConfig::default();
    for kv in settings.split(',').filter(|s| !s.is_empty()) {
        let (k, v) = kv
            .split_once('=')
            .ok_or_else(|| format!("{kv}: KEY=VALUE expected"))?;
        let f: f64 = v.parse().map_err(|_| format!("{kv}: not a number"))?;
        let ms = (f * 1e6) as i64;
        match k {
            "fusion" => c.fuse_accelerometer = f != 0.0,
            "predict_position" => c.predict_position = f != 0.0,
            "accel_noise" => c.fusion.accel_noise = f,
            "bias_walk" => c.fusion.bias_walk = f,
            "fix_noise" => c.fusion.fix_noise = f,
            "glide" => c.fusion.glide = f,
            "glide_from" => c.fusion.glide_from = f,
            "jump" => c.fusion.jump = f,
            "still_speed" => c.still_speed = f as f32,
            "fused_still_speed" => c.fused_still_speed = f as f32,
            "smooth_ms" => c.correction_smoothing_ns = ms,
            "still_window_ms" => c.still_window_ns = ms,
            "still_turn_deg" => c.still_turn = (f as f32).to_radians(),
            "extrapolation_window_ms" => c.extrapolation_window_ns = ms,
            "acceleration_window_ms" => c.acceleration_window_ns = ms,
            _ => return Err(format!("{k}: unknown setting").into()),
        }
    }
    Ok((name, c))
}

/// The scorecard (ROADMAP W19.1): every variant over every recording, at each horizon (a frame
/// predicted that far ahead and shown then), summed over the recordings by their frames.
fn score(args: &[String]) -> Result<(), Error> {
    let mut variants = vec![
        tracker_variant("defaults:")?,
        tracker_variant("unfused:fusion=0")?,
    ];
    let mut aheads = vec![12i64, 24, 34];
    let mut per_file = false;
    let mut paths = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-v" => {
                i += 1;
                variants.push(tracker_variant(args.get(i).ok_or("-v needs a SPEC")?)?);
            }
            "--ahead" => {
                i += 1;
                aheads = args
                    .get(i)
                    .ok_or("--ahead needs MS,...")?
                    .split(',')
                    .map(|s| s.parse::<i64>())
                    .collect::<Result<_, _>>()?;
            }
            "--per-file" => per_file = true,
            p => {
                let path = std::path::Path::new(p);
                if path.is_dir() {
                    let mut found: Vec<_> = std::fs::read_dir(path)?
                        .filter_map(|e| e.ok().map(|e| e.path()))
                        .filter(|p| p.extension().is_some_and(|x| x == "hrec"))
                        .collect();
                    found.sort();
                    paths.extend(found);
                } else {
                    paths.push(path.to_path_buf());
                }
            }
        }
        i += 1;
    }
    if paths.is_empty() {
        return Err("score needs recordings (FILE.hrec or a folder of them)".into());
    }
    println!(
        "{} recording(s): {}",
        paths.len(),
        paths
            .iter()
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "{:<16} {:>5}  {:>8} {:>8}  {:>7} {:>7}  {:>7} {:>8}  {:>7} {:>8}",
        "variant", "ahead", "deg", "p95", "mm", "p95", "still'", "still mm", "shake'", "shake mm"
    );
    for (name, config) in &variants {
        for &ahead in &aheads {
            let mut rows = Vec::new();
            for path in &paths {
                let h = track_replay::evaluate_horizon(
                    recording::Reader::new(BufReader::new(File::open(path)?))?,
                    *config,
                    ahead * 1_000_000,
                    ahead * 1_000_000,
                )?;
                rows.push((path, h));
            }
            let line = |label: &str, hs: &[&track_replay::HorizonEvaluation]| {
                let n: f64 = hs.iter().map(|h| h.samples as f64).sum::<f64>().max(1.0);
                let s: f64 = hs
                    .iter()
                    .map(|h| h.still_frames as f64)
                    .sum::<f64>()
                    .max(1.0);
                let by_n = |f: &dyn Fn(&track_replay::HorizonEvaluation) -> f64| {
                    hs.iter().map(|h| f(h) * h.samples as f64).sum::<f64>() / n
                };
                let by_s = |f: &dyn Fn(&track_replay::HorizonEvaluation) -> f64| {
                    hs.iter().map(|h| f(h) * h.still_frames as f64).sum::<f64>() / s
                };
                println!(
                    "{:<16} {:>5}  {:>8.4} {:>8.4}  {:>7.3} {:>7.3}  {:>7.3} {:>8.4}  {:>7.3} {:>8.4}",
                    label,
                    ahead,
                    by_n(&|h| h.mean_error_deg),
                    by_n(&|h| h.p95_error_deg),
                    by_n(&|h| h.mean_position_error_mm),
                    by_n(&|h| h.p95_position_error_mm),
                    by_s(&|h| h.still_shake_arcmin),
                    by_s(&|h| h.still_shake_mm),
                    by_n(&|h| h.shake_arcmin),
                    by_n(&|h| h.shake_mm),
                );
            };
            line(name, &rows.iter().map(|r| &r.1).collect::<Vec<_>>());
            if per_file {
                for (path, h) in &rows {
                    let file = path
                        .file_stem()
                        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
                    line(&format!("  {file}"), &[h]);
                    if let Some(b) = h.fusion_bias {
                        println!(
                            "    accelerometer bias at the end: {:.3} {:.3} {:.3} m/s²",
                            b[0], b[1], b[2]
                        );
                    }
                }
            }
        }
    }
    println!(
        "deg, mm: the error at the time shown (mean, p95); still: shake while the head hardly turns; shake: over all frames."
    );
    Ok(())
}

fn track(path: &str) -> Result<(), Error> {
    let reader = recording::Reader::new(BufReader::new(File::open(path)?))?;
    let e = track_replay::evaluate(reader)?;
    let held = track_replay::evaluate_with(
        recording::Reader::new(BufReader::new(File::open(path)?))?,
        halliday_core::tracking::TrackerConfig {
            predict_position: false,
            ..Default::default()
        },
    )?;
    println!(
        "SLAM poses:        {} ({} evaluated)",
        e.slam_poses, e.evaluated
    );
    println!(
        "Prediction error:  mean {:.3} deg, p95 {:.3} deg, max {:.3} deg",
        e.mean_error_deg, e.p95_error_deg, e.max_error_deg
    );
    println!(
        "Without prediction: mean {:.3} deg between poses",
        e.mean_motion_deg
    );
    println!(
        "Eye position error: mean {:.2} mm, p95 {:.2} mm (held, not predicted: mean {:.2} mm, p95 {:.2} mm)",
        e.mean_position_error_mm,
        e.p95_position_error_mm,
        held.mean_position_error_mm,
        held.p95_position_error_mm
    );
    // What reaches the eyes: frames shown `shown` ms after they start, predicted `ahead` ms.
    for window_ms in [0i64, 3, 6, 10, 16, 24] {
        let h = track_replay::evaluate_horizon(
            recording::Reader::new(BufReader::new(File::open(path)?))?,
            halliday_core::tracking::TrackerConfig {
                extrapolation_window_ns: window_ms * 1_000_000,
                ..Default::default()
            },
            34_000_000,
            34_000_000,
        )?;
        println!(
            "Gyro mean over {window_ms} ms, 34 ms ahead: {:.3} deg (p95 {:.3}), {:.2} mm (p95 {:.2}); shake while still ({} frames): {:.2}' (p95 {:.2}'), {:.3} mm (p95 {:.3}); over all: {:.2}', {:.3} mm",
            h.mean_error_deg,
            h.p95_error_deg,
            h.mean_position_error_mm,
            h.p95_position_error_mm,
            h.still_frames,
            h.still_shake_arcmin,
            h.still_shake_p95_arcmin,
            h.still_shake_mm,
            h.still_shake_p95_mm,
            h.shake_arcmin,
            h.shake_mm
        );
    }
    // The view's steadiness: SLAM corrections taken over `smooth` ms, the position's velocity
    // carried forward less below `still` m/s. What each costs in error, what it takes off the shake.
    for (smooth_ms, still, window_ms, turn_deg) in [
        (0i64, 0.0f32, 0i64, 0.0f32),
        (60, 0.0, 0, 0.0),
        (60, 0.05, 0, 0.0),
        (60, 0.1, 0, 0.0),
        (100, 0.1, 0, 0.0),
        (60, 0.05, 24, 10.0),
        (60, 0.05, 24, 20.0),
        (60, 0.05, 40, 20.0),
        (60, 0.05, 40, 40.0),
        (60, 0.05, 60, 30.0),
    ] {
        let h = track_replay::evaluate_horizon(
            recording::Reader::new(BufReader::new(File::open(path)?))?,
            halliday_core::tracking::TrackerConfig {
                correction_smoothing_ns: smooth_ms * 1_000_000,
                still_speed: still,
                still_window_ns: window_ms * 1_000_000,
                still_turn: turn_deg.to_radians(),
                extrapolation_window_ns: 0,
                predict_position: true,
                ..Default::default()
            },
            34_000_000,
            34_000_000,
        )?;
        println!(
            "Corrections over {smooth_ms} ms, still below {still} m/s, gyro mean {window_ms} ms under {turn_deg}°/s: {:.3} deg (p95 {:.3}), {:.2} mm (p95 {:.2}); shake while still: {:.2}' (p95 {:.2}'), {:.3} mm (p95 {:.3}); over all: {:.2}', {:.3} mm",
            h.mean_error_deg,
            h.p95_error_deg,
            h.mean_position_error_mm,
            h.p95_position_error_mm,
            h.still_shake_arcmin,
            h.still_shake_p95_arcmin,
            h.still_shake_mm,
            h.still_shake_p95_mm,
            h.shake_arcmin,
            h.shake_mm
        );
    }
    for span_ms in [0i64, 4, 6, 8, 12, 16, 24] {
        for ahead in [24i64, 34] {
            let h = track_replay::evaluate_horizon(
                recording::Reader::new(BufReader::new(File::open(path)?))?,
                halliday_core::tracking::TrackerConfig {
                    acceleration_window_ns: span_ms * 1_000_000,
                    ..Default::default()
                },
                ahead * 1_000_000,
                ahead * 1_000_000,
            )?;
            println!(
                "Turning's change over {span_ms} ms, {ahead} ms ahead: {:.3} deg (p95 {:.3}); shake while still: {:.2}' (p95 {:.2}'); over all: {:.2}'",
                h.mean_error_deg,
                h.p95_error_deg,
                h.still_shake_arcmin,
                h.still_shake_p95_arcmin,
                h.shake_arcmin,
            );
        }
    }
    for (ahead, shown) in [(12, 12), (12, 29), (20, 29), (29, 29), (40, 40)] {
        for position in [true, false] {
            let h = track_replay::evaluate_horizon(
                recording::Reader::new(BufReader::new(File::open(path)?))?,
                halliday_core::tracking::TrackerConfig {
                    predict_position: position,
                    ..Default::default()
                },
                ahead * 1_000_000,
                shown * 1_000_000,
            )?;
            println!(
                "Predicted {ahead} ms, shown {shown} ms after ({}): {:.3} deg (p95 {:.3}), {:.2} mm (p95 {:.2})",
                if position {
                    "position predicted"
                } else {
                    "position held"
                },
                h.mean_error_deg,
                h.p95_error_deg,
                h.mean_position_error_mm,
                h.p95_position_error_mm
            );
        }
    }
    if let Some(o) = e.clock_offset_ms {
        println!("Clock offset:      {o:.3} ms (host - headset)");
    }
    Ok(())
}

fn synth(args: &[String]) -> Result<(), Error> {
    let path = args.first().ok_or("synth needs a FILE")?;
    let mut motion = halliday_core::synthetic::LookAround::default();
    if let [_, flag, value] = args
        && (flag == "-s" || flag == "--seconds")
    {
        motion.seconds = value.parse()?;
    }
    std::fs::write(path, motion.record())?;
    println!(
        "Wrote {path}: {} s of looking left and right",
        motion.seconds
    );
    Ok(())
}

/// Acts as a VR game on the bridge Halliday.app opens (what halliday-vrclient does under Wine):
/// follows the head it publishes and submits a world-fixed test scene, rows bottom-up like OpenGL.
/// Sky above and ground below, one color per compass quarter (ahead red, right green, behind blue,
/// left yellow), lines every 10°, a white mark at the top left of the left eye and a magenta one
/// at the top right of the right eye.
fn game_sim(args: &[String]) -> Result<(), Error> {
    use halliday_core::game_bridge::GameSide;
    let mut seconds = 30.0f64;
    if let [flag, value] = args
        && (flag == "-s" || flag == "--seconds")
    {
        seconds = value.parse()?;
    }
    let home = std::env::var("HOME")?;
    let path = std::path::PathBuf::from(home)
        .join("Library/Application Support/Halliday/OpenVR/halliday-bridge.shm");
    let mut game = GameSide::open(&path)
        .map_err(|e| format!("{}: {e} (is Halliday running?)", path.display()))?;
    let c = game.config();
    println!(
        "Connected: {}x{} per eye at {} Hz; submitting for {seconds} s",
        c.eye_width, c.eye_height, c.display_hz
    );
    let start = Instant::now();
    let mut frames = 0u64;
    while start.elapsed().as_secs_f64() < seconds && game.halliday_alive() {
        let Some(state) = game.wait_frame(Duration::from_millis(40)) else {
            continue;
        };
        let pose = state.head;
        let (w, h) = (c.eye_width as usize, c.eye_height as usize);
        game.submit(pose, |eye, pixels| {
            paint_eye(pixels, w, h, c.tangents[eye], pose.orientation, eye)
        });
        frames += 1;
    }
    println!(
        "Submitted {frames} frames in {:.1} s",
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Halliday's side of the bridge without the app: the runtime and a game see a headset standing
/// still at 1.6 m and two still controllers, paced at `--hz`. Logs what the game does every 5 s.
fn game_host(args: &[String]) -> Result<(), Error> {
    use halliday_bridge::{Controller, Pose, State};
    use halliday_core::game_bridge::{Config, GameBridge};
    let (mut seconds, mut eye, mut hz) = (60.0f64, (1440u32, 1468u32), 90.0f32);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or("a flag needs a value")?;
        match flag.as_str() {
            "-s" | "--seconds" => seconds = value.parse()?,
            "--hz" => hz = value.parse()?,
            "--eye" => {
                let (w, h) = value.split_once('x').ok_or("--eye WxH")?;
                eye = (w.parse()?, h.parse()?);
            }
            _ => return Err(format!("unknown flag {flag}").into()),
        }
    }
    // `HALLIDAY_BRIDGE` names another file, as for the OpenXR runtime: a test beside a running Halliday.
    let path = match std::env::var_os("HALLIDAY_BRIDGE") {
        Some(path) => std::path::PathBuf::from(path),
        None => std::path::PathBuf::from(std::env::var("HOME")?)
            .join("Library/Application Support/Halliday/OpenVR/halliday-bridge.shm"),
    };
    let bridge = GameBridge::create(
        &path,
        Config {
            eye_width: eye.0,
            eye_height: eye.1,
            display_hz: hz,
            ipd: 0.063,
            tangents: [[-1.25, 1.05, 1.2, -1.25], [-1.05, 1.25, 1.2, -1.25]],
        },
    )?;
    let interval = Duration::from_secs_f64(1.0 / hz as f64);
    bridge.set_frame_interval(interval.as_nanos() as u64);
    let still = |position: [f32; 3]| Pose {
        position,
        valid: 1,
        orientation: [0.0, 0.0, 0.0, 1.0],
        ..Pose::default()
    };
    let hand = |x: f32| Controller {
        pose: still([x, 1.1, -0.3]),
        connected: 1,
        ..Controller::default()
    };
    let state = State {
        head: still([0.0, 1.6, 0.0]),
        controllers: [hand(-0.2), hand(0.2)],
    };
    println!(
        "Hosting {}: {}x{} per eye at {hz} Hz for {seconds} s",
        path.display(),
        eye.0,
        eye.1
    );
    let start = Instant::now();
    let mut next = start;
    let mut report = start;
    while start.elapsed().as_secs_f64() < seconds {
        bridge.publish(&state);
        let c = bridge.client();
        if report.elapsed() >= Duration::from_secs(5) {
            report = Instant::now();
            println!(
                "{:5.1} s: game pid {} initialized {} frames {} heartbeat {}",
                start.elapsed().as_secs_f64(),
                c.pid,
                c.initialized,
                c.frames,
                c.heartbeat
            );
        }
        next += interval;
        if let Some(wait) = next.checked_duration_since(Instant::now()) {
            thread::sleep(wait);
        } else {
            next = Instant::now();
        }
    }
    Ok(())
}

fn paint_eye(pixels: &mut [u8], w: usize, h: usize, t: [f32; 4], q: [f32; 4], eye: usize) {
    let rows_per = h.div_ceil(8);
    thread::scope(|scope| {
        for (band, chunk) in pixels.chunks_mut(rows_per * w * 4).enumerate() {
            scope.spawn(move || {
                for (i, px) in chunk.chunks_exact_mut(4).enumerate() {
                    let (x, row) = (i % w, band * rows_per + i / w);
                    // Row 0 is the bottom (OpenGL).
                    let (u, v) = ((x as f32 + 0.5) / w as f32, (row as f32 + 0.5) / h as f32);
                    let d = [t[0] + u * (t[1] - t[0]), t[3] + v * (t[2] - t[3]), -1.0];
                    let color = scene(rotate(q, d), u, v, eye);
                    px.copy_from_slice(&[color[0], color[1], color[2], 255]);
                }
            });
        }
    });
}

fn rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let [x, y, z, w] = q;
    let u = [x, y, z];
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let t = cross(u, v).map(|c| 2.0 * c);
    let c2 = cross(u, t);
    [
        v[0] + w * t[0] + c2[0],
        v[1] + w * t[1] + c2[1],
        v[2] + w * t[2] + c2[2],
    ]
}

fn scene(d: [f32; 3], u: f32, v: f32, eye: usize) -> [u8; 3] {
    if v > 0.9 && ((eye == 0 && u < 0.1) || (eye == 1 && u > 0.9)) {
        return if eye == 0 {
            [255, 255, 255]
        } else {
            [255, 0, 255]
        };
    }
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let (az, el) = (
        d[0].atan2(-d[2]).to_degrees(),
        (d[1] / len).asin().to_degrees(),
    );
    let base = if el > 0.0 {
        [70.0, 110.0, 170.0]
    } else {
        [40.0, 40.0, 45.0]
    };
    let tint = match az {
        a if a.abs() < 45.0 => [220.0, 60.0, 60.0],
        a if (45.0..135.0).contains(&a) => [60.0, 200.0, 80.0],
        a if a.abs() >= 135.0 => [60.0, 90.0, 230.0],
        _ => [230.0, 210.0, 60.0],
    };
    let mut c = [0.0f32; 3];
    for i in 0..3 {
        c[i] = base[i] * 0.6 + tint[i] * 0.4;
    }
    let near_line = |a: f32| (a - (a / 10.0).round() * 10.0).abs() < 0.15;
    if near_line(az) || near_line(el) {
        c = [235.0, 235.0, 235.0];
    }
    if el.abs() < 0.25 {
        c = [255.0, 255.0, 255.0];
    }
    c.map(|x| x as u8)
}

/// Saves the newest frame a game submitted to Halliday's bridge (as the game drew it: one image,
/// or both eyes side by side) as a binary PPM.
/// `game-frames N DIR [--step S]`: the next N frames a game sends, each eye's luminance at one
/// pixel in S (4) each way, for measuring how each eye's picture moves against its pose: DIR/
/// frames.txt (a line a frame: number, index, host seconds, the pose's orientation x y z w and
/// position) and DIR/frame-K-left.pgm / -right.pgm. Beside a running Halliday, which it doesn't
/// disturb.
fn game_frames(args: &[String]) -> Result<(), Error> {
    use halliday_core::game_bridge::GameSide;
    use std::io::Write;
    let n: usize = args.first().ok_or("game-frames needs N DIR")?.parse()?;
    let dir = std::path::PathBuf::from(args.get(1).ok_or("game-frames needs N DIR")?);
    let step = match (args.get(2).map(String::as_str), args.get(3)) {
        (Some("--step"), Some(s)) => s.parse()?,
        _ => 4,
    };
    let path = match std::env::var_os("HALLIDAY_BRIDGE") {
        Some(path) => std::path::PathBuf::from(path),
        None => std::path::PathBuf::from(std::env::var("HOME")?)
            .join("Library/Application Support/Halliday/OpenVR/halliday-bridge.shm"),
    };
    let game = GameSide::view(&path)
        .map_err(|e| format!("{}: {e} (is Halliday running?)", path.display()))?;
    std::fs::create_dir_all(&dir)?;
    let mut list = std::fs::File::create(dir.join("frames.txt"))?;
    let start = std::time::Instant::now();
    let (mut last, mut got) = (0u64, 0usize);
    while got < n {
        if start.elapsed() > std::time::Duration::from_secs(60) {
            return Err(format!("only {got} frames in 60 s").into());
        }
        let Some(halliday_core::game_bridge::FrameSample {
            index,
            pose,
            width: w,
            height: h,
            eyes,
        }) = game.sample(step)
        else {
            std::thread::sleep(std::time::Duration::from_micros(500));
            continue;
        };
        if index == last {
            std::thread::sleep(std::time::Duration::from_micros(500));
            continue;
        }
        last = index;
        for (e, name) in ["left", "right"].iter().enumerate() {
            let mut pgm = format!("P5\n{w} {h}\n255\n").into_bytes();
            pgm.extend_from_slice(&eyes[e]);
            std::fs::write(dir.join(format!("frame-{got}-{name}.pgm")), pgm)?;
        }
        let (q, p) = (pose.orientation, pose.position);
        writeln!(
            list,
            "{got} {index} {:.6} {} {} {} {} {} {} {}",
            start.elapsed().as_secs_f64(),
            q[0],
            q[1],
            q[2],
            q[3],
            p[0],
            p[1],
            p[2]
        )?;
        got += 1;
    }
    println!("{got} frames in {}", dir.display());
    Ok(())
}

fn game_peek(args: &[String]) -> Result<(), Error> {
    use halliday_core::game_bridge::GameSide;
    let out = args.first().ok_or("game-peek needs a FILE.ppm")?;
    let path = match std::env::var_os("HALLIDAY_BRIDGE") {
        Some(path) => std::path::PathBuf::from(path),
        None => std::path::PathBuf::from(std::env::var("HOME")?)
            .join("Library/Application Support/Halliday/OpenVR/halliday-bridge.shm"),
    };
    let game = GameSide::view(&path)
        .map_err(|e| format!("{}: {e} (is Halliday running?)", path.display()))?;
    for (i, o) in game
        .overlays()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.used != 0)
    {
        let key =
            String::from_utf8_lossy(&o.key[..o.key.iter().position(|&c| c == 0).unwrap_or(64)])
                .into_owned();
        println!(
            "overlay {i}: {key}, {}, {:.2} m wide, alpha {:.2}, {} at ({:.2}, {:.2}, {:.2})",
            if o.visible != 0 { "shown" } else { "hidden" },
            o.width_m,
            o.alpha,
            if o.relative != 0 {
                format!("relative to device {}", o.device)
            } else {
                "in the room".into()
            },
            o.transform[0][3],
            o.transform[1][3],
            o.transform[2][3]
        );
    }
    let which = match (args.get(1).map(String::as_str), args.get(2)) {
        (Some("--overlay"), Some(n)) => Some(Some(n.parse::<usize>()?)),
        (Some("--skybox"), _) => Some(None),
        _ => None,
    };
    let (w, h, left) = match which {
        None => {
            let (w, h, left, _) = game.peek().ok_or("no frame yet")?;
            (w, h, left)
        }
        Some(id) => game.peek_picture(id).ok_or("no picture there")?,
    };
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    for px in left.chunks_exact(4) {
        ppm.extend_from_slice(&px[..3]);
    }
    std::fs::write(out, ppm)?;
    // The alpha the picture came with, which the file doesn't keep: how much of it is clear
    // (a frame whose alpha is meant shows the room there) and how much solid.
    let pixels = (left.len() / 4).max(1) as f64;
    let clear = left.chunks_exact(4).filter(|px| px[3] < 8).count() as f64;
    let solid = left.chunks_exact(4).filter(|px| px[3] > 247).count() as f64;
    println!(
        "Wrote {out}: {w}x{h} (alpha: {:.0} % clear, {:.0} % solid)",
        100.0 * clear / pixels,
        100.0 * solid / pixels
    );
    Ok(())
}
