//! Owning a terminal for `tour`, `watch`, and `play`.
//!
//! A pipe is not a terminal. `TERM=dumb` names a terminal that cannot honor
//! the alternate screen. Callers of both kinds print one still postcard and
//! a title, or a `--frames N` recording, and they exit. That path does not
//! move the cursor and does not light a star.
//!
//! A terminal is entered once: the alternate screen, a hidden cursor, and
//! each frame wrapped in synchronized output. The cursor and the main screen
//! come back on the way out, including after Ctrl+C, SIGTERM, and a panic.
//! Release builds abort on panic, and the panic hook still runs, so the hook
//! is what restores the screen there. A debug build also restores on unwind
//! when [`LiveSession`] drops.

use std::io::{self, BufRead, IsTerminal, Read, Write};
#[cfg(unix)]
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Once, OnceLock};
use std::time::Duration;

/// Enter the alternate screen and hide the cursor.
pub(crate) const ENTER_LIVE: &str = "\x1b[?1049h\x1b[?25l";
/// Show the cursor and leave the alternate screen.
pub(crate) const LEAVE_LIVE: &str = "\x1b[?25h\x1b[?1049l";
/// Enable button-event and SGR 1006 extended mouse reporting.
pub(crate) const ENABLE_MOUSE: &str = "\x1b[?1000h\x1b[?1002h\x1b[?1006h";
/// Disable SGR 1006 and button-event mouse reporting.
pub(crate) const DISABLE_MOUSE: &str = "\x1b[?1006l\x1b[?1002l\x1b[?1000l";

const SYNC_BEGIN: &str = "\x1b[?2026h";
const SYNC_END: &str = "\x1b[?2026l";

/// Splits recorded frames in a pipe. It is not a cursor sequence, so a file
/// can be cut into frames without terminal control bytes.
pub(crate) const FRAME_SEPARATOR: &str = "\n\u{1c}\n";

static LIVE: AtomicBool = AtomicBool::new(false);
static MOUSE_ACTIVE: AtomicBool = AtomicBool::new(false);
static INTERRUPT: OnceLock<Arc<AtomicBool>> = OnceLock::new();
#[cfg(unix)]
static SAVED_TERMIOS: OnceLock<Mutex<Option<rustix::termios::Termios>>> = OnceLock::new();

fn interrupt_flag() -> Arc<AtomicBool> {
    Arc::clone(INTERRUPT.get_or_init(|| Arc::new(AtomicBool::new(false))))
}

/// Whether Ctrl+C or SIGTERM has asked the live view to stop.
pub(crate) fn interrupted() -> bool {
    INTERRUPT
        .get()
        .is_some_and(|flag| flag.load(Ordering::SeqCst))
}

#[cfg(test)]
thread_local! {
    static RESTORE_SINK: std::cell::RefCell<Option<Vec<u8>>> = const { std::cell::RefCell::new(None) };
}

/// Leave the alternate screen, disable mouse reporting if active, restore
/// terminal input mode, and show the cursor, once.
///
/// A second call is a no-op, so the signal path and [`LiveSession`]'s drop
/// can both try without painting the restore sequence twice.
pub(crate) fn restore_live_terminal() {
    #[cfg(test)]
    {
        // Unit tests share this process. Only a thread that armed the capture
        // sink may clear the flag, or a tour test running beside the panic
        // test would steal the restore and write it at the test runner.
        RESTORE_SINK.with(|sink| {
            let mut slot = sink.borrow_mut();
            if let Some(buf) = slot.as_mut()
                && LIVE.swap(false, Ordering::SeqCst)
            {
                if MOUSE_ACTIVE.swap(false, Ordering::SeqCst) {
                    buf.extend_from_slice(DISABLE_MOUSE.as_bytes());
                }
                buf.extend_from_slice(LEAVE_LIVE.as_bytes());
            }
        });
        // No sink on this thread: leave the flag for the thread that armed it.
    }
    #[cfg(not(test))]
    {
        if !LIVE.swap(false, Ordering::SeqCst) {
            return;
        }
        let disable_mouse = MOUSE_ACTIVE.swap(false, Ordering::SeqCst);
        #[cfg(unix)]
        if disable_mouse {
            restore_unix_termios();
        }
        let mut out = io::stdout();
        if disable_mouse {
            let _ = out.write_all(DISABLE_MOUSE.as_bytes());
        }
        let _ = out.write_all(LEAVE_LIVE.as_bytes());
        let _ = out.flush();
    }
}

