use anyhow::{Result, ensure};
use std::{
    ffi::CStr,
    fs::OpenOptions,
    io::{Read, Write},
    os::fd::AsRawFd,
    process::Command,
    time::{Duration, Instant},
};

const QUERY_ID: u32 = 73921;

struct TerminalGuard {
    fd: libc::c_int,
    termios: libc::termios,
    signals: libc::sigset_t,
}
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // Restore terminal settings before allowing a pending termination signal.
        unsafe {
            libc::tcsetattr(self.fd, libc::TCSANOW, &self.termios);
            libc::pthread_sigmask(libc::SIG_SETMASK, &self.signals, std::ptr::null_mut());
        }
    }
}

pub fn supported() -> bool {
    supports_graphics(false)
}

pub(crate) fn placeholders_supported() -> bool {
    supports_graphics(true)
}

fn supports_graphics(require_placeholders: bool) -> bool {
    if std::env::var_os("TMUX").is_some() {
        return tmux_supported();
    }
    if std::env::var("TERM").is_ok_and(|t| t.starts_with("tmux") || t.starts_with("screen")) {
        return false;
    }
    probe(require_placeholders).unwrap_or(false)
}

/// tmux turns a probe reply into keystrokes and drops its ESC bytes, and a
/// Kitty reply would not prove Unicode placeholder support anyway, so ask tmux
/// about the pane and the terminal its client runs in.
fn tmux_supported() -> bool {
    match (
        tmux_format("#{pane_tty}\t#{allow-passthrough}\t#{client_termtype}"),
        stdout_tty(),
    ) {
        (Some(reply), Some(tty)) => pane_shows_images(&reply, &tty),
        _ => false,
    }
}

/// Images need output that goes straight to the pane (a TMUX variable inherited
/// elsewhere names another pane), passthrough, and a client terminal that draws
/// placeholders. tmux names clients by their XTVERSION reply, such as
/// "ghostty 1.3.1" or "kitty(0.42.1)".
fn pane_shows_images(reply: &str, tty: &str) -> bool {
    let mut fields = reply.splitn(3, '\t');
    let (Some(pane_tty), Some(passthrough), Some(terminal)) =
        (fields.next(), fields.next(), fields.next())
    else {
        return false;
    };
    pane_tty == tty && matches!(passthrough, "on" | "all") && placeholder_terminal(terminal)
}

fn placeholder_terminal(version: &str) -> bool {
    let name = version.split([' ', '(']).next().unwrap_or_default();
    ["ghostty", "kitty"]
        .iter()
        .any(|known| name.eq_ignore_ascii_case(known))
}

fn xtversion(response: &[u8]) -> Option<&str> {
    const PREFIX: &[u8] = b"\x1bP>|";
    let start = response.windows(PREFIX.len()).position(|w| w == PREFIX)? + PREFIX.len();
    let body = &response[start..];
    let end = body.windows(2).position(|w| w == b"\x1b\\")?;
    std::str::from_utf8(&body[..end]).ok()
}

/// Expands a tmux format for the pane this process runs in; None when tmux
/// cannot answer.
fn tmux_format(format: &str) -> Option<String> {
    let output = Command::new("tmux")
        .args(["display-message", "-p", format])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim_end_matches('\n').to_owned())
}

fn stdout_tty() -> Option<String> {
    let mut name = [0; 128];
    // SAFETY: On success ttyname_r leaves a NUL-terminated path in the buffer.
    unsafe {
        (libc::ttyname_r(libc::STDOUT_FILENO, name.as_mut_ptr(), name.len()) == 0)
            .then(|| CStr::from_ptr(name.as_ptr()).to_string_lossy().into_owned())
    }
}

