# Terminal and native UI checks

> This guide contains the terminal and UI verification procedures linked from [AGENTS.md](../../AGENTS.md#terminal-and-native-ui-checks).

- Verify inline graphics in a real terminal; redirected output cannot establish
  Kitty support. `--display kitty` bypasses detection, so it does not test auto.
- Inside tmux, auto detection asks tmux instead of probing: a probe reply comes
  back as keystrokes without ESC bytes, and placeholders need more than Kitty
  graphics. It requires `#{pane_tty}` to be this process's tty,
  `allow-passthrough` on or all, and a Ghostty or kitty `#{client_termtype}`;
  otherwise, and under screen, one-shot display falls back to the GUI and the
  browser reports an unsupported terminal. Outside tmux, browser auto detection
  needs both the graphics reply and a Ghostty or kitty XTVERSION. A standalone
  terminal launched from an agent or tmux can inherit a stale `TMUX` that names
  another pane; clear it only in that isolated test process when verifying
  direct-terminal detection. Do not change the user's global setup.
- Inside tmux, Kitty output must be passthrough plus Unicode placeholders; bare
  graphics commands become the pane title. Placeholder image IDs avoid colour
  indices 0–15, which tmux replaces with `pane-colours`. Verify in a real
  terminal attached to an isolated server (`tmux -L <name>`) using the user's
  tmux binary and config. Attach before sending the image (output during attach
  can be lost), and remember that a detached server has no outer terminal.
- Capability probing temporarily changes tty mode and signal masks. Preserve
  the RAII restoration on success, timeout and errors.
- In the browser only the main thread writes to the tty. Graphics transfers
  and deletes use `q=2`. Each frame is one synchronized update (mode 2026);
  without it tmux and Ghostty can show half-painted placeholder images.
  Placeholder IDs come from a per-process pool that shares one high byte and
  rotates through foreground indices 16–255, so a replacement never reuses the
  index it replaces. Draw the replacement before deleting the old ID. The
  session guard deletes live IDs and restores the screen.
- Match decoded previews to the current selection and pixel box by generation.
  Drop stale results before transmission. Re-query cell metrics on resize.
  Grid thumbnails are keyed by scan generation, path and tile size; keep only
  those within a page of the screen, and let the preview request jump the
  thumbnail queue. Keep requests in flight until the event loop acknowledges
  their results, then reschedule any missing thumbnails.
- Terminal width changes the browser layout, not its logical view. Below 60
  columns the list fills the width; Enter opens the viewer and Esc returns.
  Keep the directory title visible and reserve its row in preview sizing.
- Ghostty creates its first window only once the app is activated, so a
  background `open -g -n` launch has no window. A separate recording instance
  needs one brief activation; macOS 14+ will not let a background process hand
  focus back, so say so before doing it.
- Before native mouse automation, read the current window bounds and target PID
  or window ID. Users can move windows between actions. macOS window coordinates
  are logical points; Retina screenshots can contain twice as many pixels.
- Capture only the test application's window. Store local captures under
  `.impeccable/review/` (ignored), and verify that each capture shows the intended
  window/state before treating it as evidence.
- If browser work is needed, use the installed `agent-browser` CLI with
  `--headed --session candy` and prefer its `snapshot` output.
- Use the installed `open-computer-use` CLI for native app inspection and
  automation (`open-computer-use --help`, `open-computer-use help call`). Do not
  use `osascript`. Preserve the user's foreground app and keyboard/mouse focus;
  do not activate test windows or send global input while the user is working.
  Prefer app-scoped accessibility operations that work in the background. If a
  check would require taking focus, use automated tests or existing captures.
  Use accessible controls where possible; read current bounds before canvas clicks.
  Native sheets may have their own window IDs: capturing only the parent can
  omit the sheet. Verify every image shows the intended state.