#[cfg(unix)]
fn enable_unix_cbreak() -> bool {
    let stdin = io::stdin();
    let Ok(mut termios) = rustix::termios::tcgetattr(&stdin) else {
        return false;
    };
    let original = termios.clone();
    // Disable canonical buffering and echo while keeping ISIG so Ctrl+C raises SIGINT.
    termios
        .local_modes
        .remove(rustix::termios::LocalModes::ICANON | rustix::termios::LocalModes::ECHO);
    termios.special_codes[rustix::termios::SpecialCodeIndex::VMIN] = 1;
    termios.special_codes[rustix::termios::SpecialCodeIndex::VTIME] = 0;
    if rustix::termios::tcsetattr(&stdin, rustix::termios::OptionalActions::Now, &termios).is_err()
    {
        return false;
    }
    let slot = SAVED_TERMIOS.get_or_init(|| Mutex::new(None));
    let mut guard = slot.lock().unwrap_or_else(|poison| poison.into_inner());
    if guard.is_none() {
        *guard = Some(original);
    }
    true
}

#[cfg(all(unix, not(test)))]
fn restore_unix_termios() {
    let Some(slot) = SAVED_TERMIOS.get() else {
        return;
    };
    let saved = {
        let mut guard = slot.lock().unwrap_or_else(|poison| poison.into_inner());
        guard.take()
    };
    if let Some(original) = saved {
        let stdin = io::stdin();
        let _ =
            rustix::termios::tcsetattr(&stdin, rustix::termios::OptionalActions::Now, &original);
    }
}

fn install_panic_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_live_terminal();
            previous(info);
        }));
    });
}

fn arm_interrupts() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let flag = interrupt_flag();
        #[cfg(unix)]
        {
            let kept = signal_ids();
            let mut stored = kept.lock().unwrap_or_else(|poison| poison.into_inner());
            if let Ok(id) =
                signal_hook::flag::register(signal_hook::consts::SIGTERM, Arc::clone(&flag))
            {
                stored.push(id);
            }
            if let Ok(id) = signal_hook::flag::register(signal_hook::consts::SIGINT, flag) {
                stored.push(id);
            }
        }
        #[cfg(not(unix))]
        {
            let _ = ctrlc::set_handler(move || {
                flag.store(true, Ordering::SeqCst);
            });
        }
    });
}

#[cfg(unix)]
fn signal_ids() -> &'static Mutex<Vec<signal_hook::SigId>> {
    static KEPT: OnceLock<Mutex<Vec<signal_hook::SigId>>> = OnceLock::new();
    KEPT.get_or_init(|| Mutex::new(Vec::new()))
}

/// Whether `tour`, `watch`, and room `play` may enter [`LiveSession`].
///
/// Stdout must be a terminal, and `TERM` must not be `dumb`. A dumb
/// terminal cannot interpret the alternate screen, a hidden cursor, or
/// synchronized output, so those commands use the still postcard, or a
/// `--frames` recording, the same way a pipe does.
pub(crate) fn stdout_hosts_live_view() -> bool {
    io::stdout().is_terminal() && !crate::access::term_is_dumb(std::env::var_os("TERM").as_deref())
}

/// One primary-button mouse event decoded from SGR 1006 terminal input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MouseEvent {
    Down { col: u16, row: u16 },
    Move { col: u16, row: u16 },
    Up { col: u16, row: u16 },
}

/// Bounded streaming parser for SGR 1006 mouse reports (`\x1b[<b;col;rowM/m`).
#[derive(Debug, Default)]
pub(crate) struct SgrMouseParser {
    buf: Vec<u8>,
}

const MAX_SGR_MOUSE_SEQ: usize = 32;

impl SgrMouseParser {
    /// Feed bytes from stdin and return all decoded primary-button mouse events.
    pub(crate) fn push(&mut self, bytes: &[u8]) -> Vec<MouseEvent> {
        let mut events = Vec::new();
        for &byte in bytes {
            if self.buf.is_empty() {
                if byte == 0x1b {
                    self.buf.push(byte);
                }
                continue;
            }
            if byte == 0x1b {
                self.buf.clear();
                self.buf.push(byte);
                continue;
            }
            if self.buf.len() == 1 {
                if byte == b'[' {
                    self.buf.push(byte);
                } else {
                    self.buf.clear();
                }
                continue;
            }
            if self.buf.len() == 2 {
                if byte == b'<' {
                    self.buf.push(byte);
                } else {
                    self.buf.clear();
                }
                continue;
            }
            if self.buf.len() >= MAX_SGR_MOUSE_SEQ {
                self.buf.clear();
                continue;
            }
            if byte == b'M' || byte == b'm' {
                if let Some(event) = parse_sgr_body(&self.buf[3..], byte) {
                    events.push(event);
                }
                self.buf.clear();
            } else if byte.is_ascii_digit() || byte == b';' {
                self.buf.push(byte);
            } else {
                self.buf.clear();
            }
        }
        events
    }
}

