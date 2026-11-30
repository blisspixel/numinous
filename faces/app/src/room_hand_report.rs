//! Drive the same primary pointer, hand spring, room clock and CPU compositor
//! as the window, at a fixed raster scale and with the room already open.

use super::headless;
use crate::{App, Deal, live_render::LiveScale};
use numinous_core::photosensitivity::{MAX_FLASHES_PER_SECOND, regional::RegionalFlashCapture};
use numinous_core::{APP_FRAMES_PER_SECOND, Era, Motion, REGIONAL_FLASH_SPEEDS};
use std::fmt::Write;
use std::path::Path;

const FPS: usize = APP_FRAMES_PER_SECOND as usize;
const DT: f64 = 1.0 / FPS as f64;
const RULE_110: (f64, f64) = (110.0 / 255.0, 0.5);
const SIZE: (usize, usize) = (240, 140);

fn room_app(id: &str, speed: usize) -> App {
    let mut app = headless("room-hand-flashes");
    app.close_menu();
    app.muted = true;
    app.motion = Motion::Full;
    let index = app.rooms.iter().position(|r| r.meta().id == id).unwrap();
    app.enter_room(index, Deal::Keep);
    app.room_card = 0;
    app.banner = None;
    app.time_scale = speed as f64;
    app
}

fn gesture_point(frame: usize) -> (f64, f64) {
    let period = FPS / 2;
    let tick = frame % period;
    (tick.min(period - tick) as f64 / (period / 2) as f64, 0.5)
}

fn sweep(app: &mut App, frame: usize) {
    let point = gesture_point(frame);
    if frame == 0 {
        app.begin_pointer_at(point);
    } else {
        app.move_pointer_to(point, true);
    }
    assert!(app.poking, "the primary pointer must reach the room");
}

fn frame(app: &mut App, dt: f64, size: (usize, usize)) -> Vec<u8> {
    app.advance_room_tick(dt, dt, false);
    // Render every sample at native resolution. Real-time load may otherwise
    // downscale a single frame and introduce a machine-dependent transition.
    app.live_scale = LiveScale::new();
    let inputs = app.presented_room_inputs();
    let (width, height) = size;
    let raster = app.cpu_room_frame(width, height, &inputs);
    app.compose_frame(raster, width, height).0
}

struct Report {
    size: (usize, usize),
    sweep_seconds: usize,
    csv: String,
    failures: Vec<String>,
}

impl Report {
    fn new(size: (usize, usize), sweep_seconds: usize) -> Self {
        Self {
            size,
            sweep_seconds,
            csv: String::from(
                "room,era,requested_speed,schedule,width,height,fps,frames,whole_general,whole_red,regional_general,general_x,general_y,regional_red,red_x,red_y,retained_inputs\n",
            ),
            failures: Vec::new(),
        }
    }

    fn row(&mut self, app: &App, schedule: &str, frames: usize, capture: &RegionalFlashCapture) {
        let p = capture.timeline_peaks(FPS).unwrap();
        let room = &app.rooms[app.current];
        let g = p.general;
        let r = p.red;
        if [p.whole_general, p.whole_red, g.rate, r.rate]
            .into_iter()
            .any(|peak| peak as f64 > MAX_FLASHES_PER_SECOND)
        {
            self.failures.push(format!(
                "{} {} {}x {schedule}: {p:?}",
                room.meta().id,
                app.era.name(),
                app.time_scale
            ));
        }
        writeln!(
            self.csv,
            "{},{},{},{schedule},{},{},{FPS},{frames},{},{},{},{},{},{},{},{},{}",
            room.meta().id,
            app.era.name(),
            app.time_scale,
            self.size.0,
            self.size.1,
            p.whole_general,
            p.whole_red,
            g.rate,
            g.window.x,
            g.window.y,
            r.rate,
            r.window.x,
            r.window.y,
            app.inputs.len()
        )
        .unwrap();
    }