fn probe(require_placeholders: bool) -> Result<bool> {
    let mut tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
    let fd = tty.as_raw_fd();
    // SAFETY: All structures are initialized by libc before use, the file owns
    // fd throughout the guard, and every path restores both tty and signal state.
    let _guard = unsafe {
        let mut original: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(fd, &mut original) != 0 {
            return Ok(false);
        }
        let mut mask: libc::sigset_t = std::mem::zeroed();
        let mut previous: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut mask);
        for signal in [
            libc::SIGINT,
            libc::SIGTERM,
            libc::SIGHUP,
            libc::SIGQUIT,
            libc::SIGTSTP,
        ] {
            libc::sigaddset(&mut mask, signal);
        }
        if libc::pthread_sigmask(libc::SIG_BLOCK, &mask, &mut previous) != 0 {
            return Ok(false);
        }
        let guard = TerminalGuard {
            fd,
            termios: original,
            signals: previous,
        };
        let mut raw = original;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO);
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 0;
        if libc::tcsetattr(fd, libc::TCSANOW, &raw) != 0 {
            return Ok(false);
        }
        guard
    };
    write!(tty, "\x1b_Ga=q,i={QUERY_ID},s=1,v=1,t=d,f=24;AAAA\x1b\\")?;
    if require_placeholders {
        tty.write_all(b"\x1b[>0q")?;
    }
    tty.flush()?;
    let deadline = Instant::now() + Duration::from_millis(180);
    let mut response = Vec::new();
    while Instant::now() < deadline && response.len() < 4096 {
        let mut poll = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let timeout = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(180) as i32;
        if unsafe { libc::poll(&mut poll, 1, timeout) } <= 0 {
            break;
        }
        let mut bytes = [0_u8; 256];
        let count = tty.read(&mut bytes)?;
        response.extend_from_slice(&bytes[..count]);
        if response.ends_with(b"\x1b\\")
            && (!require_placeholders
                || (xtversion(&response).is_some() && query_succeeded(&response)))
        {
            break;
        }
    }
    Ok(query_succeeded(&response)
        && (!require_placeholders || xtversion(&response).is_some_and(placeholder_terminal)))
}

fn query_succeeded(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    text.contains(&format!("\x1b_Gi={QUERY_ID};OK\x1b\\"))
}

pub(crate) fn ensure_passthrough() -> Result<()> {
    // A blocked upload would leave only empty placeholder cells. An older tmux
    // without the option always passes through, so only a definite "off" fails.
    // Suggest "all": with "on", tmux drops chunks that arrive while a redraw is
    // pending, so a busy neighbouring pane can still blank the preview.
    ensure!(
        tmux_format("#{allow-passthrough}").as_deref() != Some("off"),
        "tmux blocks terminal images; enable them with `tmux set -g allow-passthrough all`"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_matching_positive_query_is_accepted() {
        assert!(query_succeeded(b"\x1b_Gi=73921;OK\x1b\\"));
        assert!(!query_succeeded(b"\x1b_Gi=73921;ENOTSUP\x1b\\"));
        assert!(!query_succeeded(b"\x1b_Gi=42;OK\x1b\\"));
    }

    #[test]
    fn xtversion_requires_a_complete_reply_and_a_known_terminal_name() {
        for (bytes, expected) in [
            (
                &b"\x1b_Gi=73921;OK\x1b\\\x1bP>|ghostty 1.3.1\x1b\\"[..],
                true,
            ),
            (
                &b"\x1bP>|kitty(0.42.1)\x1b\\\x1b_Gi=73921;OK\x1b\\"[..],
                true,
            ),
            (&b"\x1bP>|WezTerm 20240203\x1b\\"[..], false),
            (&b"\x1bP>|ghostty 1.3.1"[..], false),
            (&b"\x1b_Gi=73921;OK\x1b\\"[..], false),
        ] {
            assert_eq!(xtversion(bytes).is_some_and(placeholder_terminal), expected);
        }
    }

    #[test]
    fn tmux_panes_need_passthrough_and_a_placeholder_terminal() {
        let tty = "/dev/ttys003";
        assert!(pane_shows_images("/dev/ttys003\ton\tghostty 1.3.1", tty));
        assert!(pane_shows_images("/dev/ttys003\tall\tkitty(0.42.1)", tty));
        // Passthrough off, or an older tmux without the option.
        assert!(!pane_shows_images("/dev/ttys003\toff\tghostty 1.3.1", tty));
        assert!(!pane_shows_images("/dev/ttys003\t\tghostty 1.3.1", tty));
        // No placeholder support, nested tmux, or no attached client.
        assert!(!pane_shows_images(
            "/dev/ttys003\ton\tWezTerm 20240203",
            tty
        ));
        assert!(!pane_shows_images("/dev/ttys003\ton\ttmux next-3.9", tty));
        assert!(!pane_shows_images("/dev/ttys003\ton\t", tty));
        // A stale TMUX variable resolves to another pane.
        assert!(!pane_shows_images("/dev/ttys009\ton\tghostty 1.3.1", tty));
        assert!(!pane_shows_images("", tty));
    }
}