fn parse_sgr_body(body: &[u8], terminator: u8) -> Option<MouseEvent> {
    let text = std::str::from_utf8(body).ok()?;
    let mut parts = text.split(';');
    let button: u16 = parts.next()?.parse().ok()?;
    let col: u16 = parts.next()?.parse().ok()?;
    let row: u16 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || col == 0 || row == 0 {
        return None;
    }
    // Ignore wheel / scroll events (bit 64) and non-primary buttons.
    if (button & 64) != 0 {
        return None;
    }
    let base_button = button & 3;
    if terminator == b'm' {
        return (base_button == 0 || base_button == 3).then_some(MouseEvent::Up { col, row });
    }
    if base_button != 0 {
        return None;
    }
    if (button & 32) != 0 {
        Some(MouseEvent::Move { col, row })
    } else {
        Some(MouseEvent::Down { col, row })
    }
}

/// Convert a 1-based terminal `(col, row)` inside a `cols x rows` room picture
/// into normalized `(x, y)` coordinates in `[0.0, 1.0]`. Returns `None` for
/// clicks outside the picture (such as the status footer).
pub(crate) fn terminal_cell_to_normalized(
    col: u16,
    row: u16,
    cols: usize,
    rows: usize,
) -> Option<(f64, f64)> {
    if cols == 0 || rows == 0 || col == 0 || row == 0 {
        return None;
    }
    let c = usize::from(col - 1);
    let r = usize::from(row - 1);
    if c >= cols || r >= rows {
        return None;
    }
    let x = if cols == 1 {
        0.5
    } else {
        (c as f64 / (cols - 1) as f64).clamp(0.0, 1.0)
    };
    let y = if rows == 1 {
        0.5
    } else {
        (r as f64 / (rows - 1) as f64).clamp(0.0, 1.0)
    };
    Some((x, y))
}

fn spawn_mouse_reader() -> mpsc::Receiver<MouseEvent> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut stdin = io::stdin();
        let mut parser = SgrMouseParser::default();
        let mut chunk = [0u8; 64];
        while !interrupted() {
            match stdin.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    for event in parser.push(&chunk[..n]) {
                        if sender.send(event).is_err() {
                            return;
                        }
                    }
                }
            }
        }
    });
    receiver
}

/// The alternate screen and the hidden cursor for one live view.
pub(crate) struct LiveSession;

fn enable_mouse_input_mode() -> bool {
    #[cfg(unix)]
    {
        enable_unix_cbreak()
    }
    #[cfg(not(unix))]
    {
        true
    }
}

impl LiveSession {
    /// Enter the alternate screen. Dropping the session, or a panic, leaves it.
    pub(crate) fn enter() -> Self {
        Self::enter_with_mouse(false).0
    }

    /// Enter the alternate screen and optionally enable opt-in SGR 1006 mouse
    /// reporting when stdin and stdout are both interactive terminals.
    pub(crate) fn enter_with_mouse(mouse: bool) -> (Self, Option<mpsc::Receiver<MouseEvent>>) {
        install_panic_hook();
        arm_interrupts();
        interrupt_flag().store(false, Ordering::SeqCst);
        LIVE.store(true, Ordering::SeqCst);
        let enable_mouse = mouse
            && io::stdin().is_terminal()
            && stdout_hosts_live_view()
            && enable_mouse_input_mode();
        let mut out = io::stdout();
        let _ = write!(out, "{ENTER_LIVE}");
        if enable_mouse {
            MOUSE_ACTIVE.store(true, Ordering::SeqCst);
            let _ = write!(out, "{ENABLE_MOUSE}");
        }
        let _ = out.flush();
        let receiver = enable_mouse.then(spawn_mouse_reader);
        (Self, receiver)
    }
}

impl Drop for LiveSession {
    fn drop(&mut self) {
        restore_live_terminal();
    }
}

