# UI conventions

- Draw one line where two panes meet, and an outline around a floating panel (`draw_left_edge`,
  `draw_outline`). The Steelbore palettes' backgrounds are too alike to tell them apart by tint. Put
  the line in a margin that is blank anyway; only the list over the reader spends a row on it.
- Dim the screen behind a floating panel (`Backdrop`), except the status bar, whose hints are for
  the panel. The quick reply and the conversation drawer don't dim, since the message beside them is
  being read, and nor do the theme picker, whose choice is tried on the screen, and the hints for a
  second key, which would make the screen flash on every `gg`.
- Give every panel a background of its own, not the reader's. An image in the reader gives way where
  the background is no longer the reader's, or the terminal would draw it over the panel. Without
  color no background differs, so images are left out while a panel is open.
- Show selection, marks, and focus with a filled background and a one-cell edge (`Emphasis`). Only
  the theme without color reverses the selection, as it has no fill.
- Name colors by role in `src/ui/theme.rs` (`dim`, `faint`, `accent`, `selected`). Components never
  use a raw color. The colors are in `src/ui/theme/steelbore.rs`, which `tools/gen-themes.py` writes
  from the canonical `steelbore.toml`; don't edit it or type a color anywhere else.
- Use `mark` for glyphs and `accent` for text. A few palettes have an accent too weak for text, and
  there `accent` is the body text's color.
- `src/ui/theme/resolution.rs` picks the theme, in the order of the Steelbore Standard, section
  11.6.3.
- Keep text readable: body text and `dim` at 4.5:1 or more against every surface they sit on,
  `faint` at 3:1 and never on a selected row. The theme test checks every palette; a new color or
  surface goes into it.
- Never show state by color alone. Pair it with a glyph or a word (`●` unread, `★` flagged, `✓`
  marked, "queued for sync").
- Keys live in one table, `src/app/keymap.rs`: dispatch, the status bar's hints and the help sheet
  all read it, so a binding changes in one place. Overlays (pickers, prompts, questions) handle
  their own keys and answer with an `Outcome`.
- Each component owns its state and draws itself through `Widget`. `App` routes keys and worker
  answers; it doesn't draw rows or know a component's layout.
- Never block the event loop on the backend. Send the request to the worker, show what is running in
  the top bar, and fold the answer in when it arrives. Update the screen first when the outcome is
  predictable (a flag, a move), and reload when the receipt names a failure.
- Say what happened in the status bar, from the receipt: what was done, how many, and what failed.
- Lay out for 110 columns and up as three panes, and for narrower terminals as one pane at a time.
- Check a visible change by recording it with betamax from `nitidus demo`, never from a real
  account. Keep tapes in `tapes/` and their output in the ignored `target/screens/`.
- Show the keys pressed (`Set KeyboardOverlay Keys`) and caption each step (`Caption "..."`) in a
  tape made for a PR, so a reviewer can follow it without the tape beside it. betamax comes from
  `.config/mise.toml`.