    fn measure(&mut self, id: &str, speed: usize, era: Era) {
        let size = self.size;
        let capture = || RegionalFlashCapture::new(size.0, size.1).unwrap();
        let sweep_ticks = self.sweep_seconds * FPS;
        let mut app = room_app(id, speed);
        app.era = era;
        let mut drag = capture();
        let mut entire = (id == "rule-30").then(capture);
        let mut rgba = Vec::new();
        for tick in 0..=sweep_ticks {
            sweep(&mut app, tick);
            rgba = frame(&mut app, if tick == 0 { 0.0 } else { DT }, size);
            assert!(drag.push(&rgba));
            if let Some(all) = &mut entire {
                assert!(all.push(&rgba));
            }
        }
        self.row(&app, "sweep", sweep_ticks + 1, &drag);
        let Some(mut entire) = entire else { return };
        for stage in ["settle", "release"] {
            let mut part = capture();
            assert!(part.push(&rgba));
            if stage == "settle" {
                app.move_pointer_to(RULE_110, true);
            } else {
                app.end_pointer_at(RULE_110);
            }
            for _ in 0..FPS {
                rgba = frame(&mut app, DT, size);
                assert!(part.push(&rgba));
                assert!(entire.push(&rgba));
            }
            assert!(app.hand.is_settled());
            // Keep writing the prior frames if a release regresses: the
            // retained count and the picture are useful diagnostic evidence.
            if stage == "settle" {
                let inputs = app.presented_room_inputs();
                let status = app.rooms[app.current].status_input(app.t, &inputs);
                if !status.is_some_and(|line| line.starts_with("rule=110 ")) {
                    self.failures
                        .push(format!("{era:?} {speed}x: held rule 110 was lost"));
                }
            } else if !app.inputs.is_empty() {
                self.failures
                    .push(format!("{era:?} {speed}x: release retained a dial gesture"));
            }
            self.row(&app, stage, FPS + 1, &part);
        }
        self.row(
            &app,
            "sweep-settle-release",
            sweep_ticks + 2 * FPS + 1,
            &entire,
        );
        let mut fresh = room_app(id, speed);
        fresh.era = era;
        let mut tour = capture();
        for tick in 0..=sweep_ticks {
            assert!(tour.push(&frame(&mut fresh, if tick == 0 { 0.0 } else { DT }, size)));
        }
        self.row(&fresh, "hands-off", sweep_ticks + 1, &tour);
    }
}

#[test]
#[ignore = "four-second composed CPU swipe and Rule 30 release at reference size; run nightly"]
fn composed_room_hand_flash_report() {
    let mut report = Report::new(SIZE, 4);
    for id in ["rule-30", "halvorsen", "interference"] {
        for speed in REGIONAL_FLASH_SPEEDS {
            for era in Era::ALL {
                report.measure(id, speed, era);
            }
        }
    }
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.agent/qol");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("app-room-hand-flash.csv"), report.csv).unwrap();
    assert!(report.failures.is_empty(), "{}", report.failures.join("\n"));
}

#[test]
fn a_long_rule_dial_drag_releases_to_the_named_tour_or_an_earlier_plant() {
    for motion in [Motion::Full, Motion::Reduced] {
        let mut app = room_app("rule-30", 1);
        app.motion = motion;
        for planted in [false, true] {
            if planted {
                app.begin_pointer_at(RULE_110);
                app.end_pointer_at(RULE_110);
            }
            let prior = app.inputs.clone();
            let status = app.rooms[app.current].status_input(app.t, &prior);
            assert!(
                status
                    .unwrap()
                    .starts_with(if planted { "rule=110 " } else { "rule=30 " })
            );
            for tick in 0..=4 * FPS {
                sweep(&mut app, tick);
                app.advance_room_tick(DT, DT, false);
                assert!(app.inputs.len() <= numinous_core::MAX_ROOM_INPUTS);
            }
            app.move_pointer_to((90.0 / 255.0, 0.5), true);
            for _ in 0..FPS {
                app.advance_room_tick(DT, DT, false);
            }
            let held = app.presented_room_inputs();
            assert!(app.hand.is_settled());
            assert!(
                app.rooms[app.current]
                    .status_input(app.t, &held)
                    .unwrap()
                    .starts_with("rule=90 ")
            );
            app.end_pointer_at((90.0 / 255.0, 0.5));
            assert!(!app.poking);
            assert_eq!(app.inputs, prior);
        }
    }
}