/// One synchronized terminal frame: home, the picture, clear to the end.
///
/// A leading cursor-home on `body` is not repeated. The frame never uses a
/// full-screen clear.
pub(crate) fn live_frame(body: &str) -> String {
    let body = body.strip_prefix("\x1b[H").unwrap_or(body);
    debug_assert!(!body.contains("\x1b[2J"), "a live frame repaints in place");
    format!("{SYNC_BEGIN}\x1b[H{body}\x1b[J{SYNC_END}")
}

/// Whether `text` moves the cursor or switches a terminal mode.
///
/// SGR sequences, which end in `m`, are color and weight, not cursor control.
/// The live loops call this only from tests; production frames are built
/// without cursor bytes on a pipe and wrapped on a terminal.
#[cfg(test)]
pub(crate) fn has_cursor_control(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != 0x1b {
            index += 1;
            continue;
        }
        if bytes.get(index + 1) != Some(&b'[') {
            return true;
        }
        let mut end = index + 2;
        if bytes.get(end) == Some(&b'?') {
            return true;
        }
        while end < bytes.len()
            && (bytes[end].is_ascii_digit() || matches!(bytes[end], b';' | b':'))
        {
            end += 1;
        }
        match bytes.get(end) {
            Some(b'm') => index = end + 1,
            _ => return true,
        }
    }
    false
}

/// `--frames` as a count, or the omission that means "until stopped".
///
/// Zero is a refusal: a recording of nothing would look like a success.
pub(crate) fn frame_count(frames: Option<u64>) -> Result<Option<u64>, &'static str> {
    match frames {
        Some(0) => Err("--frames needs at least one frame.\n"),
        other => Ok(other),
    }
}

/// Join recorded frames with [`FRAME_SEPARATOR`]. One frame stays whole.
pub(crate) fn join_recorded(frames: impl IntoIterator<Item = String>) -> String {
    let mut out = String::new();
    for (index, frame) in frames.into_iter().enumerate() {
        if index > 0 {
            out.push_str(FRAME_SEPARATOR);
        }
        out.push_str(&frame);
    }
    out
}

/// Sleep in short slices so a stop request lands inside one frame interval.
pub(crate) fn sleep_unless_interrupted(total: Duration) {
    let step = Duration::from_millis(30);
    let start = std::time::Instant::now();
    while start.elapsed() < total {
        if interrupted() {
            return;
        }
        let remaining = total.saturating_sub(start.elapsed());
        std::thread::sleep(step.min(remaining));
    }
}

