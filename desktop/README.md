# Slint preview

The new interface of Purchase Priority, built with Slint (#78). Until it replaces the GTK application it is a separate preview.

## Run

Make the AppImage executable and double-click it. It keeps its own register in `ppa-preview/state.ppa` in the user data folder (`$XDG_DATA_HOME`, or `~/.local/share`), and starts it with demo purchases. Set `PPA_DATA_FILE` to use another file. The preview refuses to open the register of the released application, so use a copy of it.

If something is wrong at start-up, a window says what.

## Graphics problems

The app draws with OpenGL. If that fails or crashes at start-up, it tries the software renderer, and then X11 if the session is Wayland. If the app crashes later, a window says so and it does not reopen by itself. It cannot notice a window that opens but stays blank or garbled. Force the software renderer in that case:

```sh
SLINT_BACKEND=winit-software ./PPA-slint-preview-x86_64.AppImage
```

Each start writes one line to standard error, which desktops usually keep in the journal (`journalctl --user`):

```text
ppa-slint 0.1.0: session wayland, window system wayland, renderer winit-femtovg
```

`winit-femtovg` is the OpenGL renderer.

## Keys

| Key | Action |
| --- | --- |
| Arrows, Page Up/Down, Home, End | Select a purchase |
| Tab, Shift+Tab | Move between controls |
| Letters and digits | Find a purchase by name |
| Ctrl+N, Ctrl+E | Add a purchase, edit the selected one |
| F10 | Menu with every action |
| 0-5 or arrows | Set the focused rating |
| Ctrl+S | Save the form, or try a failed save again |
| Esc | Cancel or close |
| Ctrl+R | Reload the file |
| F1 | About, with the Slint credit |

## Files

Changes are saved at once. If that fails, they are kept in the window and marked as unsaved until Ctrl+S works.

Export and Restore use the file chooser of the desktop, through its portal (`xdg-desktop-portal`), or `zenity` if there is none. The file chooser is what asks before a file is replaced.

**Install desktop icon** is not available in the preview, because it would replace the icon of the released application.

## Build

`cargo build -p ppa-slint` from the repository root. It needs the fontconfig development package.

## Licences

Slint is used under its royalty-free licence 2.0, which asks for the `AboutSlint` widget on an About screen reachable from the top level. The fonts in `fonts/` are under the SIL Open Font License 1.1, with each licence beside its font.