#[test]
fn the_composed_capture_records_both_sides_of_a_rule_release() {
    let mut report = Report::new((96, 64), 1);
    report.measure("rule-30", 1, Era::Modern);
    let rows: Vec<_> = report.csv.lines().skip(1).collect();
    assert_eq!(rows.len(), 5);
    assert!(rows[0].starts_with("rule-30,Modern,1,sweep,96,64,60,61,"));
    assert!(rows[2].starts_with("rule-30,Modern,1,release,"));
    assert!(rows[2].ends_with(",0"), "the swept dial must be gone");
    assert!(rows[3].starts_with("rule-30,Modern,1,sweep-settle-release,96,64,60,181,"));
    assert!(rows[4].starts_with("rule-30,Modern,1,hands-off,"));
}

#[test]
fn the_report_flags_a_known_brightness_pulse_in_the_corresponding_columns() {
    let size = (24, 18);
    let mut report = Report::new(size, 1);
    let mut capture = RegionalFlashCapture::new(size.0, size.1).unwrap();
    for tick in 0..=FPS {
        let level = if tick.is_multiple_of(2) { 0 } else { 255 };
        assert!(capture.push(&[level, level, level, 255].repeat(size.0 * size.1)));
    }
    let app = room_app("rule-30", 1);
    report.row(&app, "brightness-control", FPS + 1, &capture);
    assert_eq!(report.failures.len(), 1);
    let mut lines = report.csv.lines();
    let columns: Vec<_> = lines.next().unwrap().split(',').collect();
    let row: Vec<_> = lines.next().unwrap().split(',').collect();
    assert_eq!(columns.len(), row.len());
    let value = |name| row[columns.iter().position(|&col| col == name).unwrap()];
    for column in ["whole_general", "regional_general"] {
        assert_eq!(value(column), (FPS / 2).to_string());
    }
    for column in ["whole_red", "regional_red", "general_x", "general_y"] {
        assert_eq!(value(column), "0");
    }
}

#[test]
fn the_room_chrome_leaves_all_eight_rule_table_columns_legible() {
    // The reference raster shows neighborhood digits and their outputs in two
    // seven-pixel rows. Adjacent rules 110 and 111 differ in the last output.
    let (width, height) = SIZE;
    for text_size in numinous_core::StudyTextSize::ALL {
        for rule in [110, 111] {
            let mut app = room_app("rule-30", 1);
            app.era = Era::Modern;
            app.interface_text_size = text_size;
            app.begin_pointer_at((f64::from(rule) / 255.0, 0.75));
            let inputs = app.presented_room_inputs();
            let room = &app.rooms[app.current];
            let mut naked = numinous_core::Raster::with_accent(width, height, room.meta().accent);
            let background = naked.to_rgba()[..4].to_owned();
            room.render_input(&mut naked, app.t, &inputs);
            let naked = naked.to_rgba();
            let composed = frame(&mut app, 0.0, SIZE);
            for rows in [47..54, 55..62] {
                for col in 0..8 {
                    let mut ink = 0;
                    for y in rows.clone() {
                        for x in col * width / 8..(col + 1) * width / 8 {
                            let offset = 4 * (y * width + x);
                            let pixel = &naked[offset..offset + 4];
                            if pixel != background {
                                assert_eq!(
                                    &composed[offset..offset + 4],
                                    pixel,
                                    "rule {rule} at {x},{y}, {text_size:?} text"
                                );
                                ink += 1;
                            }
                        }
                    }
                    assert!(ink > 0, "missing rule {rule} glyph in column {col}");
                }
            }
        }
    }
}