/// Read one stdin line, returning `None` on end of input or a stop request.
///
/// The read itself blocks, so a second thread waits on it and the caller
/// polls the stop flag. A stop leaves that thread blocked until the process
/// exits, which is the end of a live view.
pub(crate) fn read_stdin_line() -> Option<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        let mut line = String::new();
        let read = input.read_line(&mut line).unwrap_or(0);
        let _ = sender.send(if read == 0 { None } else { Some(line) });
    });
    loop {
        if interrupted() {
            return None;
        }
        match receiver.recv_timeout(Duration::from_millis(30)) {
            Ok(line) => return line,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// Print the epilogue on the main screen, after the alternate screen is gone.
pub(crate) fn end_live_view(session: LiveSession, epilogue: &str) -> std::process::ExitCode {
    drop(session);
    println!("{epilogue}");
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::{
        ENTER_LIVE, FRAME_SEPARATOR, LEAVE_LIVE, LIVE, frame_count, has_cursor_control,
        install_panic_hook, live_frame, restore_live_terminal,
    };
    use std::sync::atomic::Ordering;

    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn capture_restore() -> String {
        super::RESTORE_SINK.with(|sink| {
            *sink.borrow_mut() = Some(Vec::new());
        });
        LIVE.store(true, Ordering::SeqCst);
        restore_live_terminal();
        let bytes = super::RESTORE_SINK.with(|sink| sink.borrow_mut().take().unwrap_or_default());
        String::from_utf8(bytes).expect("restore bytes are ascii")
    }

    #[test]
    fn a_live_frame_is_synchronized_and_never_clears_the_whole_screen() {
        let frame = live_frame("Julia Set\n");
        assert!(frame.starts_with("\x1b[?2026h\x1b[H"), "{frame:?}");
        assert!(frame.ends_with("\x1b[J\x1b[?2026l"), "{frame:?}");
        assert!(!frame.contains("\x1b[2J"));
        assert!(frame.contains("Julia Set"));
        // A body that already homed is not homed twice.
        let once = live_frame("\x1b[Halready home\n");
        assert_eq!(once.matches("\x1b[H").count(), 1, "{once:?}");
    }

    #[test]
    fn cursor_control_is_not_color() {
        assert!(has_cursor_control(ENTER_LIVE));
        assert!(has_cursor_control(LEAVE_LIVE));
        assert!(has_cursor_control("\x1b[H"));
        assert!(has_cursor_control("\x1b[2J"));
        assert!(has_cursor_control("\x1b[J"));
        assert!(has_cursor_control("\x1b[K"));
        assert!(has_cursor_control(&live_frame("picture\n")));
        assert!(!has_cursor_control("Julia Set\n"));
        assert!(!has_cursor_control("\x1b[38;2;1;2;3m#\x1b[0m\n"));
        assert!(!has_cursor_control("\x1b[1mBold\x1b[0m\n"));
        assert!(!has_cursor_control(FRAME_SEPARATOR));
    }

    #[test]
    fn zero_frames_is_a_refusal_and_a_second_restore_is_empty() {
        assert!(frame_count(Some(0)).is_err());
        assert_eq!(frame_count(None).expect("omitted"), None);
        assert_eq!(frame_count(Some(4)).expect("count"), Some(4));
        let _guard = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let restored = capture_restore();
        assert!(restored.contains("\x1b[?25h"), "{restored:?}");
        assert!(restored.contains("\x1b[?1049l"), "{restored:?}");
        assert!(!LIVE.load(Ordering::SeqCst));
        super::RESTORE_SINK.with(|sink| {
            *sink.borrow_mut() = Some(Vec::new());
        });
        restore_live_terminal();
        let second = super::RESTORE_SINK.with(|sink| sink.borrow_mut().take().unwrap_or_default());
        assert!(second.is_empty(), "a second restore must not repeat");
    }

    #[test]
    fn a_panic_restores_the_terminal_before_unwinding() {
        let _guard = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        super::RESTORE_SINK.with(|sink| {
            *sink.borrow_mut() = Some(Vec::new());
        });
        LIVE.store(true, Ordering::SeqCst);
        install_panic_hook();
        let panicked = std::panic::catch_unwind(|| panic!("live view"));
        let bytes = super::RESTORE_SINK.with(|sink| sink.borrow_mut().take().unwrap_or_default());
        let restored = String::from_utf8(bytes).expect("restore bytes");
        assert!(panicked.is_err());
        assert!(
            restored.contains(LEAVE_LIVE),
            "panic left the alternate screen up: {restored:?}"
        );
        assert!(!LIVE.load(Ordering::SeqCst));
    }

    #[test]
    fn sgr_mouse_parser_decodes_press_drag_release_and_ignores_wheel_and_garbage() {
        let mut parser = super::SgrMouseParser::default();
        let events = parser.push(
            b"junk\x1b[<0;12;6M\x1b[<32;15;7M\x1b[<0;15;7m\x1b[<64;5;5M\x1b[<2;4;4M\x1b[<0;9999999999999999999999999999999;1M",
        );
        assert_eq!(
            events,
            vec![
                super::MouseEvent::Down { col: 12, row: 6 },
                super::MouseEvent::Move { col: 15, row: 7 },
                super::MouseEvent::Up { col: 15, row: 7 },
            ]
        );
        assert_eq!(
            super::terminal_cell_to_normalized(1, 1, 80, 36),
            Some((0.0, 0.0))
        );
        assert_eq!(
            super::terminal_cell_to_normalized(80, 36, 80, 36),
            Some((1.0, 1.0))
        );
        assert_eq!(super::terminal_cell_to_normalized(81, 10, 80, 36), None);
        assert_eq!(super::terminal_cell_to_normalized(10, 37, 80, 36), None);
    }

    #[test]
    fn mouse_teardown_writes_disable_mouse_before_leave_live() {
        let _guard = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        super::RESTORE_SINK.with(|sink| {
            *sink.borrow_mut() = Some(Vec::new());
        });
        LIVE.store(true, Ordering::SeqCst);
        super::MOUSE_ACTIVE.store(true, Ordering::SeqCst);
        restore_live_terminal();
        let bytes = super::RESTORE_SINK.with(|sink| sink.borrow_mut().take().unwrap_or_default());
        let restored = String::from_utf8(bytes).expect("restore bytes");
        assert_eq!(restored, format!("{}{}", super::DISABLE_MOUSE, LEAVE_LIVE));
        assert!(!super::MOUSE_ACTIVE.load(Ordering::SeqCst));
    }
}
