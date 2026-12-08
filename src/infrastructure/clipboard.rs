use std::io::Write;
use std::process::{Command, Stdio};

/// Copies `text` to the system clipboard with `wl-copy` or `xclip`.
///
/// Their stdout is discarded rather than captured: both fork a process that
/// keeps serving the clipboard and holds captured pipes open, which would hang.
pub fn copy(text: &str) -> bool {
    [vec!["wl-copy"], vec!["xclip", "-selection", "clipboard"]]
        .iter()
        .any(|cmd| {
            let Ok(mut child) = Command::new(cmd[0])
                .args(&cmd[1..])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                return false;
            };
            let written = child
                .stdin
                .take()
                .unwrap()
                .write_all(text.as_bytes())
                .is_ok();
            child.wait().is_ok_and(|status| status.success()) && written
        })
}
